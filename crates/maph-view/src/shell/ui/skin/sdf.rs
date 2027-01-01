//! Exact signed-distance atlas from an SVG shape sheet.
//!
//! Every `<path id="…">` in the sheet (`assets/skin/shell.svg`) is flattened
//! from `usvg`'s own path segments — lines as they are, quads and cubics
//! subdivided, arcs arrive from the parser already as curve segments — moved
//! into sheet coordinates by the node's absolute transform, and evaluated as
//! a true signed distance to the outline at every texel of its atlas cell:
//! the unsigned distance to the nearest segment, the sign from the fill
//! rule's winding number.
//!
//! The atlas stores `0.5 + 0.5 · d / SPREAD`, clamped to ±1, in the red
//! channel (`R8Unorm`); `skin.wgsl` turns it back into a distance and does
//! every pixel of anti-aliasing, fill, rim and halo there. The SVG contour
//! never becomes a pixel raster that is then scaled: one number per texel is
//! all the shader needs to redraw the outline crisply at any size.

use std::collections::HashMap;

use tiny_skia_path::{PathSegment, Point, Transform};
use usvg::FillRule;

/// Texels of margin around each shape's tight box. The distance is clamped
/// at ±`SPREAD` texels — which is also the outer edge of the glow, so every
/// cell border texel decodes to the same +1.0 and bilinear filtering between
/// neighbouring cells cannot bleed.
pub const SPREAD: u32 = 10;

/// The longest side of a shape's tight box, in atlas texels.
pub(crate) const TARGET: f32 = 128.0;

/// Atlas width in texels; rows wrap here.
const WIDTH: u32 = 512;

/// Samples along a quadratic / cubic Bézier when flattening.
const QUAD_STEPS: usize = 10;
const CUBIC_STEPS: usize = 16;

/// One shape's place in the atlas, in texels.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// The built atlas: R8Unorm pixels and where each named shape lives.
pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub cells: HashMap<String, Cell>,
}

impl Atlas {
    /// The atlas UV rectangle of a shape, `(u0, v0, u1, v1)`.
    pub fn uv(&self, name: &str) -> Option<[f32; 4]> {
        let cell = self.cells.get(name)?;
        Some([
            cell.x as f32 / self.width as f32,
            cell.y as f32 / self.height as f32,
            (cell.x + cell.width) as f32 / self.width as f32,
            (cell.y + cell.height) as f32 / self.height as f32,
        ])
    }
}

/// One flattened subpath, in whatever coordinate space the caller wants
/// (sheet units when collecting, cell texels when rasterising).
struct Contour {
    points: Vec<Point>,
    closed: bool,
}

struct Shape {
    name: String,
    contours: Vec<Contour>,
    rule: FillRule,
}

impl Shape {
    /// The tight bounding box over every flattened point.
    fn bounds(&self) -> (f32, f32, f32, f32) {
        let mut min = (f32::INFINITY, f32::INFINITY);
        let mut max = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        for contour in &self.contours {
            for p in &contour.points {
                min.0 = min.0.min(p.x);
                min.1 = min.1.min(p.y);
                max.0 = max.0.max(p.x);
                max.1 = max.1.max(p.y);
            }
        }
        (min.0, min.1, max.0, max.1)
    }
}

/// Build the atlas from an SVG document's text.
pub fn atlas(svg: &str) -> Result<Atlas, String> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .map_err(|error| format!("skin sheet does not parse: {error}"))?;

    let mut shapes = Vec::new();
    collect(tree.root().children(), &mut shapes);
    if shapes.is_empty() {
        return Err("skin sheet has no path with an id".into());
    }

    // Shelf-pack the cells in document order.
    struct Placed {
        shape: usize,
        cell: Cell,
        scale: f32,
        origin: (f32, f32),
    }
    let mut placed = Vec::new();
    let (mut cursor_x, mut cursor_y, mut row_height) = (0u32, 0u32, 0u32);
    for (index, shape) in shapes.iter().enumerate() {
        let (x0, y0, x1, y1) = shape.bounds();
        let width_units = (x1 - x0).max(1e-6);
        let height_units = (y1 - y0).max(1e-6);
        let scale = TARGET / width_units.max(height_units);
        let cell_width = (width_units * scale).ceil() as u32 + 2 * SPREAD;
        let cell_height = (height_units * scale).ceil() as u32 + 2 * SPREAD;
        if cursor_x > 0 && cursor_x + cell_width > WIDTH {
            cursor_x = 0;
            cursor_y += row_height;
            row_height = 0;
        }
        let cell = Cell {
            x: cursor_x,
            y: cursor_y,
            width: cell_width,
            height: cell_height,
        };
        placed.push(Placed {
            shape: index,
            cell,
            scale,
            origin: (x0, y0),
        });
        cursor_x += cell_width;
        row_height = row_height.max(cell_height);
    }

    let width = WIDTH;
    let height = (cursor_y + row_height).next_power_of_two().max(1);
    // Empty texels decode to +SPREAD (far outside): 0xFF.
    let mut pixels = vec![255u8; (width * height) as usize];
    for item in &placed {
        let shape = &shapes[item.shape];
        // The shape's outlines in cell texel coordinates.
        let local: Vec<Contour> = shape
            .contours
            .iter()
            .map(|contour| Contour {
                points: contour
                    .points
                    .iter()
                    .map(|p| {
                        Point::from_xy(
                            (p.x - item.origin.0) * item.scale + SPREAD as f32,
                            (p.y - item.origin.1) * item.scale + SPREAD as f32,
                        )
                    })
                    .collect(),
                closed: contour.closed,
            })
            .collect();
        for ty in 0..item.cell.height {
            for tx in 0..item.cell.width {
                let d = distance(&local, shape.rule, tx as f32 + 0.5, ty as f32 + 0.5);
                let v = (0.5 + 0.5 * (d / SPREAD as f32)).clamp(0.0, 1.0);
                let i = ((item.cell.y + ty) * width + item.cell.x + tx) as usize;
                pixels[i] = (v * 255.0).round() as u8;
            }
        }
    }

    let cells = placed
        .iter()
        .map(|item| (shapes[item.shape].name.clone(), item.cell))
        .collect();
    Ok(Atlas {
        width,
        height,
        pixels,
        cells,
    })
}

/// Walk the tree: groups recurse, paths with an id become shapes.
fn collect(nodes: &[usvg::Node], out: &mut Vec<Shape>) {
    for node in nodes {
        match node {
            usvg::Node::Group(group) => collect(group.children(), out),
            usvg::Node::Path(path) if !path.id().is_empty() => {
                let contours = flatten(path.data(), path.abs_transform());
                if contours.is_empty() {
                    continue;
                }
                let rule = path
                    .fill()
                    .map(|fill| fill.rule())
                    .unwrap_or(FillRule::NonZero);
                out.push(Shape {
                    name: path.id().to_string(),
                    contours,
                    rule,
                });
            }
            _ => {}
        }
    }
}

/// Flatten a `tiny-skia-path` into polylines, mapped by `transform`.
///
/// `usvg` hands us the path's own segments (already absolute within the
/// element, arcs converted to curve segments by its parser); an affine map
/// commutes with Bézier evaluation, so sampled control points can be mapped
/// either before or after — here: after, once per sampled point.
fn flatten(path: &tiny_skia_path::Path, transform: Transform) -> Vec<Contour> {
    let map = |point: Point| {
        let mut p = point;
        transform.map_point(&mut p);
        p
    };
    let mut contours: Vec<Contour> = Vec::new();
    let mut points: Vec<Point> = Vec::new();
    let mut closed = false;
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                if points.len() >= 2 {
                    contours.push(Contour {
                        points: std::mem::take(&mut points),
                        closed,
                    });
                }
                points.clear();
                closed = false;
                points.push(map(p));
            }
            PathSegment::LineTo(p) => points.push(map(p)),
            PathSegment::QuadTo(c, p) => {
                let a = points.last().copied().unwrap_or_else(|| map(c));
                let (c, p) = (map(c), map(p));
                for step in 1..=QUAD_STEPS {
                    let t = step as f32 / QUAD_STEPS as f32;
                    let u = 1.0 - t;
                    points.push(Point::from_xy(
                        u * u * a.x + 2.0 * u * t * c.x + t * t * p.x,
                        u * u * a.y + 2.0 * u * t * c.y + t * t * p.y,
                    ));
                }
            }
            PathSegment::CubicTo(c1, c2, p) => {
                let a = points.last().copied().unwrap_or_else(|| map(c1));
                let (c1, c2, p) = (map(c1), map(c2), map(p));
                for step in 1..=CUBIC_STEPS {
                    let t = step as f32 / CUBIC_STEPS as f32;
                    let u = 1.0 - t;
                    let (u2, t2) = (u * u, t * t);
                    points.push(Point::from_xy(
                        u2 * u * a.x + 3.0 * u2 * t * c1.x + 3.0 * u * t2 * c2.x + t2 * t * p.x,
                        u2 * u * a.y + 3.0 * u2 * t * c1.y + 3.0 * u * t2 * c2.y + t2 * t * p.y,
                    ));
                }
            }
            PathSegment::Close => closed = true,
        }
    }
    if points.len() >= 2 {
        contours.push(Contour { points, closed });
    }
    contours
}

/// The signed distance from `(px, py)` to the shape's contour: negative
/// inside, positive outside, in the contour's own units (texels here).
fn distance(contours: &[Contour], rule: FillRule, px: f32, py: f32) -> f32 {
    let mut nearest = f32::INFINITY;
    let mut winding = 0i32;
    let mut crossings = 0i32;
    for contour in contours {
        let n = contour.points.len();
        if n < 2 {
            continue;
        }
        let edges = if contour.closed { n } else { n - 1 };
        for i in 0..edges {
            let a = contour.points[i];
            let b = contour.points[(i + 1) % n];
            nearest = nearest.min(segment_distance_sq(a, b, px, py));

            // Winding number (nonzero rule) and +x ray crossings (even-odd).
            let side = (b.x - a.x) * (py - a.y) - (px - a.x) * (b.y - a.y);
            if a.y <= py {
                if b.y > py && side > 0.0 {
                    winding += 1;
                }
            } else if b.y <= py && side < 0.0 {
                winding -= 1;
            }
            if (a.y <= py) != (b.y <= py) {
                let x = a.x + (py - a.y) / (b.y - a.y) * (b.x - a.x);
                if x > px {
                    crossings += 1;
                }
            }
        }
    }
    let inside = match rule {
        FillRule::NonZero => winding != 0,
        FillRule::EvenOdd => crossings % 2 != 0,
    };
    let d = nearest.sqrt();
    if inside { -d } else { d }
}

/// Squared distance from `(px, py)` to the segment `a`–`b`.
fn segment_distance_sq(a: Point, b: Point, px: f32, py: f32) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 {
        (((px - a.x) * dx + (py - a.y) * dy) / len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (cx, cy) = (a.x + t * dx, a.y + t * dy);
    let (ex, ey) = (px - cx, py - cy);
    ex * ex + ey * ey
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sign convention and the clamping at the cell borders.
    #[test]
    fn square_sdf_is_centred_and_clamped() {
        let atlas = atlas(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
                 <path id="square" d="M 2 2 H 8 V 8 H 2 Z"/>
               </svg>"#,
        )
        .expect("parses");
        let cell = atlas.cells["square"];
        let at =
            |tx: u32, ty: u32| atlas.pixels[((cell.y + ty) * atlas.width + cell.x + tx) as usize];
        // Centre of the cell is deep inside: 0.
        assert!(at(cell.width / 2, cell.height / 2) < 128);
        // The corner texel is far outside: clamped to 0xFF.
        assert_eq!(at(0, 0), 255);
        assert_eq!(at(cell.width - 1, cell.height - 1), 255);
        // All four borders decode close to +1 (within half a texel of the clamp).
        for tx in 0..cell.width {
            assert!(at(tx, 0) >= 240 && at(tx, cell.height - 1) >= 240);
        }
        for ty in 0..cell.height {
            assert!(at(0, ty) >= 240 && at(cell.width - 1, ty) >= 240);
        }
    }

    /// An even-odd hole: the centre of the ring is outside the fill.
    #[test]
    fn even_odd_hole_reads_positive_inside_the_ring() {
        let atlas = atlas(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
                 <path id="ring" fill-rule="evenodd"
                       d="M 1 12 A 11 11 0 1 0 23 12 A 11 11 0 1 0 1 12 Z
                          M 7.4 12 A 4.6 4.6 0 1 1 16.6 12 A 4.6 4.6 0 1 1 7.4 12 Z"/>
               </svg>"#,
        )
        .expect("parses");
        let cell = atlas.cells["ring"];
        let at =
            |tx: u32, ty: u32| atlas.pixels[((cell.y + ty) * atlas.width + cell.x + tx) as usize];
        let (cx, cy) = (cell.width / 2, cell.height / 2);
        // Centre of the hole: outside (positive).
        assert!(
            at(cx, cy) > 128,
            "hole centre {} should be outside",
            at(cx, cy)
        );
        // On the ring's body (halfway to the edge, along +x): inside (negative).
        let ring_x = cx + (cell.width / 4);
        assert!(
            at(ring_x, cy) < 128,
            "ring body {} should be inside",
            at(ring_x, cy)
        );
    }
}
