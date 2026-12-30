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
    /// HDR gain on the sun: it sits behind the range, so distance fog
    /// eats most of its light — the gain restores it through the haze.
    pub sun_gain: f32,
    /// The HUD roles: card background, card edge (also the divider rule),
    /// body ink, muted ink (footers), and the title ink.
    pub ui_card: Color,
    pub ui_edge: Color,
    pub ui_ink: Color,
    pub ui_muted: Color,
    pub ui_title: Color,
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
            bloom: 0.25,
            fog_density: 0.045,
            sun_gain: 6.0,
            ui_card: Color::srgba(0.050, 0.024, 0.095, 0.86),
            ui_edge: Color::srgba(0.62, 0.22, 0.86, 0.55),
            ui_ink: Color::srgb(0.88, 0.90, 0.98),
            ui_muted: Color::srgb(0.55, 0.56, 0.78),
            ui_title: Color::srgb(1.00, 0.55, 0.95),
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
            sun_gain: 1.0,
            ui_card: Color::srgba(0.032, 0.038, 0.048, 0.88),
            ui_edge: Color::srgba(0.36, 0.42, 0.50, 0.70),
            ui_ink: Color::srgb(0.86, 0.89, 0.91),
            ui_muted: Color::srgb(0.55, 0.60, 0.64),
            ui_title: Color::srgb(0.68, 0.86, 0.95),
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
    pub stripe_mat: Handle<StandardMaterial>,
}

/// The terrain grid: a line lattice over the valley — the flat stage
/// plate at the origin, then craggy mountains, with a flat swath carved
/// by the camera's frustum. The mesh carries the full lattice topology;
/// `terrain_update` rewrites the heights each time the camera moves.
pub const TERRAIN_HALF: f32 = 45.0; // half-extent of the lattice
pub const TERRAIN_Y: f32 = -1.6; // the flat plate's height
/// The range's rim: the lattice is cut here (outer vertices collapse onto
/// the nearest kept one) — the grid ends at the mountains.
pub const TERRAIN_RIM: f32 = 33.0;
const TERRAIN_STEP: f32 = 1.0; // line and sample spacing

pub fn terrain_grid_mesh() -> (Vec<[f32; 3]>, Mesh) {
    let n = (2.0 * TERRAIN_HALF / TERRAIN_STEP) as usize + 1; // 91 lines
    let mut pos: Vec<[f32; 3]> = Vec::with_capacity(2 * n * n);
    // A LineList pairs CONSECUTIVE vertices into segments, so each line
    // must own a contiguous run of vertices with its own (j, j+1) index
    // pairs — interleaving the two directions and indexing 0,1,2,3…
    // connects (s,t) to (t,s): a field of diagonals across the lattice.
    let mut idx: Vec<u32> = Vec::with_capacity(2 * n * (n - 1) * 2);
    for i in 0..n {
        let t = -TERRAIN_HALF + i as f32 * TERRAIN_STEP;
        let base = pos.len() as u32;
        for j in 0..n {
            let s = -TERRAIN_HALF + j as f32 * TERRAIN_STEP;
            pos.push([s, TERRAIN_Y, t]); // line along x at z = t
        }
        for j in 0..n - 1 {
            idx.push(base + j as u32);
            idx.push(base + j as u32 + 1);
        }
    }
    for i in 0..n {
        let t = -TERRAIN_HALF + i as f32 * TERRAIN_STEP;
        let base = pos.len() as u32;
        for j in 0..n {
            let s = -TERRAIN_HALF + j as f32 * TERRAIN_STEP;
            pos.push([t, TERRAIN_Y, s]); // line along z at x = t
        }
        for j in 0..n - 1 {
            idx.push(base + j as u32);
            idx.push(base + j as u32 + 1);
        }
    }
    // MAIN_WORLD | RENDER_WORLD: the heights are rewritten on the CPU
    // whenever the camera moves (RENDER_WORLD alone forbids that).
    let mut mesh = Mesh::new(
        bevy::render::mesh::PrimitiveTopology::LineList,
        bevy::asset::RenderAssetUsages::all(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos.clone());
    // the height tint rides per-vertex COLOR (white = pass-through);
    // terrain_update rewrites it from the theme's grid/wire colors
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_COLOR,
        vec![[1.0f32, 1.0, 1.0, 1.0]; pos.len()],
    );
    mesh.insert_indices(bevy::render::mesh::Indices::U32(idx));
    (pos, mesh)
}

fn hash2(xi: i32, zi: i32) -> f32 {
    let mut h = (xi as u32)
        .wrapping_mul(0x8da6b343)
        .wrapping_add((zi as u32).wrapping_mul(0xd8163841));
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1e995);
    h ^= h >> 15;
    (h & 0x00ff_ffff) as f32 / 0x00ff_ffff as f32
}

fn vnoise(x: f32, z: f32) -> f32 {
    let (x0, z0) = (x.floor(), z.floor());
    let (fx, fz) = (x - x0, z - z0);
    let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let (xi, zi) = (x0 as i32, z0 as i32);
    let a = hash2(xi, zi);
    let b = hash2(xi + 1, zi);
    let c = hash2(xi, zi + 1);
    let d = hash2(xi + 1, zi + 1);
    let top = a + (b - a) * sx;
    let bot = c + (d - c) * sx;
    top + (bot - top) * sz
}

/// Ridged fbm: spiky crags rather than rolling hills.
pub fn terrain_height(x: f32, z: f32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 1.0f32;
    let mut freq = 0.11f32;
    let mut norm = 0.0f32;
    for oct in 0..4 {
        let n = vnoise(x * freq + 17.3 * oct as f32, z * freq - 9.1 * oct as f32);
        let ridge = 1.0 - (2.0 * n - 1.0).abs();
        sum += ridge * amp;
        norm += amp;
        amp *= 0.5;
        freq *= 2.07;
    }
    sum / norm
}

fn sstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much to flatten a point: 1 = flat (the stage plate, the near
/// radius, the camera's forward swath), 0 = full crags.
pub fn flat_mask(x: f32, z: f32, cam: Vec3, fwd: Vec3) -> f32 {
    let r_stage = (x * x + z * z).sqrt();
    let plate = 1.0 - sstep(10.0, 16.0, r_stage); // the stage arena stays flat
    let dx = x - cam.x;
    let dz = z - cam.z;
    let dist = (dx * dx + dz * dz).sqrt();
    let near = 1.0 - sstep(4.0, 10.0, dist); // flat around the eye
    let dot = if dist > 1e-3 {
        (dx * fwd.x + dz * fwd.z) / (dist * (fwd.x * fwd.x + fwd.z * fwd.z).sqrt().max(1e-3))
    } else {
        1.0
    };
    // The swath is the frustum itself: a narrow cone INSIDE the half-FOV
    // (so the frame's edges show crags, not flat) that ends at a reach
    // ahead of the eye — past it the range rises into the background.
    let reach = 1.0 - sstep(13.0, 21.0, dist);
    let swath = sstep(0.913, 0.964, dot) * reach; // 24° → 15.5° half-angle
    plate.max(near).max(swath)
}

/// Rewrite the valley's heights from the camera's pose: called whenever
/// the camera moves; a still camera costs nothing. Also bakes the height
/// tint (grid color in the flat, wire color on the peaks) into the
/// mesh's per-vertex colors, so a theme change recolors too.
pub fn terrain_update(
    cams: Query<&Transform, With<Camera3d>>,
    theme_res: Res<Theme>,
    terrain: Res<TerrainGrid>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<(Vec3, Vec3, [f32; 3], [f32; 3])>>,
) {
    let Ok(cam) = cams.single() else {
        return;
    };
    let pos = cam.translation;
    let fwd = cam.rotation * Vec3::NEG_Z;
    let g = theme_res.grid.to_linear();
    let w = theme_res.wire.to_linear();
    let grid_c = [g.red, g.green, g.blue];
    let wire_c = [w.red, w.green, w.blue];
    if let Some((lp, lf, lc0, lc1)) = *last {
        if lp.distance_squared(pos) < 1e-4
            && lf.dot(fwd) > 0.99995
            && lf.distance_squared(fwd) < 1e-4
            && lc0 == grid_c
            && lc1 == wire_c
        {
            return;
        }
    }
    *last = Some((pos, fwd, grid_c, wire_c));
    let Some(mut mesh) = meshes.get_mut(&terrain.handle) else {
        return;
    };
    let mut out = Vec::with_capacity(terrain.base.len());
    let mut cols = Vec::with_capacity(terrain.base.len());
    for (k, &[x, y, z]) in terrain.base.iter().enumerate() {
        let flat = flat_mask(x, z, pos, fwd);
        // no taper: the range stays tall to the rim, where the lattice
        // is CUT — nothing of the grid is drawn past the mountains.
        // base_h is the fbm computed once at setup (x*6): it never moves.
        let h = terrain.base_h[k] * (1.0 - flat);
        out.push([x, y + h, z]);
        // the tint: valley = the grid's magenta, peaks = the wire's blue,
        // rising on an s-curve; the tips burn hotter for the bloom
        let u = (h / 4.5).clamp(0.0, 1.0);
        let k = u * u * (3.0 - 2.0 * u);
        let burn = 1.0 + 1.3 * u * u;
        cols.push([
            (grid_c[0] + (wire_c[0] - grid_c[0]) * k) * burn,
            (grid_c[1] + (wire_c[1] - grid_c[1]) * k) * burn,
            (grid_c[2] + (wire_c[2] - grid_c[2]) * k) * burn,
            1.0,
        ]);
    }
    // The rim cut: each polyline (a run of n consecutive vertices) keeps
    // only the vertices inside TERRAIN_RIM; beyond it every vertex
    // collapses onto its line's nearest kept vertex, so the outer
    // segments degenerate to points — the grid ENDS at the range instead
    // of returning to flatness at the horizon.
    let rim2 = TERRAIN_RIM * TERRAIN_RIM;
    let n = (2.0 * TERRAIN_HALF / TERRAIN_STEP) as usize + 1;
    let inside = |p: &[f32; 3]| p[0] * p[0] + p[2] * p[2] <= rim2;
    for run in out.chunks_mut(n) {
        match run.iter().position(inside) {
            Some(k0) => {
                let anchor = run[k0];
                for p in &mut run[..k0] {
                    *p = anchor;
                }
                let mut cur = anchor;
                for p in &mut run[k0..] {
                    if inside(p) {
                        cur = *p;
                    } else {
                        *p = cur;
                    }
                }
            }
            None => {
                let anchor = run[0];
                for p in run.iter_mut() {
                    *p = anchor;
                }
            }
        }
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, out);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
}

/// The terrain's lattice: the handle, the base positions, and the fbm
/// heights (x6.0) computed once — the camera move only re-applies the
/// flatten mask and the rim cut, never the noise.
#[derive(Resource)]
pub struct TerrainGrid {
    pub handle: Handle<Mesh>,
    pub base: Vec<[f32; 3]>,
    pub base_h: Vec<f32>,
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
        *theme_res = if party.0 {
            Theme::party()
        } else {
            Theme::lab()
        };
    } else if !theme_res.is_changed() {
        return;
    }
    let t = (*theme_res).clone();
    **clear = t.void;
    // the terrain carries its own height tint in per-vertex colors (baked
    // by terrain_update from grid→wire), so its material stays a white
    // unlit carrier: the vertex color IS the pixel
    if let Some(mut mat) = mats.get_mut(&theme.grid_mat) {
        mat.base_color = Color::WHITE;
        mat.emissive = LinearRgba::BLACK;
        mat.unlit = true;
    }
    for (m, color) in [
        (&theme.wire, t.wire),
        (&theme.tape, t.tape),
        (&theme.stripe_mat, t.void), // the sun's slits read as holes to the sky
    ] {
        if let Some(mut mat) = mats.get_mut(m) {
            mat.base_color = color;
            mat.emissive = color.to_linear();
            mat.unlit = true;
        }
    }
    // the sun sits behind the range and the fog eats most of it: its
    // material is HDR (colour × sun_gain) so it still burns through
    if let Some(mut mat) = mats.get_mut(&theme.sun_mat) {
        let s = t.sun.to_linear();
        let k = t.sun_gain;
        let c = Color::linear_rgb(s.red * k, s.green * k, s.blue * k);
        mat.base_color = c;
        mat.emissive = LinearRgba::rgb(s.red * k, s.green * k, s.blue * k);
        mat.unlit = true;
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
    // the sun: a glowing sphere BEYOND the range — past the rim cut, so
    // the depth buffer puts every mountain line in front of it and the
    // sun reads behind the ridges, half-sunk at the horizon. The gain in
    // Theme::sun_gain restores it through the fog. The stripes are flat
    // bars just in front of the face: slit the lower half like the
    // poster sun, thinner slits toward the equator.
    let sun_center = Vec3::new(0.0, 2.5, -40.0);
    let r = 5.0;
    commands.spawn((
        Mesh3d(meshes.add(meshes_primitive_sun())),
        MeshMaterial3d(theme.sun_mat.clone()),
        Transform::from_xyz(sun_center.x, sun_center.y, sun_center.z).with_scale(Vec3::splat(r)),
        PartyOnly,
        Visibility::Inherited,
    ));
    for i in 0..6 {
        let dy = -0.30 - 0.72 * i as f32; // walking down the face
        let h = 0.12 + 0.09 * i as f32; // slits thicken toward the rim
        let reach = (r * r - (dy.abs() + h * 0.5).powi(2)).max(0.0).sqrt();
        if reach < 0.4 {
            continue;
        }
        let width = 2.0 * reach + 0.30;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(width, h, 0.10))),
            MeshMaterial3d(theme.stripe_mat.clone()),
            Transform::from_xyz(sun_center.x, sun_center.y + dy, sun_center.z + r + 0.40),
            PartyOnly,
            Visibility::Inherited,
        ));
    }
}

fn meshes_primitive_sun() -> Mesh {
    Sphere { radius: 1.0 }.mesh().build()
}
pub fn make_theme(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    wire: Handle<StandardMaterial>,
    tape: Handle<StandardMaterial>,
) -> (ThemeMaterials, TerrainGrid) {
    // the terrain's material: a white unlit carrier — terrain_update bakes
    // the height tint into the mesh's vertex colors
    let grid_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::BLACK,
        unlit: true,
        ..default()
    });
    let (base, lattice) = terrain_grid_mesh();
    let grid_mesh = meshes.add(lattice);
    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.75, 0.10),
        emissive: LinearRgba::rgb(1.0, 0.85, 0.12),
        unlit: true,
        ..default()
    });
    // the sun's slit bars: void-colored (the sky showing through)
    let stripe_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.008, 0.048),
        unlit: true,
        ..default()
    });
    let terrain = TerrainGrid {
        handle: grid_mesh.clone(),
        base_h: base
            .iter()
            .map(|p| terrain_height(p[0], p[2]) * 6.0)
            .collect(),
        base,
    };
    (
        ThemeMaterials {
            wire,
            tape,
            grid_mat,
            grid_mesh,
            sun_mat,
            stripe_mat,
        },
        terrain,
    )
}
