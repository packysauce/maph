//! The SDF skin material: a `UiMaterial` that paints one shape from the
//! distance atlas (`sdf.rs`) as a fill, a rim and a halo, with the rim lit
//! by a running wave and the whole node heating up on hover and press.
//!
//! The SVG sheet is the only geometry anywhere here — the material never
//! sees a raster of the shape, just a signed distance per texel, and turns
//! that into pixels at the display's own rate (`fwidth` in `skin.wgsl`).

use bevy::asset::Asset;
use bevy::color::LinearRgba;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::ui::Pressed;
use bevy::ui_render::prelude::{MaterialNode, UiMaterial};

/// The material's fragment shader (in `assets/`).
pub const SHADER: &str = "skin/skin.wgsl";

/// The uniform block, in atlas texels for everything geometric.
#[derive(Clone, Copy, Debug, ShaderType)]
pub struct SkinParams {
    /// Atlas UV rect of the shape's cell: `(u0, v0, u1, v1)`.
    pub rect: Vec4,
    /// Fill colour (linear RGBA; alpha is the fill's opacity).
    pub fill: Vec4,
    /// Rim colour.
    pub rim: Vec4,
    /// Halo colour (alpha is its peak opacity).
    pub glow: Vec4,
    /// Geometry: `x` rim width, `y` rim inset, `z` glow radius, `w` spread
    /// (the distance clamp, which must match `sdf::SPREAD`).
    pub shape: Vec4,
    /// Live state: `x` heat (0 resting, 1 hover, >1 pressed), `y` seconds.
    pub state: Vec4,
}

impl SkinParams {
    fn col(c: LinearRgba) -> Vec4 {
        Vec4::new(c.red, c.green, c.blue, c.alpha)
    }
}

/// One shape from the sheet, painted on a `Node`.
#[derive(AsBindGroup, Asset, TypePath, Clone, Debug)]
pub struct SkinMaterial {
    #[uniform(0)]
    pub params: SkinParams,
    #[texture(1)]
    #[sampler(2)]
    pub atlas: Handle<Image>,
}

impl UiMaterial for SkinMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// Marks a `Node` to be painted as the named shape from the skin sheet.
///
/// The node's own layout (size, position, children) is untouched: the
/// material draws inside the layout rect, so a card can hold text and a
/// button can hold its label exactly as a `BackgroundColor` node would.
/// `Hovered` (picking) and `Pressed` (`bevy_ui_widgets`' button state)
/// drive the heat.
#[derive(Component, Clone, Debug)]
#[require(Node, Hovered, Pickable)]
pub struct SkinNode {
    /// The `id` of the shape's path in `assets/skin/shell.svg`.
    pub shape: &'static str,
    pub fill: LinearRgba,
    pub rim: LinearRgba,
    pub glow: LinearRgba,
    pub rim_width: f32,
    pub rim_inset: f32,
    pub glow_radius: f32,
}

impl SkinNode {
    /// The default classic-Mac skin of the named shape: a paper-grey face,
    /// a one-ink rim and a lavender halo on hover.
    pub fn new(shape: &'static str) -> Self {
        Self {
            shape,
            fill: Color::srgb(0.867, 0.867, 0.867).to_linear(),
            rim: Color::srgb(0.102, 0.102, 0.102).to_linear(),
            glow: Color::srgb(0.8, 0.8, 1.0).to_linear() * 0.35,
            rim_width: 1.4,
            rim_inset: 1.0,
            glow_radius: 1.2,
        }
    }

    pub fn fill(mut self, color: Color) -> Self {
        self.fill = color.to_linear();
        self
    }

    pub fn rim(mut self, color: Color) -> Self {
        self.rim = color.to_linear();
        self
    }

    /// The halo colour; `radius` is in atlas texels (about 1/14 of the
    /// shape's long side per texel — 4.5 reaches most of the 10-texel margin).
    pub fn glow(mut self, color: Color, radius: f32) -> Self {
        self.glow = color.to_linear();
        self.glow_radius = radius;
        self
    }

    pub fn rim_width(mut self, width: f32) -> Self {
        self.rim_width = width;
        self
    }

    pub fn rim_inset(mut self, inset: f32) -> Self {
        self.rim_inset = inset;
        self
    }

    /// The material uniform for this node, filled in against an atlas rect.
    pub fn material(&self, rect: [f32; 4], atlas: Handle<Image>, spread: f32) -> SkinMaterial {
        SkinMaterial {
            params: SkinParams {
                rect: Vec4::from_array(rect),
                fill: SkinParams::col(self.fill),
                rim: SkinParams::col(self.rim),
                glow: SkinParams::col(self.glow),
                shape: Vec4::new(self.rim_width, self.rim_inset, self.glow_radius, spread),
                state: Vec4::ZERO,
            },
            atlas,
        }
    }
}

/// Heat targets: hovering glows, pressing glows harder.
fn heat_target(hovered: &Hovered, pressed: bool) -> f32 {
    if pressed {
        1.7
    } else if hovered.get() {
        1.0
    } else {
        0.0
    }
}

/// Advance every skin node's heat toward its interaction state and hand the
/// shader the clock for the rim wave. Writes each material every frame — the
/// wave needs the clock — for the handful of nodes a scene skins.
pub fn animate(
    time: Res<Time>,
    mut materials: ResMut<Assets<SkinMaterial>>,
    nodes: Query<(&Hovered, Has<Pressed>, &MaterialNode<SkinMaterial>)>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    for (hovered, pressed, material) in &nodes {
        let Some(mut entry) = materials.get_mut(&material.0) else {
            continue;
        };
        let target = heat_target(hovered, pressed);
        let heat = entry.params.state.x;
        let blend = 1.0 - (-dt * 9.0).exp();
        let next = heat + (target - heat) * blend;
        entry.params.state.x = if (target - next).abs() < 0.002 {
            target
        } else {
            next
        };
        entry.params.state.y = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Hovering drives the uniform the shader reads: `state.x` ramps to 1
    /// under `Hovered(true)` and falls back to 0 once it clears, and the
    /// clock reaches `state.y` either way.
    #[test]
    fn hover_heats_the_material() {
        let mut app = App::new();
        app.add_plugins(bevy::asset::AssetPlugin::default())
            .init_asset::<SkinMaterial>()
            .insert_resource(Time::<()>::default())
            .add_systems(Update, animate);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<SkinMaterial>>()
            .add(SkinMaterial {
                params: SkinParams {
                    rect: Vec4::ZERO,
                    fill: Vec4::ZERO,
                    rim: Vec4::ZERO,
                    glow: Vec4::ZERO,
                    shape: Vec4::ZERO,
                    state: Vec4::ZERO,
                },
                atlas: Handle::default(),
            });
        let entity = app
            .world_mut()
            .spawn((Hovered(true), MaterialNode(handle.clone())))
            .id();

        for _ in 0..20 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(16));
            app.update();
        }
        let state = app
            .world()
            .resource::<Assets<SkinMaterial>>()
            .get(&handle)
            .unwrap()
            .params
            .state;
        assert!(state.x > 0.9 && state.x <= 1.0, "hover heat {}", state.x);
        assert!(state.y > 0.0, "clock {}", state.y);

        // Un-hover: the heat falls back to 0.
        app.world_mut().entity_mut(entity).insert(Hovered(false));
        for _ in 0..60 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(16));
            app.update();
        }
        let state = app
            .world()
            .resource::<Assets<SkinMaterial>>()
            .get(&handle)
            .unwrap()
            .params
            .state;
        assert!(state.x < 0.05, "cooled heat {}", state.x);
    }
}
