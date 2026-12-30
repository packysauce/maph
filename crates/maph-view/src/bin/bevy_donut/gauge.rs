//! The U(1) gauge family: field, ladder, shaders, materials, register.
//!
//! Everything the gauge views (surface, slice) draw lives here: the
//! exact field computation (blanket charges -> solve_gauss in a definite
//! gauge -> four matter sweeps), the six-level altitude ladder, the two
//! WGSL shaders sharing one prelude region, the materials reading one
//! uploaded-once field RAM, the control register (hue drift + camera),
//! and the CSG march whose wedge walls shade the emergent cut faces.
//! The register discipline is the FPGA one: data registers hold state
//! (uploaded once at setup), controls ride in their own register.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::OnceLock;

use bevy::asset::Asset;
use bevy::prelude::*;
use bevy::render::mesh::MeshVertexBufferLayoutRef;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;

use maph::pipeline::link::{
    Links, Matter, SIDE as GAUGE_SIDE, action, blanket_charges, flux_distance, matter_from_blanket,
    matter_sweep, plaquette, relax_sweep, solve_gauss,
};

use crate::DonutName;
use crate::machine::{HostResource, Mode};

/// The wedge's opening: toroidal angles [0, CUT) hold no medium — the
/// marcher skips them and the two cut faces sit at 0 and CUT·2π.
/// (Mirrored in the WGSL consts.)
pub const CUT: f32 = 0.125;

/// The WGSL surface for the gauge mode: the solved U(1) field bound as
/// two storage arrays (the matter phase, the plaquette flux distance),
/// painted per fragment — hue from the phase, the rainbow gas; the flux
/// distance darkens in the twist layer, the chutes you cannot paint
/// out; a fixed-key lambert sells the tube. The cell comes from the UV
/// by integer wrap, no sampler, no seam.
pub const GAUGE_SURFACE_WGSL: &str = r#"
struct GaugeFragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

// Materials bind at group 3 in this bevy (MATERIAL_BIND_GROUP_INDEX);
// group 2 was the older convention and left the surface undrawn.
@group(3) @binding(0) var<storage, read> gauge_field: array<f32>;

/// The control register in WGSL: drift + camera position.
struct GaugeParams {
    hue_drift: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
}
@group(3) @binding(1) var<uniform> gauge_params: GaugeParams;

const FINE: u32 = 131072u;   // 65536 sites x 2 (phase, flux)
const BLOCKS: u32 = 32u;     // 32x32 coarse blocks over the 256x256
// The altitude ladder's six levels live at [131072, 134144, 134912,
// 135104, 135152, 135164) — block circular means at 32², 16², 8², 4²,
// 2², 1¹ (cos, sin, coherence triples). 135167 floats, uploaded once.
// The hue drift is NOT in this RAM: it is a control register
// (gauge_params below), written per frame at 16 bytes — the FPGA rule
// that data registers hold state and controls ride in their own
// register, never by re-burning the data bank.

fn hue6(t: f32) -> vec3<f32> {
    let k = (vec3<f32>(t * 6.0) + vec3<f32>(0.0, 4.0, 2.0)) % 6.0;
    return clamp(abs(k - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
}

/// The coarse field at block `(bx, bx_wrap, by)`, torus-wrapped: the
/// circular mean's (cos, sin, coherence) triple.
fn coarse(bx: i32, by: i32) -> vec3<f32> {
    let x = u32((bx + 32) % 32);
    let y = u32((by + 32) % 32);
    let base = FINE + (y * BLOCKS + x) * 3u;
    return vec3<f32>(gauge_field[base], gauge_field[base + 1u], gauge_field[base + 2u]);
}

/// Bilinear sample of the coarse circular-mean field at the fragment's
/// UV, wrap-aware: the smooth rainbow gas over the block lattice.
fn gas_hue(uv: vec2<f32>) -> vec3<f32> {
    let p = vec2<f32>(uv.x, uv.y) * f32(BLOCKS) - vec2<f32>(0.5);
    let fl = floor(p);
    let f = fract(p);
    let c00 = coarse(i32(fl.x), i32(fl.y));
    let c10 = coarse(i32(fl.x) + 1, i32(fl.y));
    let c01 = coarse(i32(fl.x), i32(fl.y) + 1);
    let c11 = coarse(i32(fl.x) + 1, i32(fl.y) + 1);
    // average the (cos, sin) pairs, then coherence = mean |vector|
    let cosv = mix(mix(c00.x, c10.x, f.x), mix(c01.x, c11.x, f.x), f.y);
    let sinv = mix(mix(c00.y, c10.y, f.x), mix(c01.y, c11.y, f.x), f.y);
    let coh = mix(mix(c00.z, c10.z, f.x), mix(c01.z, c11.z, f.x), f.y);
    let hue = (atan2(sinv, cosv) / 6.28318530718 + 1.0) % 1.0;
    return vec3<f32>(hue + gauge_params.hue_drift, coh, 0.0);
}

@fragment
fn fragment(mesh: GaugeFragmentIn) -> @location(0) vec4<f32> {
    let gas = gas_hue(mesh.uv);
    let h = hue6(gas.x);
    let x = u32(min(mesh.uv.x, 0.99999) * 256.0);
    let y = u32(min(mesh.uv.y, 0.99999) * 256.0);
    let site = x + 256u * y;
    // the twist layer stays at site resolution: the chutes are crisp
    let twist = 1.0 - 0.55 * gauge_field[site * 2u + 1u];
    // incoherent gas washes toward gray: saturation is the coherence
    let sat = 0.30 + 0.70 * gas.y;
    let lam = max(
        dot(normalize(mesh.world_normal), normalize(vec3<f32>(0.45, -0.5, 0.74))),
        0.0,
    );
    let shade = 0.34 + 0.66 * lam;
    return vec4<f32>(h * sat * shade * twist, 1.0);
}
"#;

pub static GAUGE_SURFACE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The WGSL slice: the bulk. Each fragment is an entry point on the
/// torus surface; the ray marches the tube's interior — the distance
/// field is the signed distance to the tube's own surface, and depth
/// into the bulk is 1 − d/r, the same level-set function whose level
/// torii are the nested shells. The colour at a sample comes from the
/// altitude ladder: depth picks the coarsening (the RG flow as a
/// radial coordinate), (u, ψ) picks the block, bilinear with wrap.
/// Opacity is the coherence — incoherent gas stays see-through, which
/// the ladder's measured receipt says is most of it.
pub const GAUGE_SLICE_WGSL: &str = r#"
struct GaugeFragmentIn {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
}

@group(3) @binding(0) var<storage, read> gauge_field: array<f32>;

struct GaugeParams {
    hue_drift: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
}
@group(3) @binding(1) var<uniform> gauge_params: GaugeParams;

// Ladder level offsets: [131072, 134144, 134912, 135104, 135152, 135164),
// grids 32², 16², 8², 4², 2², 1¹.
const LADDER: array<u32, 6> = array<u32, 6>(
    131072u, 134144u, 134912u, 135104u, 135152u, 135164u
);
const R: f32 = 1.0;
const TUBE: f32 = 0.42;
const CUT: f32 = 0.125;   // the open wedge: toroidal angles [0, CUT)

fn hue6(t: f32) -> vec3<f32> {
    let k = (vec3<f32>(t * 6.0) + vec3<f32>(0.0, 4.0, 2.0)) % 6.0;
    return clamp(abs(k - 3.0) - 1.0, vec3<f32>(0.0), vec3<f32>(1.0));
}

/// The signed distance to the tube's surface — the field the march walks.
fn sd_torus(p: vec3<f32>) -> f32 {
    return length(vec2<f32>(length(p.xz) - R, p.y)) - TUBE;
}

/// One ladder cell: (cos, sin, coherence) at (x, y) of an n×n grid.
fn cell_at(base: u32, n: u32, x: u32, y: u32) -> vec3<f32> {
    let idx = base + (y * n + x) * 3u;
    return vec3<f32>(gauge_field[idx], gauge_field[idx + 1u], gauge_field[idx + 2u]);
}

/// One ladder level at one (u, ψ), bilinear with torus wrap. The grid
/// is n×n; block (bx, by) carries (cos, sin, coherence).
fn ladder_at(k: u32, u01: f32, psi01: f32) -> vec3<f32> {
    let n = 32u >> k;
    let nf = f32(n);
    let p = vec2<f32>(u01, psi01) * nf - vec2<f32>(0.5);
    let fl = floor(p);
    let f = fract(p);
    let base = LADDER[k];
    let bx = i32(fl.x);
    let by = i32(fl.y);
    let x0 = u32((bx + i32(n)) % i32(n));
    let y0 = u32((by + i32(n)) % i32(n));
    let x1 = (x0 + 1u) % n;
    let y1 = (y0 + 1u) % n;
    let c00 = cell_at(base, n, x0, y0);
    let c10 = cell_at(base, n, x1, y0);
    let c01 = cell_at(base, n, x0, y1);
    let c11 = cell_at(base, n, x1, y1);
    let cosv = mix(mix(c00.x, c10.x, f.x), mix(c01.x, c11.x, f.x), f.y);
    let sinv = mix(mix(c00.y, c10.y, f.x), mix(c01.y, c11.y, f.x), f.y);
    let coh = mix(mix(c00.z, c10.z, f.x), mix(c01.z, c11.z, f.x), f.y);
    return vec3<f32>(cosv, sinv, coh);
}

/// The field inside the tube: depth into the bulk picks the ladder
/// level (the RG flow as a radial coordinate), (u, ψ) picks the block.
/// Returns (hue, coherence).
fn field_at(p: vec3<f32>) -> vec2<f32> {
    let u = atan2(p.z, p.x);
    let centre = vec3<f32>(R * cos(u), 0.0, R * sin(u));
    let v = p - centre;
    let d = length(v);
    let radial = vec3<f32>(cos(u), 0.0, sin(u));
    let psi = atan2(v.y, dot(v, radial));
    let depth = clamp(1.0 - d / TUBE, 0.0, 1.0);
    let lf = depth * 5.0;
    let k0 = u32(min(floor(lf), 4.0));
    let f = lf - floor(lf);
    let u01 = u / 6.28318530718;
    let psi01 = psi / 6.28318530718 + 0.5;
    let a = ladder_at(k0, u01, psi01);
    let b = ladder_at(k0 + 1u, u01, psi01);
    let cosv = mix(a.x, b.x, f);
    let sinv = mix(a.y, b.y, f);
    let coh = mix(a.z, b.z, f);
    let hue = (atan2(sinv, cosv) / 6.28318530718 + 1.0) % 1.0;
    return vec2<f32>(hue, coh);
}

/// The wedge: toroidal angles [0, CUT·2π) hold no medium. Signed:
/// negative inside the wedge, positive outside — a plain CSG term.
fn sd_wedge(p: vec3<f32>) -> f32 {
    let thw = CUT * 6.28318530718;
    return max(-p.z, -sin(thw) * p.x + cos(thw) * p.z);
}

/// The cut face, emergent: shaded where the march crosses the wedge
/// wall. The wall's toroidal angle is the crossing point's own; depth
/// and ψ come from the wall's geometry; the ladder reads exactly as
/// the march does — concentric hue rings with a dark rung per level.
fn face_shade(pf: vec3<f32>) -> vec3<f32> {
    var u01 = atan2(pf.z, pf.x) / 6.28318530718;
    u01 = (u01 + 1.0) % 1.0;
    // the raw angle sits at 0 or at CUT — fold the 2π−ε spelling back
    let raw = u01;
    if (raw > 0.5) {
        u01 = u01 - 1.0;
    }
    let pad = 0.008;
    u01 = clamp(u01, pad, CUT - pad);
    // the wall's own geometry: which plane, its centre ring
    let thw = select(0.0, CUT * 6.28318530718, raw > CUT * 0.5);
    let centre = vec3<f32>(R * cos(thw), 0.0, R * sin(thw));
    let v = pf - centre;
    let d = length(v);
    let radial = vec3<f32>(cos(thw), 0.0, sin(thw));
    let psi = atan2(v.y, dot(v, radial));
    let depth = clamp(1.0 - d / TUBE, 0.0, 1.0);
    let lf = depth * 5.0;
    let k0 = u32(min(floor(lf), 4.0));
    let f = lf - floor(lf);
    let a = ladder_at(k0, u01, psi / 6.28318530718 + 0.5);
    let b = ladder_at(k0 + 1u, u01, psi / 6.28318530718 + 0.5);
    let cosv = mix(a.x, b.x, f);
    let sinv = mix(a.y, b.y, f);
    let coh = mix(a.z, b.z, f);
    let hue = (atan2(sinv, cosv) / 6.28318530718 + 1.0) % 1.0;
    // the rungs: a dark ring at each level boundary, the ladder's ticks
    let edge = min(fract(lf), 1.0 - fract(lf));
    let ring = 1.0 - smoothstep(0.0, 0.05, edge);
    // the rim: the outer edge (d -> TUBE) meets the removed skin
    let rim = smoothstep(0.86, 1.0, d / TUBE);
    let lam = 0.55 + 0.45 * (1.0 - rim);
    let sat = 0.30 + 0.70 * coh;
    return hue6(hue + gauge_params.hue_drift) * sat * lam * (1.0 - 0.55 * ring);
}

/// The march, CSG: one field, sd = max(sd_torus, -sd_wedge). The ray
/// walks the kept solid; in empty space it sphere-traces ahead; a sign
/// change of the wedge term while inside the torus IS the cut face,
/// from either side — shaded opaque, attenuated by whatever gas the
/// ray already crossed. No meshes carry the cut: it reveals itself.
@fragment
fn fragment(mesh: GaugeFragmentIn) -> @location(0) vec4<f32> {
    let cam = vec3<f32>(gauge_params.cam_x, gauge_params.cam_y, gauge_params.cam_z);
    var p = mesh.world_position.xyz;
    let dir = normalize(p - cam);
    var colour = vec3<f32>(0.0);
    var trans = 1.0;
    let h = (2.0 * TUBE) / 56.0;
    var p_prev = p;
    var prev_w = -sd_wedge(p);
    for (var i = 0; i < 96; i++) {
        let t = sd_torus(p);
        let w = -sd_wedge(p);
        if (t < 0.0 && w * prev_w < 0.0) {
            // crossed the wedge wall inside the torus: the face
            let f = clamp(prev_w / (prev_w - w), 0.0, 1.0);
            let pf = mix(p_prev, p, f);
            colour = colour + trans * face_shade(pf);
            trans = 0.0;
            break;
        } else if (max(t, w) >= 0.0) {
            // empty: leap the gap (the notch, or outside the tube)
            let step = min(max(t, w) + 0.004, 0.12);
            p_prev = p;
            prev_w = w;
            p = p + dir * step;
        } else {
            // inside the kept solid: gas
            let s = field_at(p);
            // optical depth: mid-tube chords saturate, grazing rays
            // stay light — brightness tracks chord length
            let alpha = 0.11 * (0.25 + 0.75 * s.y);
            let lit = hue6(s.x + gauge_params.hue_drift) * (0.35 + 0.65 * s.y);
            colour = colour + trans * lit * alpha;
            trans = trans * (1.0 - alpha);
            p_prev = p;
            prev_w = w;
            p = p + dir * h;
        }
        if (trans < 0.02) {
            break;
        }
    }
    return vec4<f32>(colour, 1.0 - trans);
}
"#;

pub static GAUGE_SLICE_SHADER: OnceLock<Handle<Shader>> = OnceLock::new();

/// The slice's material: the bulk. Same field RAM (one upload), same
/// control register; the fragment ray-marches the tube's interior and
/// composites the gas by depth through the altitude ladder. Blended:
/// the surface stays the boundary, the slice is the volume behind it.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct GaugeSliceMaterial {
    #[storage(0, read_only)]
    field: Handle<ShaderBuffer>,
    #[uniform(1)]
    params: GaugeParams,
}

impl Material for GaugeSliceMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(
            GAUGE_SLICE_SHADER
                .get()
                .expect("the slice shader is registered in setup")
                .clone(),
        )
    }

    /// Premultiplied: the march accumulates colour already weighted by
    /// transmittance, which is exactly premultiplied-alpha form.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// Double-sided: rays enter the near wall, and the far wall's
    /// fragments contribute nothing (their march starts outside).
    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The control register's Rust side: the basis-change phase plus the
/// camera position — the transform pushed onto the stack each frame.
/// The WGSL declares the same shape itself — the derive makes the
/// layout, not the type.
#[derive(ShaderType, Clone)]
pub struct GaugeParams {
    hue_drift: f32,
    cam_x: f32,
    cam_y: f32,
    cam_z: f32,
}

/// The gauge surface's material: the exact field bound as one read-only
/// storage array, uploaded once — the configuration rests, a fixed-shape
/// data register. The global hue drift is the separate control register
/// (`params`), 16 bytes rewritten per frame.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct GaugeSurfaceMaterial {
    /// One buffer, three regions:
    /// `[0 .. 131072)`        — fine field, `site * 2` the matter phase,
    ///                          `site * 2 + 1` the plaquette flux distance;
    /// `[131072 .. 135167)`   — the altitude ladder, six coarsenings
    ///                          (32² … 1¹) as (cos, sin, coherence) triples:
    ///                          the nested torii the bulk reads.
    #[storage(0, read_only)]
    field: Handle<ShaderBuffer>,
    /// The control register: the basis-change phase.
    #[uniform(1)]
    params: GaugeParams,
}

impl Material for GaugeSurfaceMaterial {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(
            GAUGE_SURFACE_SHADER
                .get()
                .expect("the gauge surface shader is registered in setup")
                .clone(),
        )
    }

    /// Double-sided: the same wrap is visible from inside the hole.
    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Component)]
pub struct GaugeSurface;

#[derive(Component)]
pub struct GaugeSlice;

/// Block circular means over the lattice: each `block × block` window's
/// phases averaged as unit vectors, returned as (cos, sin, coherence)
/// triples, row-major, torus-wrapped. The averaging runs on the unit
/// vectors so a global phase rotation rotates every mean exactly — the
/// drift stays the basis change the theorem says it is.
fn block_circular_means(phase: &[f32], side: usize, block: usize) -> Vec<f32> {
    let blocks = side / block;
    let mut out = Vec::with_capacity(blocks * blocks * 3);
    for by in 0..blocks {
        for bx in 0..blocks {
            let mut cs = 0.0f32;
            let mut sn = 0.0f32;
            for dy in 0..block {
                for dx in 0..block {
                    let angle =
                        phase[(by * block + dy) * side + bx * block + dx] * std::f32::consts::TAU;
                    cs += angle.cos();
                    sn += angle.sin();
                }
            }
            let n = (block * block) as f32;
            let length = (cs * cs + sn * sn).sqrt();
            let (unit_cs, unit_sn) = if length > 1e-6 {
                (cs / length, sn / length)
            } else {
                (1.0, 0.0)
            };
            out.push(unit_cs);
            out.push(unit_sn);
            out.push(length / n);
        }
    }
    out
}

/// The control register's writer: the gas's global hue advances one
/// full turn every 40 seconds (a global gauge transform — every
/// covariant difference is bit-exactly invariant, the links do not
/// move), and the camera position is the transform pushed onto the
/// stack each frame. 16 bytes per material per frame; the field RAM
/// is never touched after setup.
pub fn gauge_drift(
    cameras: Query<&Transform, With<Camera3d>>,
    mut surfaces: ResMut<Assets<GaugeSurfaceMaterial>>,
    mut slices: ResMut<Assets<GaugeSliceMaterial>>,
) {
    let Ok(cam) = cameras.single() else {
        return;
    };
    let c = cam.translation;
    // The palette is pinned: hue_drift stays 0, so colour moves only when the
    // field's own phases move. The old wall-clock rotation was paint — a global
    // phase rotation, the one transformation U(1) says is nothing — and the
    // field RAM is a certified snapshot until the dynamics are wired in.
    let drift = 0.0;
    for (_, material) in surfaces.iter_mut() {
        material.params.hue_drift = drift;
        material.params.cam_x = c.x;
        material.params.cam_y = c.y;
        material.params.cam_z = c.z;
    }
    for (_, material) in slices.iter_mut() {
        material.params.hue_drift = drift;
        material.params.cam_x = c.x;
        material.params.cam_y = c.y;
        material.params.cam_z = c.z;
    }
}

/// Spawn the gauge views: the field computed once (exact), the ladder,
/// one field RAM uploaded here and never again, both materials bound to
/// it, and the surface + slice meshes. The meshes are the torus surface
/// the caller already builds for the NCA view — fragments are entry
/// points, and both views share them.
pub fn spawn_gauge(
    commands: &mut Commands,
    gauge_materials: &mut Assets<GaugeSurfaceMaterial>,
    slice_materials: &mut Assets<GaugeSliceMaterial>,
    buffers: &mut Assets<ShaderBuffer>,
    surface_mesh: Handle<Mesh>,
) {
    let mut state = GaugeState::new();
    let field = field_ram(&state.links, &state.matter);
    let field_buffer = buffers.add(ShaderBuffer::from(field));
    state.field_buffer = field_buffer.clone();
    commands.insert_resource(state);
    let gauge_handle = gauge_materials.add(GaugeSurfaceMaterial {
        field: field_buffer.clone(),
        params: GaugeParams {
            hue_drift: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_z: 0.0,
        },
    });
    let gauge_mesh = surface_mesh.clone();
    commands.spawn((
        Mesh3d(gauge_mesh),
        MeshMaterial3d(gauge_handle),
        GaugeSurface,
        Visibility::Hidden,
    ));
    // The slice: the bulk. The same mesh (fragments are entry points),
    // the same field RAM, the same control register — only the march
    // differs. Hidden until the slice mode shows it.
    let slice_handle = slice_materials.add(GaugeSliceMaterial {
        field: field_buffer.clone(),
        params: GaugeParams {
            hue_drift: 0.0,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_z: 0.0,
        },
    });
    let slice_mesh = surface_mesh.clone();
    commands.spawn((
        Mesh3d(slice_mesh),
        MeshMaterial3d(slice_handle),
        GaugeSlice,
        Visibility::Hidden,
    ));
}

// ---------------------------------------------------------------------------
// The descent: the field is not a painting, it is the system
// ---------------------------------------------------------------------------

/// The gauge field as a living state: the exact links Gauss's law solved,
/// the charged matter riding them, the action ledger, and the handle of the
/// field RAM so each generation can re-upload the same-sized buffer.
#[derive(Resource)]
pub struct GaugeState {
    pub links: Links,
    pub matter: Matter,
    pub generation: u64,
    /// The lattice action at the last generation (lower = further downhill).
    pub action: i64,
    /// The action at generation 0; the ledger's delta is measured from here.
    pub action0: i64,
    pub descending: bool,
    pub field_buffer: Handle<ShaderBuffer>,
}

impl GaugeState {
    /// Gauss's law solved once, the matter relaxed beside it, the ledger opened.
    pub fn new() -> Self {
        let charges = blanket_charges();
        let links: Links = solve_gauss(&charges);
        let mut matter: Matter = matter_from_blanket();
        for _ in 0..4 {
            matter_sweep(&links, &mut matter);
        }
        let action0 = action(&links);
        Self {
            links,
            matter,
            generation: 0,
            action: action0,
            action0,
            descending: true,
            field_buffer: Handle::default(),
        }
    }
}

/// The whole field RAM for a state: the fine phase/flux pairs plus the
/// six-rung altitude ladder. Always the same length, so re-uploads never
/// resize the GPU buffer under a live bind group.
pub fn field_ram(links: &Links, matter: &Matter) -> Vec<f32> {
    let mut field = Vec::with_capacity(GAUGE_SIDE * GAUGE_SIDE * 2 + 4200);
    for i in 0..GAUGE_SIDE * GAUGE_SIDE {
        let (y, x) = (i / GAUGE_SIDE, i % GAUGE_SIDE);
        field.push(matter.at(x, y) as f32 / 65536.0);
        field.push(flux_distance(plaquette(links, x, y)) as f32 / 32768.0);
    }
    let phase: Vec<f32> = (0..GAUGE_SIDE * GAUGE_SIDE)
        .map(|i| matter.at(i % GAUGE_SIDE, i / GAUGE_SIDE) as f32 / 65536.0)
        .collect();
    for block in [32usize, 16, 8, 4, 2, 1] {
        field.extend(block_circular_means(&phase, GAUGE_SIDE, block));
    }
    field
}

/// One generation per `tick_ms` of wall-clock time (the simulation
/// clock, not frames): a relax sweep (the lattice's own gradient
/// descent — the action is the Lyapunov function), a matter sweep
/// beside it, the field RAM rebuilt and re-uploaded same-sized. The
/// ledger records the action; the greedy is not a proven descent, so a
/// rise is a measured fact the panel will show, not an error to hide.
pub fn gauge_descend(
    host: Option<Res<HostResource>>,
    mut state: ResMut<GaugeState>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    time: Res<Time>,
    mut acc: Local<f64>,
) {
    let Some(host) = host else { return };
    if !state.descending || !host.0.running {
        return;
    }
    if host.0.mode != Mode::Gauge && host.0.mode != Mode::Slice {
        return;
    }
    *acc += time.delta_secs_f64();
    let period = host.0.tick_ms as f64 / 1000.0;
    if *acc < period {
        return;
    }
    *acc = 0.0;
    let GaugeState { links, matter, .. } = &mut *state;
    relax_sweep(links);
    matter_sweep(links, matter);
    state.generation += 1;
    state.action = action(&state.links);
    if state.generation % 256 == 0 {
        eprintln!(
            "[gauge descend] gen {} action {} (d{})",
            state.generation,
            state.action,
            state.action - state.action0
        );
    }
    let field = field_ram(&state.links, &state.matter);
    if let Some(mut buffer) = buffers.get_mut(&state.field_buffer) {
        buffer.clear();
        buffer.extend_from_slice(&field);
    }
}
