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
#[derive(Resource)]
pub struct Party(pub bool);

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

fn palette(party: bool) -> Palette {
    if party {
        Palette {
            clear: Color::srgb(0.012, 0.004, 0.030),
            wire: LinearRgba::rgb(1.8, 0.30, 1.6), // neon magenta
            tape: LinearRgba::rgb(0.25, 1.6, 1.8), // hot cyan
            grid: LinearRgba::rgb(1.4, 0.18, 1.1),
            bloom: 1.2,
            fog: true,
        }
    } else {
        Palette {
            clear: Color::srgb(0.018, 0.020, 0.026),
            wire: LinearRgba::rgb(0.30, 0.42, 0.62),
            tape: LinearRgba::rgb(0.55, 0.45, 0.20),
            grid: LinearRgba::rgb(0.0, 0.0, 0.0),
            bloom: 0.3,
            fog: false,
        }
    }
}

struct Palette {
    clear: Color,
    wire: LinearRgba,
    tape: LinearRgba,
    grid: LinearRgba,
    bloom: f32,
    fog: bool,
}

/// Applies the palette whenever the switch moves: clear color, the three
/// emissives, the camera's bloom and fog, the grid's visibility.
pub fn apply(
    party: Res<Party>,
    mut clear: ResMut<ClearColor>,
    theme: Res<ThemeMaterials>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut cams: Query<(Entity, &mut Bloom), With<Orbit>>,
    mut vis: Query<&mut Visibility, With<PartyOnly>>,
    mut commands: Commands,
) {
    if !party.is_changed() {
        return;
    }
    let p = palette(party.0);
    **clear = p.clear;
    for (m, color) in [
        (&theme.wire, p.wire),
        (&theme.tape, p.tape),
        (&theme.grid_mat, p.grid),
    ] {
        if let Some(mut mat) = mats.get_mut(m) {
            mat.base_color = color.into();
            mat.emissive = color;
            mat.unlit = true;
        }
    }
    for (cam, mut bloom) in cams.iter_mut() {
        bloom.intensity = p.bloom;
        if p.fog {
            commands.entity(cam).insert(DistanceFog {
                color: Color::srgb(0.060, 0.010, 0.100),
                directional_light_color: Color::NONE,
                directional_light_exponent: 8.0,
                falloff: FogFalloff::Exponential { density: 0.30 },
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

/// The setup hook: build the theme materials and spawn the grid. Called
/// from setup() so the commands land in one flush (a separate Startup
/// system would run before this system's insert becomes visible).
pub fn spawn_grid(commands: &mut Commands, theme: &ThemeMaterials) {
    commands.insert_resource(theme.clone());
    commands.spawn((
        Mesh3d(theme.grid_mesh.clone()),
        MeshMaterial3d(theme.grid_mat.clone()),
        PartyOnly,
        Visibility::Inherited,
    ));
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
    ThemeMaterials {
        wire,
        tape,
        grid_mat,
        grid_mesh,
    }
}
