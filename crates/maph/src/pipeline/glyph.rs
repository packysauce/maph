//! Glyph plots: sample a vector field on a grid and hand the renderer geometry.
//!
//! A [`VectorField`] is the vector twin of [`Volume`](super::work::Volume). It uses the same registry row and the
//! same flat [`Field`](crate::ir::Field) ABI, but its output is a list of [`Glyph`]s rather than a colour: a point,
//! the vector there, and its magnitude. A Bevy host can draw those as arrows, a mesh exporter can write them as an
//! OBJ, and a CPU preview can draw them as line segments.

use crate::gl::wgsl_nodes;
use crate::ir::WgslNode;

/// A regular grid of sample points in a box.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    /// The lower corner.
    pub min: [f32; 3],
    /// The upper corner.
    pub max: [f32; 3],
    /// How many cells along each axis.
    pub divisions: [u32; 3],
}

/// One sampled vector: where, what, and how fast.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    /// The sample point, at the centre of its grid cell.
    pub at: [f32; 3],
    /// The vector at that point.
    pub vector: [f32; 3],
    /// The Euclidean length of [`Glyph::vector`].
    pub magnitude: f32,
}

/// A vector field over a box, sampled on a grid.
///
/// The field must be a `V3 -> V3` WGSL node. The renderer is deliberately not part of this type: [`Glyph`] is the
/// output contract, so arrows, streamlines, and an OBJ export all consume the same samples.
#[derive(Clone, Copy, Debug)]
pub struct VectorField {
    /// The name of the edition row.
    pub name: &'static str,
    /// The WGSL node sampled, by name.
    pub field: &'static str,
    /// The grid.
    pub grid: Grid,
    /// The arrow length per unit of vector magnitude, for renderers that use one.
    pub scale: f32,
}

impl VectorField {
    /// A vector field over `[-π, π]³`, sampled at 9³ cell centres.
    pub const fn of(field: &'static str) -> Self {
        Self {
            name: field,
            field,
            grid: Grid {
                min: [-core::f32::consts::PI; 3],
                max: [core::f32::consts::PI; 3],
                divisions: [9, 9, 9],
            },
            scale: 0.22,
        }
    }

    /// Sample the field, one glyph per grid cell.
    pub fn glyphs(&self) -> Result<Vec<Glyph>, String> {
        let node = self.checked()?;
        let field = node
            .field
            .ok_or_else(|| format!("`{}` has no CPU field", self.field))?;
        let [nx, ny, nz] = self.grid.divisions;
        let [min_x, min_y, min_z] = self.grid.min;
        let [max_x, max_y, max_z] = self.grid.max;
        let mut glyphs = Vec::with_capacity((nx as usize) * (ny as usize) * (nz as usize));
        for ix in 0..nx {
            let x = min_x + (max_x - min_x) * ((ix as f32) + 0.5) / (nx as f32);
            for iy in 0..ny {
                let y = min_y + (max_y - min_y) * ((iy as f32) + 0.5) / (ny as f32);
                for iz in 0..nz {
                    let z = min_z + (max_z - min_z) * ((iz as f32) + 0.5) / (nz as f32);
                    let value = (field.at)(&[x, y, z]);
                    let vector = [value[0], value[1], value[2]];
                    let magnitude =
                        (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2])
                            .sqrt();
                    if magnitude.is_finite() {
                        glyphs.push(Glyph {
                            at: [x, y, z],
                            vector,
                            magnitude,
                        });
                    }
                }
            }
        }
        Ok(glyphs)
    }

    /// The root, after checking that it is a `V3 -> V3` vector field and the grid is usable.
    fn checked(&self) -> Result<&'static WgslNode, String> {
        let node = wgsl_nodes()
            .find(|node| node.name == self.field)
            .ok_or_else(|| format!("no WGSL node `{}`", self.field))?;
        let signature = node
            .signature
            .ok_or_else(|| format!("`{}` has no signature to bind", self.field))?;
        if signature.inputs.len() != 1 || signature.inputs[0].shape != "V3" {
            return Err(format!(
                "`{}` is not a field over space: it takes {} socket(s)",
                self.field,
                signature.inputs.len()
            ));
        }
        if signature.output != "V3" {
            return Err(format!(
                "`{}` returns `{}`, not a vector",
                self.field, signature.output
            ));
        }
        let [min_x, min_y, min_z] = self.grid.min;
        let [max_x, max_y, max_z] = self.grid.max;
        for (low, high) in [(min_x, max_x), (min_y, max_y), (min_z, max_z)] {
            if !(low < high) {
                return Err("the glyph grid is empty".to_string());
            }
            if !low.is_finite() || !high.is_finite() {
                return Err("the glyph grid is not finite".to_string());
            }
        }
        let mut points = 1usize;
        for divisions in self.grid.divisions {
            if divisions == 0 || divisions > 64 {
                return Err("a glyph grid axis is outside 1..=64".to_string());
            }
            points = points.saturating_mul(divisions as usize);
        }
        if points > 32_768 {
            return Err("the glyph grid has more than 32,768 cells".to_string());
        }
        if !(self.scale > 0.0) || !self.scale.is_finite() {
            return Err("the glyph scale is not positive and finite".to_string());
        }
        Ok(node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vector_field_samples_every_cell() {
        let glyphs = VectorField::of("abc_flow")
            .glyphs()
            .expect("abc_flow is a vector field");
        assert_eq!(glyphs.len(), 9 * 9 * 9);
        assert!(
            glyphs
                .iter()
                .all(|glyph| glyph.magnitude.is_finite() && glyph.magnitude > 0.0),
            "a sampled arrow has no length"
        );
    }

    #[test]
    fn a_vector_field_refuses_a_scalar() {
        assert!(VectorField::of("gyroid").glyphs().is_err());
        assert!(VectorField::of("zeta").glyphs().is_err());
    }

    #[test]
    fn a_vector_field_refuses_an_empty_grid() {
        let mut field = VectorField::of("abc_flow");
        field.grid.divisions[1] = 0;
        assert!(field.glyphs().is_err());
    }
}
