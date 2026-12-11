//! A work: one field, one window, one palette, and the fragment that shows it.
//!
//! The work is the **edition** the rest of the pipeline was missing. A [`Work`] names a WGSL root, the rectangle
//! of the plane it is sampled over, and the colour rule; [`Work::fragment`] emits a module a Bevy material can
//! load, and [`Work::cpu`] evaluates the same field through the same [`Field`](crate::ir::Field) row. The two
//! cannot disagree about the mathematics because they are the same body; they can disagree only about the
//! palette, which is written once here and read by both.
//!
//! # What is deliberately not here
//!
//! A camera, a palette editor, and compositing several fields. A work is one root over one rectangle, because
//! that is the unit the shader and the CPU sample can both honour without a scene graph. A second field is a
//! second work, and an edition is a list of them.

use crate::gl::{wgsl_nodes, wgsl_with_dependencies};
use crate::ir::WgslNode;

/// The rectangle of the plane a work samples.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    /// The lower corner, `(Re, Im)`.
    pub min: [f32; 2],
    /// The upper corner, `(Re, Im)`.
    pub max: [f32; 2],
}

/// The colour rule: phase → hue, magnitude → ring, and the time drift.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    /// Added to the hue, in turns. The same number as `DOMAIN_HUE`.
    pub turn: f32,
    /// The saturation of the hue.
    pub saturation: f32,
    /// How many rings one unit of `log|z|` draws.
    pub rings: f32,
}

/// What the field's value means.
#[derive(Clone, Copy, Debug)]
pub enum Plot {
    /// A complex value: hue is the argument, brightness is the modulus.
    Complex,
    /// A real value, with the range it is normalised against: a dark-to-light ramp.
    Scalar {
        /// The value mapped to the dark end.
        min: f32,
        /// The value mapped to the bright end.
        max: f32,
    },
    /// A real value that wraps: the range is one turn, and the value is the hue.
    ///
    /// This is the right plot for an argument, a phase, or any quantity where `min` and `max` are the same
    /// direction. The scale is cyclic, so the two ends of the range meet in colour.
    Cyclic {
        /// The value at the start of the turn.
        min: f32,
        /// The value at the end of the turn.
        max: f32,
    },
}

/// One field, one rectangle, one palette.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    /// The name of the edition row.
    pub name: &'static str,
    /// The WGSL node sampled, by name.
    pub field: &'static str,
    /// The rectangle of the plane.
    pub window: Window,
    /// The colour rule.
    pub palette: Palette,
    /// What the value means.
    pub plot: Plot,
}

impl Work {
    /// A work over the default window and palette.
    pub const fn of(field: &'static str, plot: Plot) -> Self {
        Self {
            name: field,
            field,
            window: Window {
                min: [-2.0, -8.0],
                max: [4.0, 8.0],
            },
            palette: Palette {
                turn: 0.32,
                saturation: 0.86,
                rings: 1.5,
            },
            plot,
        }
    }

    /// The WGSL module: the field and its dependencies, a uniform block, and a fragment entry point.
    pub fn fragment(&self) -> Result<String, String> {
        let node = self.checked()?;
        let hsv = wgsl_nodes()
            .find(|node| node.name == "hsv")
            .ok_or_else(|| "`hsv` has no WGSL row".to_string())?;
        let dependencies = wgsl_with_dependencies(&[node.root, hsv.root]);
        // The node name and the function name are not the same thing: `phase` is the row, `arg_zeta` is the body.
        let function = node.root.name;
        let [min_x, min_y] = self.window.min;
        let [max_x, max_y] = self.window.max;
        let (min_x, min_y) = (literal(min_x)?, literal(min_y)?);
        let (max_x, max_y) = (literal(max_x)?, literal(max_y)?);
        let plot = self.plot_body(function, "uniforms.time")?;
        Ok(format!(
            "// {name}: {field}\n\
             struct Uniforms {{\n\
             \x20   resolution: vec2<f32>,\n\
             \x20   time: f32,\n\
             \x20   _pad: f32,\n\
             }};\n\
             @group(0) @binding(0) var<uniform> uniforms: Uniforms;\n\n\
             {dependencies}\n\
             @fragment\n\
             fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {{\n\
             \x20   let uv = position.xy / uniforms.resolution;\n\
             \x20   let s = vec2<f32>(mix({min_x}, {max_x}, uv.x), mix({min_y}, {max_y}, uv.y));\n\
             {plot}\n\
             }}\n",
            name = self.name,
            field = self.field
        ))
    }

    /// The statements that turn `s` into a colour.
    ///
    /// A target has already defined `s` and hands in the expression for time. The standalone fragment and the
    /// Bevy module both call this, so the palette is one formula rather than two that can drift.
    fn plot_body(&self, function: &str, time: &str) -> Result<String, String> {
        let saturation = literal(self.palette.saturation)?;
        let tau = literal(core::f32::consts::TAU)?;
        Ok(match self.plot {
            Plot::Complex => {
                let turn = literal(self.palette.turn)?;
                let rings = literal(self.palette.rings)?;
                format!(
                    "    let z = {field}(s);\n\
                     \x20   let hue = fract(atan2(z.y, z.x) / {tau} + 0.5 + {turn} + 0.02 * {time});\n\
                     \x20   let ring = 0.82 + 0.18 * cos({tau} * log(length(z) + 1.0e-12) * {rings});\n\
                     \x20   let rgb = hsv(hue, {saturation}, ring);\n\
                     \x20   return vec4<f32>(rgb, 1.0);",
                    field = function
                )
            }
            Plot::Scalar { min, max } => {
                let low = literal(min)?;
                let span = literal(max - min)?;
                format!(
                    "    let v = {field}(s);\n\
                     \x20   let t = clamp((v - {low}) / {span}, 0.0, 1.0);\n\
                     \x20   let dark = vec3<f32>(0.02, 0.02, 0.16);\n\
                     \x20   let mid = vec3<f32>(0.0, 0.55, 0.55);\n\
                     \x20   let bright = vec3<f32>(1.0, 0.85, 0.25);\n\
                     \x20   let rgb = mix(\n\
                     \x20       mix(dark, mid, clamp(t * 2.0, 0.0, 1.0)),\n\
                     \x20       bright,\n\
                     \x20       clamp((t - 0.5) * 2.0, 0.0, 1.0),\n\
                     \x20   );\n\
                     \x20   return vec4<f32>(rgb, 1.0);",
                    field = function
                )
            }
            Plot::Cyclic { min, max } => {
                let low = literal(min)?;
                let span = literal(max - min)?;
                let turn = literal(self.palette.turn)?;
                format!(
                    "    let v = {field}(s);\n\
                     \x20   let hue = fract((v - {low}) / {span} + {turn} + 0.02 * {time});\n\
                     \x20   let rgb = hsv(hue, {saturation}, 0.95);\n\
                     \x20   return vec4<f32>(rgb, 1.0);",
                    field = function
                )
            }
        })
    }

    /// The Bevy `Material2d` module: the same body, with Bevy's vertex output and material bind group.
    ///
    /// `params.x` is the time in seconds; `mesh.uv` is the plane coordinate. The module is WESL, so it imports
    /// Bevy's `VertexOutput` and uses `constants::MATERIAL_BIND_GROUP`; the field functions and the plot body are
    /// exactly the ones the standalone fragment carries.
    pub fn bevy_fragment(&self) -> Result<String, String> {
        let node = self.checked()?;
        let hsv = wgsl_nodes()
            .find(|node| node.name == "hsv")
            .ok_or_else(|| "`hsv` has no WGSL row".to_string())?;
        let dependencies = wgsl_with_dependencies(&[node.root, hsv.root]);
        let function = node.root.name;
        let [min_x, min_y] = self.window.min;
        let [max_x, max_y] = self.window.max;
        let (min_x, min_y) = (literal(min_x)?, literal(min_y)?);
        let (max_x, max_y) = (literal(max_x)?, literal(max_y)?);
        let plot = self.plot_body(function, "params.x")?;
        Ok(format!(
            "// {name}: {field} -- Bevy Material2d\n\
             import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;\n\
             @group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: vec4<f32>;\n\n\
             {dependencies}\n\
             @fragment\n\
             fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {{\n\
             \x20   let uv = mesh.uv;\n\
             \x20   let s = vec2<f32>(mix({min_x}, {max_x}, uv.x), mix({min_y}, {max_y}, uv.y));\n\
             {plot}\n\
             }}\n",
            name = self.name,
            field = self.field
        ))
    }

    /// The same pixel, on the CPU, through the field row.
    ///
    /// `at` is in `[0, 1]²`, with the origin at the window's lower corner; that is the same coordinate the
    /// fragment gets from `position.xy / resolution`.
    pub fn cpu(&self, at: [f32; 2]) -> Result<[f32; 4], String> {
        let node = self.checked()?;
        let field = node
            .field
            .ok_or_else(|| format!("`{}` has no CPU field", self.field))?;
        let s = [
            self.window.min[0] + (self.window.max[0] - self.window.min[0]) * at[0],
            self.window.min[1] + (self.window.max[1] - self.window.min[1]) * at[1],
        ];
        let value = (field.at)(&s);
        let rgb = match self.plot {
            Plot::Complex => {
                let re = value[0];
                let im = value[1];
                let hue = (im.atan2(re) / core::f32::consts::TAU + 0.5 + self.palette.turn).fract();
                let ring = 0.82
                    + 0.18
                        * (core::f32::consts::TAU
                            * (re.hypot(im) + 1.0e-12).ln()
                            * self.palette.rings)
                            .cos();
                let rgb = crate::gl::zeta::hsv(hue, self.palette.saturation, ring);
                [rgb.x, rgb.y, rgb.z]
            }
            Plot::Scalar { min, max } => {
                let level = ((value[0] - min) / (max - min)).clamp(0.0, 1.0);
                ramp(level)
            }
            Plot::Cyclic { min, max } => {
                let hue = ((value[0] - min) / (max - min) + self.palette.turn).fract();
                let rgb = crate::gl::zeta::hsv(hue, self.palette.saturation, 0.95);
                [rgb.x, rgb.y, rgb.z]
            }
        };
        Ok([rgb[0], rgb[1], rgb[2], 1.0])
    }

    /// The root, after checking that the plot and the signature agree and every literal is writable.
    fn checked(&self) -> Result<&'static WgslNode, String> {
        let node = wgsl_nodes()
            .find(|node| node.name == self.field)
            .ok_or_else(|| format!("no WGSL node `{}`", self.field))?;
        let signature = node
            .signature
            .ok_or_else(|| format!("`{}` has no signature to bind", self.field))?;
        if signature.inputs.len() != 1 || signature.inputs[0].shape != "V2" {
            return Err(format!(
                "`{}` is not a field over the plane: it takes {} socket(s)",
                self.field,
                signature.inputs.len()
            ));
        }
        match self.plot {
            Plot::Complex if signature.output != "V2" => {
                return Err(format!(
                    "`{}` returns `{}`, not a complex value",
                    self.field, signature.output
                ));
            }
            Plot::Scalar { min, max } | Plot::Cyclic { min, max } => {
                if signature.output != "f32" {
                    return Err(format!(
                        "`{}` returns `{}`, not a real value",
                        self.field, signature.output
                    ));
                }
                if !(min < max) {
                    return Err(format!("`{}` has an empty scalar range", self.field));
                }
            }
            Plot::Complex => {}
        }
        let [min_x, min_y] = self.window.min;
        let [max_x, max_y] = self.window.max;
        if !(min_x < max_x && min_y < max_y) {
            return Err("the window is empty".to_string());
        }
        if !(0.0..=1.0).contains(&self.palette.saturation) {
            return Err("saturation is outside [0, 1]".to_string());
        }
        if !(self.palette.rings > 0.0) {
            return Err("the ring count is not positive".to_string());
        }
        for value in [
            min_x,
            min_y,
            max_x,
            max_y,
            self.palette.turn,
            self.palette.saturation,
            self.palette.rings,
        ] {
            literal(value)?;
        }
        Ok(node)
    }
}

/// A finite `f32` as a WGSL literal. `Debug` keeps the decimal point, which `Display` drops for `1.0`.
fn literal(value: f32) -> Result<String, String> {
    if !value.is_finite() {
        return Err(format!("`{value}` is not a finite shader literal"));
    }
    Ok(format!("{value:?}"))
}

/// The scalar ramp, as the fragment spells it: dark → teal → amber.
fn ramp(t: f32) -> [f32; 3] {
    let dark = crate::gl::V3 {
        x: 0.02,
        y: 0.02,
        z: 0.16,
    };
    let mid = crate::gl::V3 {
        x: 0.0,
        y: 0.55,
        z: 0.55,
    };
    let bright = crate::gl::V3 {
        x: 1.0,
        y: 0.85,
        z: 0.25,
    };
    let first = crate::gl::mix_col(dark, mid, (t * 2.0).clamp(0.0, 1.0));
    let out = crate::gl::mix_col(first, bright, ((t - 0.5) * 2.0).clamp(0.0, 1.0));
    [out.x, out.y, out.z]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_work_emits_a_fragment_that_calls_its_field() {
        let text = Work::of("zeta", Plot::Complex)
            .fragment()
            .expect("zeta is a field");
        for required in [
            "@fragment",
            "fn zeta(",
            "uniforms.time",
            "hsv(",
            "let s = vec2<f32>",
        ] {
            assert!(text.contains(required), "missing `{required}`:\n{text}");
        }
        assert!(text.contains("uniforms.resolution"), "{text}");
    }

    #[test]
    fn a_scalar_work_clamps_its_range() {
        let text = Work::of(
            "phase",
            Plot::Scalar {
                min: -3.0,
                max: 3.0,
            },
        )
        .fragment()
        .expect("phase is a scalar field");
        assert!(text.contains("fn arg_zeta("), "{text}");
        assert!(text.contains("let v = arg_zeta(s);"), "{text}");
        assert!(text.contains("clamp((v - -3.0) / 6.0, 0.0, 1.0)"), "{text}");
    }

    #[test]
    fn a_work_samples_the_same_field_on_the_cpu() {
        let work = Work::of("zeta", Plot::Complex);
        // The centre of the default window is s = 1, which is the pole; sample a pixel beside it.
        let pixel = work.cpu([0.25, 0.5]).expect("zeta is a field");
        assert!(pixel.iter().all(|value| value.is_finite()), "{pixel:?}");
        assert_eq!(pixel[3], 1.0);
        assert!((0.0..=1.0).contains(&pixel[0]));
        assert!((0.0..=1.0).contains(&pixel[1]));
        assert!((0.0..=1.0).contains(&pixel[2]));
    }

    #[test]
    fn a_plot_that_does_not_match_the_signature_is_refused() {
        assert!(Work::of("phase", Plot::Complex).fragment().is_err());
        assert!(
            Work::of("zeta", Plot::Scalar { min: 0.0, max: 1.0 })
                .fragment()
                .is_err()
        );
    }

    #[test]
    fn a_cyclic_plot_spins_the_hue() {
        let text = Work::of(
            "phase",
            Plot::Cyclic {
                min: -core::f32::consts::PI,
                max: core::f32::consts::PI,
            },
        )
        .fragment()
        .expect("phase is a cyclic field");
        assert!(
            text.contains("fract((v - -3.1415927) / 6.2831855 + 0.32"),
            "{text}"
        );
        assert!(text.contains("hsv(hue, 0.86, 0.95)"), "{text}");
    }

    #[test]
    fn a_bevy_fragment_uses_the_material_bind_group() {
        let text = Work::of("zeta", Plot::Complex)
            .bevy_fragment()
            .expect("zeta has a Bevy module");
        for required in [
            "import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;",
            "@group(constants::MATERIAL_BIND_GROUP) @binding(0)",
            "fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32>",
            "let uv = mesh.uv;",
            "params.x",
            "fn zeta(",
        ] {
            assert!(text.contains(required), "missing `{required}`:\n{text}");
        }
    }

    #[test]
    fn a_scalar_plot_uses_the_ramp() {
        let text = Work::of(
            "phase",
            Plot::Scalar {
                min: -3.0,
                max: 3.0,
            },
        )
        .fragment()
        .expect("phase is a scalar field");
        assert!(
            text.contains("let dark = vec3<f32>(0.02, 0.02, 0.16)"),
            "{text}"
        );
        let pixel = Work::of(
            "phase",
            Plot::Scalar {
                min: -3.0,
                max: 3.0,
            },
        )
        .cpu([0.1, 0.5])
        .expect("phase is a field");
        assert!(pixel.iter().all(|value| value.is_finite()), "{pixel:?}");
    }

    #[test]
    fn an_empty_window_is_refused() {
        let mut work = Work::of("zeta", Plot::Complex);
        work.window.max[0] = work.window.min[0];
        assert!(work.fragment().is_err());
        assert!(work.cpu([0.5, 0.5]).is_err());
    }
}
