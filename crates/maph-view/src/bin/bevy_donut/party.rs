//! the party switch: the synthwave chrome. Key T flips it. Party is the
//! obnoxiously 80's look — neon wireframe, purple fog, hot bloom, the
//! horizon grid — lab is the same geometry with the pretty stuff off:
//! flat colors, no glow furniture, just the data. One switch, every
//! painter reads it, nothing else.

use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

use super::Orbit;

/// The toggle itself: true = synthwave, false = lab bench.
#[derive(Resource, Reflect)]
#[reflect(Resource)]
pub struct Party(pub bool);

/// The live theme: every tunable value the party paints with. This is a
/// reflect resource on purpose — the bevy-mcp bridge (BRP) can read and
/// rewrite it in the RUNNING app, so the look can be dialed live and the
/// numbers committed to disk afterwards.
#[derive(Resource, Reflect, Clone, Debug)]
#[reflect(Resource)]
pub struct Theme {
    pub void: Color,
    pub wire: Color,
    pub tape: Color,
    pub grid: Color,
    pub sun: Color,
    pub fog: Color,
    pub bloom: f32,
    pub fog_density: f32,
}

impl Theme {
    /// The party palette: CMYK roles (magenta grid/wire, cyan coil,
    /// yellow sun), deep indigo void, haze brighter than the void.
    pub fn party() -> Self {
        Theme {
            void: Color::srgb(0.020, 0.008, 0.048),
            wire: Color::linear_rgb(0.10, 0.55, 1.60), // electric blue: the axis + scaffold
            tape: Color::linear_rgb(1.60, 1.00, 0.12), // gold: the coil, the focal warmth
            grid: Color::linear_rgb(1.05, 0.12, 0.95), // magenta: the floor
            sun: Color::linear_rgb(1.00, 0.45, 0.10),  // orange sun, separate from the gold
            fog: Color::srgb(0.10, 0.045, 0.20),
            bloom: 0.6,
            fog_density: 0.10,
        }
    }

    /// The lab bench: the same geometry with the pretty stuff off.
    pub fn lab() -> Self {
        Theme {
            void: Color::srgb(0.018, 0.020, 0.026),
            wire: Color::linear_rgb(0.30, 0.42, 0.62),
            tape: Color::linear_rgb(0.55, 0.45, 0.20),
            grid: Color::linear_rgb(0.0, 0.0, 0.0),
            sun: Color::linear_rgb(0.0, 0.0, 0.0),
            fog: Color::srgb(0.0, 0.0, 0.0),
            bloom: 0.3,
            fog_density: 0.0,
        }
    }
}

/// Marks the furniture that only exists for the party (the horizon grid).
#[derive(Component)]
pub struct PartyOnly;

/// The materials the theme recolors; built once in setup.
#[derive(Resource, Clone)]
pub struct ThemeMaterials {
    pub wire: Handle<StandardMaterial>,
    pub tape: Handle<StandardMaterial>,
    pub grid_mat: Handle<StandardMaterial>,
    pub grid_mesh: Handle<Mesh>,
    pub sun_mat: Handle<StandardMaterial>,
}

/// The horizon grid: a flat line lattice far below the stage, the one
/// purely decorative object in the scene. Lab mode hides it.
pub fn grid_mesh() -> Mesh {
    const N: usize = 24; // divisions per side
    const HALF: f32 = 12.0; // half-extent
    const Y: f32 = -1.6; // the floor's height
    let mut pos: Vec<[f32; 3]> = Vec::new();
    for i in 0..=N {
        let t = -HALF + (2.0 * HALF) * i as f32 / N as f32;
        pos.push([-HALF, Y, t]);
        pos.push([HALF, Y, t]);
        pos.push([t, Y, -HALF]);
        pos.push([t, Y, HALF]);
    }
    let mut mesh = Mesh::new(
        bevy::render::mesh::PrimitiveTopology::LineList,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    let count = pos.len() as u32;
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    let idx: Vec<u32> = (0..count / 2).flat_map(|l| [2 * l, 2 * l + 1]).collect();
    mesh.insert_indices(bevy::render::mesh::Indices::U32(idx));
    mesh
}

/// Applies the live theme whenever the party switch OR the theme
/// numbers move: clear color, the four emissives, the camera's bloom
/// and fog, the furniture's visibility. BRP editing `Theme` in the
/// running app lands here on the next frame.
pub fn apply(
    party: Res<Party>,
    mut theme_res: ResMut<Theme>,
    mut clear: ResMut<ClearColor>,
    theme: Res<ThemeMaterials>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut cams: Query<(Entity, &mut Bloom), With<Orbit>>,
    mut vis: Query<&mut Visibility, With<PartyOnly>>,
    mut commands: Commands,
) {
    if party.is_changed() {
        // flipping the switch loads that side's palette into the live theme
        *theme_res = if party.0 { Theme::party() } else { Theme::lab() };
    } else if !theme_res.is_changed() {
        return;
    }
    let t = (*theme_res).clone();
    **clear = t.void;
    for (m, color) in [
        (&theme.wire, t.wire),
        (&theme.tape, t.tape),
        (&theme.grid_mat, t.grid),
        (&theme.sun_mat, t.sun),
    ] {
        if let Some(mut mat) = mats.get_mut(m) {
            mat.base_color = color;
            mat.emissive = color.to_linear();
            mat.unlit = true;
        }
    }
    for (cam, mut bloom) in cams.iter_mut() {
        bloom.intensity = t.bloom;
        if t.fog_density > 0.0 {
            commands.entity(cam).insert(DistanceFog {
                color: t.fog,
                directional_light_color: Color::NONE,
                directional_light_exponent: 8.0,
                falloff: FogFalloff::Exponential {
                    density: t.fog_density,
                },
            });
        } else {
            commands.entity(cam).remove::<DistanceFog>();
        }
    }
    for mut v in vis.iter_mut() {
        *v = if party.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

/// The setup hook: build the theme materials and spawn the party
/// furniture — the horizon grid and the striped synthwave sun. Called
/// from setup() so the commands land in one flush (a separate Startup
/// system would run before this system's insert becomes visible).
pub fn spawn_grid(commands: &mut Commands, meshes: &mut Assets<Mesh>, theme: &ThemeMaterials) {
    commands.insert_resource(theme.clone());
    commands.spawn((
        Mesh3d(theme.grid_mesh.clone()),
        MeshMaterial3d(theme.grid_mat.clone()),
        PartyOnly,
        Visibility::Inherited,
    ));
    // the sun: a glowing sphere far behind the stage, half-drowned in
    // the indigo haze — the one piece of iconography the party owns
    commands.spawn((
        Mesh3d(meshes.add(meshes_primitive_sun())),
        MeshMaterial3d(theme.sun_mat.clone()),
        Transform::from_xyz(0.0, 0.9, -15.0).with_scale(Vec3::splat(2.2)),
        PartyOnly,
        Visibility::Inherited,
    ));
}

fn meshes_primitive_sun() -> Mesh {
    Sphere { radius: 1.0 }.mesh().build()
}
pub fn make_theme(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    wire: Handle<StandardMaterial>,
    tape: Handle<StandardMaterial>,
) -> ThemeMaterials {
    let grid_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.01, 0.09),
        emissive: LinearRgba::rgb(1.4, 0.18, 1.1),
        unlit: true,
        ..default()
    });
    let grid_mesh = meshes.add(grid_mesh());
    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.75, 0.10),
        emissive: LinearRgba::rgb(1.0, 0.85, 0.12),
        unlit: true,
        ..default()
    });
    ThemeMaterials {
        wire,
        tape,
        grid_mat,
        grid_mesh,
        sun_mat,
    }
}
