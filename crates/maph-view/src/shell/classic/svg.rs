//! Figma's SVG export into a Vello scene, images included.
//!
//! `vello_svg`'s own walker wraps **every** `<g>` in a bounding-box clip
//! layer and drops raster images. A Figma export has thousands of groups
//! (2414 layers here, nesting six deep), and on this machine Vello's renderer
//! gives up past ~462 clip layers and draws a blank canvas — so the walk goes
//! through this module: a layer is pushed only where SVG asks for one (a clip
//! path, group opacity, or a blend mode); brush conversion still comes from
//! `vello_svg::util`.
//!
//! Raster images — `<image>` and Figma's `<pattern>` fills (an uploaded PNG
//! painted into a path's bounding box, `patternContentUnits="objectBoundingBox"`)
//! — are decoded with `png` into `peniko::ImageData` and drawn as image
//! brushes (Vello uploads CPU-resident images itself). Masks and filter
//! effects are skipped (no error box): Figma uses them for drop shadows and
//! stroke outline tricks, so the export keeps its geometry and loses its soft
//! shadows.

use std::sync::Arc;

use bevy::prelude::*;
use bevy_vello::prelude::VelloSvg;
use bevy_vello::vello;
use bevy_vello::vello_svg::{self, usvg};
use vello::kurbo::{Affine, BezPath, Rect};
use vello::peniko::{
    self, BlendMode, Blob, Brush, Fill, ImageAlphaType, ImageBrush, ImageData, ImageFormat, Mix,
};

/// Build a `VelloSvg` asset from an SVG document.
pub fn build(document: &str) -> Result<VelloSvg, String> {
    let tree = usvg::Tree::from_str(document, &usvg::Options::default())
        .map_err(|error| format!("classic sheet does not parse: {error}"))?;
    let size = tree.size();
    let mut sink = Sink {
        scene: vello::Scene::new(),
        skipped: 0,
        layers: 0,
    };
    walk_group(&mut sink, tree.root(), Affine::IDENTITY);
    info!(
        "classic svg: {}×{}, {} layer(s), {} raster paint(s) skipped",
        size.width(),
        size.height(),
        sink.layers,
        sink.skipped
    );
    Ok(VelloSvg {
        scene: Arc::new(sink.scene),
        width: size.width(),
        height: size.height(),
        alpha: 1.0,
    })
}

/// The walk: a `vello::Scene` under construction plus counters.
struct Sink {
    scene: vello::Scene,
    skipped: usize,
    layers: usize,
}

/// Walk a group's children. `base` is the transform applied on top of each
/// node's own absolute transform (identity in practice: usvg's absolute
/// transforms already carry the ancestors).
fn walk_group(sink: &mut Sink, group: &usvg::Group, base: Affine) {
    for node in group.children() {
        let transform = base * vello_svg::util::to_affine(&node.abs_transform());
        match node {
            usvg::Node::Group(child) => walk_child(sink, child, base, transform),
            usvg::Node::Path(path) => draw_path(sink, path, transform),
            usvg::Node::Image(image) => {
                if image.is_visible() {
                    draw_image(sink, image, transform);
                }
            }
            // The Figma export's text is already outlines; SVG <text> is skipped.
            usvg::Node::Text(_) => {}
        }
    }
}

/// A nested group: push a layer only when the group asks for one — a clip
/// path, group opacity or a blend mode — then walk its children.
fn walk_child(sink: &mut Sink, group: &usvg::Group, base: Affine, transform: Affine) {
    let alpha = group.opacity().get();
    let blend = blend_mode(group.blend_mode());
    let clip = group
        .clip_path()
        .and_then(|clip| clip.root().children().first())
        .and_then(|node| match node {
            usvg::Node::Path(path) => Some(vello_svg::util::to_bez_path(path)),
            _ => None,
        });
    let needs_layer = clip.is_some() || alpha < 1.0 || blend.mix != Mix::Normal;
    if needs_layer {
        sink.layers += 1;
        match clip {
            Some(path) => sink
                .scene
                .push_layer(Fill::NonZero, blend, alpha, transform, &path),
            None => {
                let bb = group.layer_bounding_box();
                let rect = Rect::from_origin_size(
                    (bb.x() as f64, bb.y() as f64),
                    (bb.width() as f64, bb.height() as f64),
                );
                sink.scene
                    .push_layer(Fill::NonZero, blend, alpha, transform, &rect);
            }
        }
    }
    walk_group(sink, group, base);
    if needs_layer {
        sink.scene.pop_layer();
    }
}

/// One path: fill and stroke in paint order, pattern fills included.
fn draw_path(sink: &mut Sink, path: &usvg::Path, transform: Affine) {
    if !path.is_visible() {
        return;
    }
    let local = vello_svg::util::to_bez_path(path);
    let fill = |sink: &mut Sink| {
        let Some(paint) = path.fill() else { return };
        match paint.paint() {
            usvg::Paint::Pattern(pattern) => {
                fill_pattern(sink, paint, pattern, path, transform, &local);
            }
            brush => {
                if let Some((brush, brush_transform)) =
                    vello_svg::util::to_brush(brush, paint.opacity())
                {
                    sink.scene.fill(
                        fill_rule(paint.rule()),
                        transform,
                        &brush,
                        Some(brush_transform),
                        &local,
                    );
                }
            }
        }
    };
    let stroke = |sink: &mut Sink| {
        let Some(paint) = path.stroke() else { return };
        if let Some((brush, brush_transform)) =
            vello_svg::util::to_brush(paint.paint(), paint.opacity())
        {
            sink.scene.stroke(
                &vello_svg::util::to_stroke(paint),
                transform,
                &brush,
                Some(brush_transform),
                &local,
            );
        }
    };
    match path.paint_order() {
        usvg::PaintOrder::FillAndStroke => {
            fill(sink);
            stroke(sink);
        }
        usvg::PaintOrder::StrokeAndFill => {
            stroke(sink);
            fill(sink);
        }
    }
}

/// A pattern fill: Figma paints uploaded images this way — a unit-square
/// pattern (`objectBoundingBox` content) whose content is one PNG, mapped
/// into the path's own bounding box and clipped by the path.
fn fill_pattern(
    sink: &mut Sink,
    fill: &usvg::Fill,
    pattern: &usvg::Pattern,
    path: &usvg::Path,
    transform: Affine,
    local: &BezPath,
) {
    let Some(image) = first_image(pattern.root()) else {
        sink.skipped += 1;
        return;
    };
    if !image.is_visible() {
        return;
    }
    let Some((brush, to_pattern)) = sink.raster(image) else {
        return;
    };
    let bb = path.bounding_box();
    let box_map = Affine::new([
        bb.width() as f64,
        0.0,
        0.0,
        bb.height() as f64,
        bb.x() as f64,
        bb.y() as f64,
    ]);
    sink.scene.fill(
        fill_rule(fill.rule()),
        transform,
        &Brush::Image(brush.with_alpha(fill.opacity().get())),
        Some(box_map * to_pattern),
        local,
    );
}

/// A direct `<image>` element at its absolute transform.
fn draw_image(sink: &mut Sink, image: &usvg::Image, transform: Affine) {
    if let Some((brush, natural)) = sink.raster(image) {
        sink.scene.draw_image(&brush, transform * natural);
    }
}

impl Sink {
    /// Decode an `usvg` raster image into a `peniko::ImageData` brush; returns
    /// the brush and the affine mapping image pixels to canvas units.
    fn raster(&mut self, image: &usvg::Image) -> Option<(ImageBrush, Affine)> {
        let usvg::ImageKind::PNG(bytes) = image.kind() else {
            self.skipped += 1;
            return None;
        };
        let Some((width, height, pixels)) = decode_png(bytes) else {
            self.skipped += 1;
            return None;
        };
        let data = ImageData {
            data: Blob::from(pixels),
            format: ImageFormat::Rgba8,
            alpha_type: ImageAlphaType::Alpha,
            width,
            height,
        };
        Some((
            ImageBrush::new(data),
            vello_svg::util::to_affine(&image.abs_transform()),
        ))
    }
}

fn fill_rule(rule: usvg::FillRule) -> Fill {
    match rule {
        usvg::FillRule::NonZero => Fill::NonZero,
        usvg::FillRule::EvenOdd => Fill::EvenOdd,
    }
}

/// `usvg`'s blend modes onto `peniko`'s (vello_svg's mapping).
fn blend_mode(mode: usvg::BlendMode) -> BlendMode {
    let mix = match mode {
        usvg::BlendMode::Normal => Mix::Normal,
        usvg::BlendMode::Multiply => Mix::Multiply,
        usvg::BlendMode::Screen => Mix::Screen,
        usvg::BlendMode::Overlay => Mix::Overlay,
        usvg::BlendMode::Darken => Mix::Darken,
        usvg::BlendMode::Lighten => Mix::Lighten,
        usvg::BlendMode::ColorDodge => Mix::ColorDodge,
        usvg::BlendMode::ColorBurn => Mix::ColorBurn,
        usvg::BlendMode::HardLight => Mix::HardLight,
        usvg::BlendMode::SoftLight => Mix::SoftLight,
        usvg::BlendMode::Difference => Mix::Difference,
        usvg::BlendMode::Exclusion => Mix::Exclusion,
        usvg::BlendMode::Hue => Mix::Hue,
        usvg::BlendMode::Saturation => Mix::Saturation,
        usvg::BlendMode::Color => Mix::Color,
        usvg::BlendMode::Luminosity => Mix::Luminosity,
    };
    BlendMode {
        mix,
        compose: peniko::Compose::SrcOver,
    }
}

/// The first image inside a pattern's content group.
fn first_image(group: &usvg::Group) -> Option<&usvg::Image> {
    for node in group.children() {
        match node {
            usvg::Node::Image(image) => return Some(image),
            usvg::Node::Group(group) => {
                if let Some(found) = first_image(group) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

/// PNG bytes to `(width, height, RGBA8 pixels)`.
fn decode_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buffer).ok()?;
    let data = &buffer[..frame.buffer_size()];
    let pixels = match frame.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => data
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => data
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some((frame.width, frame.height, pixels))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The decoder handles a straight RGBA PNG (the form Figma embeds).
    #[test]
    fn decodes_rgba_png() {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, 2, 1);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer
                .write_image_data(&[255, 0, 0, 255, 0, 0, 255, 128])
                .unwrap();
        }
        let (w, h, pixels) = decode_png(&out).expect("decodes");
        assert_eq!((w, h), (2, 1));
        assert_eq!(pixels, vec![255, 0, 0, 255, 0, 0, 255, 128]);
    }
}
