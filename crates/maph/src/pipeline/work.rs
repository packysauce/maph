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

/// The box a volume samples, in world space.
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    /// The lower corner.
    pub min: [f32; 3],
    /// The upper corner.
    pub max: [f32; 3],
}

/// The orbit camera a volume is seen through.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    /// The azimuth, in radians.
    pub yaw: f32,
    /// The elevation, in radians.
    pub pitch: f32,
    /// The distance from the target to the eye.
    pub distance: f32,
    /// The vertical field of view, in radians.
    pub fov: f32,
    /// The yaw drift per second of `params.x`, in radians.
    pub spin: f32,
}

/// A scalar field over a box, rendered by raymarching.
///
/// The CPU and the fragment share the camera, the transfer function, and the step count; only the field call is
/// abstracted, because that is the one row the visitor provides. [`Volume::cpu`] marches the same ray the shader
/// marches, so a PNG is a preview of the fragment rather than a second implementation of it.
#[derive(Clone, Copy, Debug)]
pub struct Volume {
    /// The name of the edition row.
    pub name: &'static str,
    /// The WGSL node sampled, by name. It must take a `V3` and return an `f32`.
    pub field: &'static str,
    /// The box raymarched.
    pub bounds: Bounds,
    /// The scalar range mapped to `[0, 1]`.
    pub range: [f32; 2],
    /// The colour rule.
    pub palette: Palette,
    /// The camera.
    pub camera: Camera,
    /// How many samples along each ray.
    pub steps: u32,
    /// The extinction per unit of density and length.
    pub density: f32,
}

impl Volume {
    /// A volume over the unit-ish box, through the default camera.
    pub const fn of(field: &'static str) -> Self {
        Self {
            name: field,
            field,
            bounds: Bounds {
                min: [-1.25, -1.25, -1.25],
                max: [1.25, 1.25, 1.25],
            },
            range: [0.0, 1.0],
            palette: Palette {
                turn: 0.15,
                saturation: 0.85,
                rings: 0.35,
            },
            camera: Camera {
                yaw: 0.65,
                pitch: 0.32,
                distance: 3.2,
                fov: 0.95,
                spin: 0.18,
            },
            steps: 160,
            density: 3.0,
        }
    }

    /// The standalone WGSL fragment.
    pub fn fragment(&self) -> Result<String, String> {
        let (dependencies, body) = self.parts("uniforms.resolution.x / uniforms.resolution.y")?;
        Ok(format!(
            "// {name}: {field} -- volume\n\
             struct Uniforms {{\n\
             \x20   resolution: vec2<f32>,\n\
             \x20   time: f32,\n\
             \x20   _pad: f32,\n\
             }};\n\
             @group(0) @binding(0) var<uniform> uniforms: Uniforms;\n\n\
             {dependencies}\n\
             {body}\n\
             @fragment\n\
             fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {{\n\
             \x20   let uv = position.xy / uniforms.resolution;\n\
             \x20   return march(uv, uniforms.time, 0.0, 0.0, 1.0);\n\
             }}\n",
            name = self.name,
            field = self.field
        ))
    }

    /// The Bevy `Material2d` module: the same ray, with `params.x` as time.
    pub fn bevy_fragment(&self) -> Result<String, String> {
        let (dependencies, body) = self.parts("1.0")?;
        Ok(format!(
            "// {name}: {field} -- Bevy Material2d volume\n\
             import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;\n\
             @group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: vec4<f32>;\n\n\
             {dependencies}\n\
             {body}\n\
             @fragment\n\
             fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {{\n\
             \x20   return march(mesh.uv, params.x, params.y, params.z, params.w);\n\
             }}\n",
            name = self.name,
            field = self.field
        ))
    }

    /// The dependencies, then the `march` function with the target's time and aspect expressions.
    fn parts(&self, aspect: &str) -> Result<(String, String), String> {
        let node = self.checked()?;
        let hsv = wgsl_nodes()
            .find(|node| node.name == "hsv")
            .ok_or_else(|| "`hsv` has no WGSL row".to_string())?;
        let dependencies = wgsl_with_dependencies(&[node.root, hsv.root]);
        let function = node.root.name;
        let [min_x, min_y, min_z] = self.bounds.min;
        let [max_x, max_y, max_z] = self.bounds.max;
        let [low, high] = self.range;
        let span = high - low;
        let (min_x, min_y, min_z) = (literal(min_x)?, literal(min_y)?, literal(min_z)?);
        let (max_x, max_y, max_z) = (literal(max_x)?, literal(max_y)?, literal(max_z)?);
        let (low, span) = (literal(low)?, literal(span)?);
        let density = literal(self.density)?;
        let turn = literal(self.palette.turn)?;
        let saturation = literal(self.palette.saturation)?;
        let rings = literal(self.palette.rings)?;
        let yaw = literal(self.camera.yaw)?;
        let pitch = literal(self.camera.pitch)?;
        let distance = literal(self.camera.distance)?;
        let fov = literal(self.camera.fov)?;
        let spin = literal(self.camera.spin)?;
        let [cx, cy, cz] = [
            (self.bounds.min[0] + self.bounds.max[0]) * 0.5,
            (self.bounds.min[1] + self.bounds.max[1]) * 0.5,
            (self.bounds.min[2] + self.bounds.max[2]) * 0.5,
        ];
        let (cx, cy, cz) = (literal(cx)?, literal(cy)?, literal(cz)?);
        let steps = self.steps;
        let steps_f = format!("{steps}.0");
        let body = format!(
            "fn march(uv: vec2<f32>, time: f32, yaw_offset: f32, pitch_offset: f32, zoom: f32) -> vec4<f32> {{\n\
             \x20   let aspect: f32 = {aspect};\n\
             \x20   let yaw: f32 = {yaw} + {spin} * time + yaw_offset;\n\
             \x20   let pitch: f32 = clamp({pitch} + pitch_offset, -1.45, 1.45);\n\
             \x20   let focus = vec3<f32>({cx}, {cy}, {cz});\n\
             \x20   let distance: f32 = {distance} * clamp(zoom, 0.3, 4.0);\n\
             \x20   let eye = focus + distance * vec3<f32>(cos(pitch) * sin(yaw), sin(pitch), cos(pitch) * cos(yaw));\n\
             \x20   let forward = normalize(focus - eye);\n\
             \x20   let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)));\n\
             \x20   let up = cross(right, forward);\n\
             \x20   let ndc = vec2<f32>(uv.x * 2.0 - 1.0, uv.y * 2.0 - 1.0);\n\
             \x20   let half = tan(0.5 * {fov});\n\
             \x20   let rd = normalize(forward + half * (ndc.x * aspect * right + ndc.y * up));\n\
             \x20   let low = vec3<f32>({min_x}, {min_y}, {min_z});\n\
             \x20   let high = vec3<f32>({max_x}, {max_y}, {max_z});\n\
             \x20   let inv = 1.0 / rd;\n\
             \x20   let t0 = (low - eye) * inv;\n\
             \x20   let t1 = (high - eye) * inv;\n\
             \x20   let t_near = max(max(min(t0.x, t1.x), min(t0.y, t1.y)), min(t0.z, t1.z));\n\
             \x20   let t_far = min(min(max(t0.x, t1.x), max(t0.y, t1.y)), max(t0.z, t1.z));\n\
             \x20   let start = max(t_near, 0.0);\n\
             \x20   let background = mix(vec3<f32>(0.005, 0.008, 0.02), vec3<f32>(0.02, 0.015, 0.05), uv.y);\n\
             \x20   if (t_far <= start) {{ return vec4<f32>(background, 1.0); }}\n\
             \x20   let dt = (t_far - start) / {steps_f};\n\
             \x20   var t = start + 0.5 * dt;\n\
             \x20   var acc = vec3<f32>(0.0);\n\
             \x20   var trans = 1.0;\n\
             \x20   for (var i: i32 = 0; i < {steps}; i = i + 1) {{\n\
             \x20       let point = eye + rd * t;\n\
             \x20       let v = {field}(point);\n\
             \x20       let raw = clamp((v - {low}) / {span}, 0.0, 1.0);\n\
             \x20       let q = smoothstep(0.35, 0.85, raw);\n\
             \x20       let density = q * q * {density} * dt;\n\
             \x20       let alpha = 1.0 - exp(-density);\n\
             \x20       let azimuth = atan2(point.z, point.x) * 0.15915494 + 0.5;\n\
             \x20       let hue = fract(azimuth + {turn} + {rings} * q + 0.02 * time);\n\
             \x20       let rgb = hsv(hue, {saturation}, 0.35 + 0.65 * q);\n\
             \x20       acc = acc + trans * alpha * rgb;\n\
             \x20       trans = trans * (1.0 - alpha);\n\
             \x20       t = t + dt;\n\
             \x20       if (trans < 0.01) {{ break; }}\n\
             \x20   }}\n\
             \x20   return vec4<f32>(acc + trans * background, 1.0);\n\
             }}\n",
            field = function
        );
        Ok((dependencies, body))
    }

    /// The same pixel, on the CPU, through the field row.
    pub fn cpu(&self, at: [f32; 2], time: f32) -> Result<[f32; 4], String> {
        let node = self.checked()?;
        let field = node
            .field
            .ok_or_else(|| format!("`{}` has no CPU field", self.field))?;
        let [min_x, min_y, min_z] = self.bounds.min;
        let [max_x, max_y, max_z] = self.bounds.max;
        let [low, high] = self.range;
        let span = high - low;
        let yaw = self.camera.yaw + self.camera.spin * time;
        let pitch = self.camera.pitch;
        let centre = [
            (min_x + max_x) * 0.5,
            (min_y + max_y) * 0.5,
            (min_z + max_z) * 0.5,
        ];
        let eye = [
            centre[0] + self.camera.distance * pitch.cos() * yaw.sin(),
            centre[1] + self.camera.distance * pitch.sin(),
            centre[2] + self.camera.distance * pitch.cos() * yaw.cos(),
        ];
        let forward = normalize(sub(centre, eye));
        let right = normalize(cross(forward, [0.0, 1.0, 0.0]));
        let up = cross(right, forward);
        let p = [at[0] * 2.0 - 1.0, at[1] * 2.0 - 1.0];
        let half = (0.5 * self.camera.fov).tan();
        let rd = normalize([
            forward[0] + half * (p[0] * right[0] + p[1] * up[0]),
            forward[1] + half * (p[0] * right[1] + p[1] * up[1]),
            forward[2] + half * (p[0] * right[2] + p[1] * up[2]),
        ]);
        let inv = [1.0 / rd[0], 1.0 / rd[1], 1.0 / rd[2]];
        let t0 = [
            (min_x - eye[0]) * inv[0],
            (min_y - eye[1]) * inv[1],
            (min_z - eye[2]) * inv[2],
        ];
        let t1 = [
            (max_x - eye[0]) * inv[0],
            (max_y - eye[1]) * inv[1],
            (max_z - eye[2]) * inv[2],
        ];
        let t_near = t0[0].min(t1[0]).max(t0[1].min(t1[1])).max(t0[2].min(t1[2]));
        let t_far = t0[0].max(t1[0]).min(t0[1].max(t1[1])).min(t0[2].max(t1[2]));
        let start = t_near.max(0.0);
        let background = mix3([0.005, 0.008, 0.02], [0.02, 0.015, 0.05], at[1]);
        if t_far <= start {
            return Ok([background[0], background[1], background[2], 1.0]);
        }
        let dt = (t_far - start) / self.steps as f32;
        let mut t = start + 0.5 * dt;
        let mut acc = [0.0f32; 3];
        let mut trans = 1.0f32;
        for _ in 0..self.steps {
            let sample = [eye[0] + rd[0] * t, eye[1] + rd[1] * t, eye[2] + rd[2] * t];
            let v = (field.at)(&sample)[0];
            let raw = ((v - low) / span).clamp(0.0, 1.0);
            let q = smoothstep(0.35, 0.85, raw);
            let density = q * q * self.density * dt;
            let alpha = 1.0 - (-density).exp();
            let azimuth = sample[2].atan2(sample[0]) / core::f32::consts::TAU + 0.5;
            let hue = (azimuth + self.palette.turn + self.palette.rings * q + 0.02 * time).fract();
            let rgb = crate::gl::zeta::hsv(hue, self.palette.saturation, 0.35 + 0.65 * q);
            acc[0] += trans * alpha * rgb.x;
            acc[1] += trans * alpha * rgb.y;
            acc[2] += trans * alpha * rgb.z;
            trans *= 1.0 - alpha;
            t += dt;
            if trans < 0.01 {
                break;
            }
        }
        Ok([
            acc[0] + trans * background[0],
            acc[1] + trans * background[1],
            acc[2] + trans * background[2],
            1.0,
        ])
    }

    /// The root, after checking that it is a `V3 -> f32` field and every literal is writable.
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
        if signature.output != "f32" {
            return Err(format!(
                "`{}` returns `{}`, not a real value",
                self.field, signature.output
            ));
        }
        let Bounds { min, max } = self.bounds;
        for axis in 0..3 {
            if !(min[axis] < max[axis]) {
                return Err("the volume bounds are empty".to_string());
            }
            literal(min[axis])?;
            literal(max[axis])?;
        }
        let [low, high] = self.range;
        if !(low < high) {
            return Err(format!("`{}` has an empty scalar range", self.field));
        }
        literal(low)?;
        literal(high - low)?;
        if self.steps == 0 || self.steps > 512 {
            return Err("the step count is outside 1..=512".to_string());
        }
        if !(self.density > 0.0) {
            return Err("the density is not positive".to_string());
        }
        literal(self.density)?;
        if !(0.0..=1.0).contains(&self.palette.saturation) {
            return Err("saturation is outside [0, 1]".to_string());
        }
        if !(self.palette.rings > 0.0) {
            return Err("the ring count is not positive".to_string());
        }
        let Camera {
            yaw,
            pitch,
            distance,
            fov,
            spin,
        } = self.camera;
        for value in [yaw, pitch, distance, fov, spin] {
            literal(value)?;
        }
        if !(distance > 0.0) {
            return Err("the camera distance is not positive".to_string());
        }
        if !(0.0 < fov && fov < core::f32::consts::PI) {
            return Err("the field of view is outside (0, pi)".to_string());
        }
        for value in [
            self.palette.turn,
            self.palette.saturation,
            self.palette.rings,
        ] {
            literal(value)?;
        }
        Ok(node)
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / length, v[1] / length, v[2] / length]
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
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

    #[test]
    fn a_volume_emits_a_raymarch() {
        let text = Volume::of("gyroid")
            .fragment()
            .expect("gyroid is a volume field");
        for required in [
            "fn march(uv: vec2<f32>, time: f32, yaw_offset: f32, pitch_offset: f32, zoom: f32) -> vec4<f32>",
            "for (var i: i32 = 0; i < 160; i = i + 1)",
            "gyroid(point)",
            "hsv(hue, 0.85, 0.35 + 0.65 * q)",
            "uniforms.resolution",
            "uniforms.time",
        ] {
            assert!(text.contains(required), "missing `{required}`:\n{text}");
        }
    }

    #[test]
    fn a_volume_cpu_is_the_same_camera_and_transfer() {
        let volume = Volume::of("gyroid");
        let pixel = volume.cpu([0.5, 0.5], 0.0).expect("gyroid is a field");
        assert!(pixel.iter().all(|value| value.is_finite()), "{pixel:?}");
        assert_eq!(pixel[3], 1.0);
        assert!(pixel[..3].iter().all(|value| (0.0..=1.0).contains(value)));
    }

    #[test]
    fn a_volume_refuses_a_plane_field() {
        assert!(Volume::of("zeta").fragment().is_err());
        assert!(Volume::of("zeta").cpu([0.5, 0.5], 0.0).is_err());
    }

    #[test]
    fn a_volume_refuses_an_empty_box() {
        let mut volume = Volume::of("gyroid");
        volume.bounds.max[0] = volume.bounds.min[0];
        assert!(volume.fragment().is_err());
        assert!(volume.cpu([0.5, 0.5], 0.0).is_err());
    }

    #[test]
    fn a_bevy_volume_marches_with_params_time() {
        let text = Volume::of("gyroid")
            .bevy_fragment()
            .expect("gyroid has a Bevy volume module");
        for required in [
            "import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;",
            "@group(constants::MATERIAL_BIND_GROUP) @binding(0)",
            "fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32>",
            "march(mesh.uv, params.x, params.y, params.z, params.w)",
            "gyroid(point)",
        ] {
            assert!(text.contains(required), "missing `{required}`:\n{text}");
        }
    }
}
