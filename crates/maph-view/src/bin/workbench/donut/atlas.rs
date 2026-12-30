//! The atlas view: every torus of the workbench on one screen, inside the
//! workbench itself.
//!
//! Static panels, computed once at setup from the exact objects: the 16x16
//! machine (the 34 certified class masks), the rule 110 strip on the
//! 256-word ring, the 256x256 blanket weave, the solved U(1) flux, the
//! matter after four sweeps, the 32^2 ladder rung, the hex 3-colouring and
//! a seed-1 SU(2) plaquette action, plus the pipeline as text.
//!
//! The atlas is a mode (`Mode::Atlas`, key A, radio "atlas" in the
//! workstation chrome). `main`'s `atlas_layout` shows this root and hides
//! the readout card and keymap while the atlas is up; the workstation
//! chrome stays (its radio is the way back). The three columns live in a
//! node that leaves the right 232 px free for that chrome.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use maph::pipeline::donut::{SIDE as DONUT_SIDE, bit, ring_step};
use maph::pipeline::link::{
    SIDE as L, blanket_charges, flux_distance, matter_from_blanket, matter_sweep, plaquette,
    solve_gauss,
};
use maph::pipeline::universe::blanket_derived;
use maph::structure::su2_lattice::{Su2Links, UNITS, action_of, plaquette as su2_plaquette};
use maph::structure::triangular::Triangular;

use super::machine::Host;

/// Marks the atlas overlay root (shown only in `Mode::Atlas`).
#[derive(Component)]
pub struct AtlasRoot;

const CARD: Color = Color::srgb(0.051, 0.043, 0.133);
const EDGE: Color = Color::srgb(0.227, 0.165, 0.416);
const TITLE: Color = Color::srgb(1.0, 0.55, 0.94);
const DIM: Color = Color::srgb(0.545, 0.569, 0.788);
const INK: Color = Color::srgb(0.847, 0.863, 1.0);

const OFF: [u8; 3] = [16, 14, 40];
const GOLDRGB: [u8; 3] = [255, 212, 121];
const VOIDRGB: [u8; 3] = [10, 8, 28];
const TRI: [[u8; 3]; 3] = [[255, 212, 121], [255, 80, 208], [140, 255, 208]];
const HEAT: [[f32; 3]; 5] = [
    [10.0, 8.0, 28.0],
    [58.0, 26.0, 128.0],
    [192.0, 32.0, 160.0],
    [255.0, 212.0, 121.0],
    [255.0, 255.0, 255.0],
];

fn heat(t: f32) -> [u8; 3] {
    let p = t.clamp(0.0, 1.0) * 4.0;
    let i = (p.floor() as usize).min(3);
    let f = p - i as f32;
    let (a, b) = (HEAT[i], HEAT[i + 1]);
    [
        (a[0] + (b[0] - a[0]) * f) as u8,
        (a[1] + (b[1] - a[1]) * f) as u8,
        (a[2] + (b[2] - a[2]) * f) as u8,
    ]
}

fn rgba(w: usize, h: usize, rgb: &[u8]) -> Image {
    let mut data = Vec::with_capacity(w * h * 4);
    for p in rgb.chunks_exact(3) {
        data.extend_from_slice(&[p[0], p[1], p[2], 255]);
    }
    Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

struct AtlasImages {
    machine: Handle<Image>,
    evolve: Handle<Image>,
    blanket: Handle<Image>,
    flux: Handle<Image>,
    matter: Handle<Image>,
    ladder: Handle<Image>,
    hexc: Handle<Image>,
    su2: Handle<Image>,
}

fn build_images(host: &Host, images: &mut Assets<Image>) -> AtlasImages {
    // the 34 certified class masks as one tiled sheet (8 x 5, 48 px tiles)
    const TILE: usize = 48;
    const STRIDE: usize = 51;
    const COLS: usize = 8;
    const ROWS: usize = 5;
    let (mw, mh) = (COLS * STRIDE - 3, ROWS * STRIDE - 3);
    let mut m = vec![0u8; mw * mh * 3];
    for p in m.chunks_exact_mut(3) {
        p.copy_from_slice(&VOIDRGB);
    }
    for c in 0..host.machine.len() {
        let st = host.machine.state(c);
        let (ox, oy) = ((c % COLS) * STRIDE, (c / COLS) * STRIDE);
        for py in 0..TILE {
            for px in 0..TILE {
                let cell = (py / 3) * DONUT_SIDE + (px / 3);
                let col = if bit(&st, cell) { GOLDRGB } else { OFF };
                let i = ((oy + py) * mw + ox + px) * 3;
                m[i..i + 3].copy_from_slice(&col);
            }
        }
    }

    // rule 110 on the ring, 96 steps from class 0, drawn at 2 px per cell
    let mut state = host.machine.state(0);
    let (ew, eh) = (DONUT_SIDE * DONUT_SIDE * 2, 96 * 2);
    let mut e = vec![0u8; ew * eh * 3];
    for row in 0..96 {
        for py in 0..2 {
            for cx in 0..DONUT_SIDE * DONUT_SIDE {
                let col = if bit(&state, cx) { GOLDRGB } else { OFF };
                for dx in 0..2 {
                    let i = ((row * 2 + py) * ew + cx * 2 + dx) * 3;
                    e[i..i + 3].copy_from_slice(&col);
                }
            }
        }
        state = ring_step(&state);
    }

    // the blanket 256 x 256
    let blanket = blanket_derived();
    let mut b = vec![0u8; L * L * 3];
    for y in 0..L {
        for x in 0..L {
            let col = if blanket.get(y, x) { GOLDRGB } else { OFF };
            let i = (y * L + x) * 3;
            b[i..i + 3].copy_from_slice(&col);
        }
    }

    // the solved U(1) field: flux normalised to its own maximum
    let charges = blanket_charges();
    let links = solve_gauss(&charges);
    let mut matter = matter_from_blanket();
    for _ in 0..4 {
        matter_sweep(&links, &mut matter);
    }
    let mut fl = vec![0i32; L * L];
    let mut lift = 0i32;
    for y in 0..L {
        for x in 0..L {
            let d = flux_distance(plaquette(&links, x, y));
            fl[y * L + x] = d;
            lift = lift.max(d);
        }
    }
    let mut f = vec![0u8; L * L * 3];
    for i in 0..L * L {
        let col = heat(fl[i] as f32 / lift.max(1) as f32);
        f[i * 3..i * 3 + 3].copy_from_slice(&col);
    }

    // matter phase after four sweeps
    let mut mt = vec![0u8; L * L * 3];
    for y in 0..L {
        for x in 0..L {
            let col = heat(matter.at(x, y) as f32 / 32768.0);
            let i = (y * L + x) * 3;
            mt[i..i + 3].copy_from_slice(&col);
        }
    }

    // the 32^2 rung of the ladder: block coherence of the matter phase
    const LAD: usize = 32;
    const BLOCK: usize = L / LAD;
    let mut ld = vec![0u8; LAD * LAD * 3];
    for by in 0..LAD {
        for bx in 0..LAD {
            let (mut c, mut s) = (0.0f64, 0.0f64);
            for dy in 0..BLOCK {
                for dx in 0..BLOCK {
                    let ph = matter.at(bx * BLOCK + dx, by * BLOCK + dy) as f64 / 65536.0
                        * std::f64::consts::TAU;
                    c += ph.cos();
                    s += ph.sin();
                }
            }
            let n = (BLOCK * BLOCK) as f64;
            let coh = ((c / n).powi(2) + (s / n).powi(2)).sqrt();
            let col = heat(coh as f32);
            let i = (by * LAD + bx) * 3;
            ld[i..i + 3].copy_from_slice(&col);
        }
    }

    // the hex 3-colouring on Triangular<16> (twist 1)
    let mut hx = vec![0u8; DONUT_SIDE * DONUT_SIDE * 3];
    for y in 0..DONUT_SIDE {
        for x in 0..DONUT_SIDE {
            let col = TRI[Triangular::<16>::colour_at(x, y) as usize];
            let i = (y * DONUT_SIDE + x) * 3;
            hx[i..i + 3].copy_from_slice(&col);
        }
    }

    // SU(2) on 12 x 12, seed 1: plaquette action 2 - tr in 0..4
    const S2: usize = 12;
    let mut su2 = Su2Links::<S2>::vacuum();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for i in 0..S2 * S2 {
        su2.one[i] = UNITS[(next() % 24) as usize];
        su2.two[i] = UNITS[(next() % 24) as usize];
    }
    let mut s2 = vec![0u8; S2 * S2 * 3];
    for y in 0..S2 {
        for x in 0..S2 {
            let a = action_of(&su2_plaquette(&su2, x, y));
            let col = heat(a as f32 / 4.0);
            let i = (y * S2 + x) * 3;
            s2[i..i + 3].copy_from_slice(&col);
        }
    }

    AtlasImages {
        machine: images.add(rgba(mw, mh, &m)),
        evolve: images.add(rgba(ew, eh, &e)),
        blanket: images.add(rgba(L, L, &b)),
        flux: images.add(rgba(L, L, &f)),
        matter: images.add(rgba(L, L, &mt)),
        ladder: images.add(rgba(LAD, LAD, &ld)),
        hexc: images.add(rgba(DONUT_SIDE, DONUT_SIDE, &hx)),
        su2: images.add(rgba(S2, S2, &s2)),
    }
}

fn label(font: &Handle<Font>, size: f32, color: Color, s: &str) -> (Text, TextFont, TextColor) {
    (
        Text::new(s.to_string()),
        TextFont {
            font: font.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}

fn card_bg() -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            padding: UiRect::all(px(6)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(CARD),
        BorderColor::all(EDGE),
    )
}

fn img(handle: &Handle<Image>, w: f32, h: f32) -> (ImageNode, Node) {
    (
        ImageNode::new(handle.clone()),
        Node {
            width: px(w),
            height: px(h),
            ..default()
        },
    )
}

/// Spawn the atlas overlay (hidden; `atlas_layout` shows it in `Mode::Atlas`).
pub fn spawn(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    assets: &AssetServer,
    host: &Host,
) {
    let a = build_images(host, images);
    let mono: Handle<Font> = assets.load(bevy::feathers::constants::fonts::MONO);
    let bold: Handle<Font> = assets.load(bevy::feathers::constants::fonts::BOLD);
    let col_node = || Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        flex_grow: 1.0,
        flex_basis: Val::Px(0.0),
        ..default()
    };

    // the opaque backdrop: covers the whole window (and the 3D scene behind
    // it) while the atlas is up; GlobalZIndex keeps it under the cards and
    // under the workstation chrome, which stays on top.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgb(0.016, 0.014, 0.035)),
        GlobalZIndex(-1),
        AtlasRoot,
    ));

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                right: px(232),
                bottom: px(0),
                padding: UiRect::all(px(10)),
                flex_direction: FlexDirection::Row,
                column_gap: px(8),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgb(0.016, 0.014, 0.035)),
            AtlasRoot,
        ))
        .with_children(|root| {
            // ---- column 1: the small torus ----
            root.spawn(col_node()).with_children(|col| {
                col.spawn(label(&bold, 15.0, INK, "the workbench atlas"));
                col.spawn(label(
                    &mono,
                    10.0,
                    DIM,
                    "every torus on one screen · exact fields",
                ));
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(
                        &bold,
                        11.5,
                        TITLE,
                        "the machine · 16 × 16 · 34 classes",
                    ));
                    c.spawn(img(&a.machine, 220.0, 132.0));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(
                        &bold,
                        11.5,
                        TITLE,
                        "evolve · rule 110 · ring 256 · 96 steps",
                    ));
                    c.spawn(img(&a.evolve, 220.0, 82.0));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(&bold, 11.5, TITLE, "the ring · 256 words · B(4,4)"));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "one 256-set: the 16×16 grid and the cycle",
                    ));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "the (16,1) coil winds it round the torus",
                    ));
                    c.spawn(label(&mono, 10.0, DIM, "the NCA canvas is the same 16×16"));
                });
            });

            // ---- column 2: the blanket torus ----
            root.spawn(col_node()).with_children(|col| {
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(
                        &bold,
                        11.5,
                        TITLE,
                        "the blanket · 256 × 256 = 65,536",
                    ));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "16 blocks × 16 rows × 256 columns (the tape)",
                    ));
                    c.spawn(img(&a.blanket, 216.0, 216.0));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(&bold, 11.5, TITLE, "gauge · solved U(1) flux · 256²"));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "charges = ±1 = blanket bits → solve_gauss",
                    ));
                    c.spawn(img(&a.flux, 130.0, 130.0));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(&bold, 11.5, TITLE, "matter · phase after 4 sweeps"));
                    c.spawn(label(&mono, 10.0, DIM, "matter_from_blanket → 4 sweeps"));
                    c.spawn(img(&a.matter, 130.0, 130.0));
                });
            });

            // ---- column 3: ladder, library arenas, the pipeline ----
            root.spawn(col_node()).with_children(|col| {
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(&bold, 11.5, TITLE, "ladder · block coherence · 32²"));
                    c.spawn(label(&mono, 10.0, DIM, "six rungs: 32² 16² 8² 4² 2² 1"));
                    c.spawn(img(&a.ladder, 110.0, 110.0));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(
                        &bold,
                        11.5,
                        TITLE,
                        "hex · Triangular<16> · 3-colouring",
                    ));
                    c.spawn(label(&mono, 10.0, DIM, "3 ∤ 16 → seam twist 1"));
                    c.spawn(img(&a.hexc, 110.0, 110.0));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(
                        &bold,
                        11.5,
                        TITLE,
                        "SU(2) · 12 × 12 · 24 Hurwitz units",
                    ));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "plaquette action 2 − tr ∈ 0..4 · seed 1",
                    ));
                    c.spawn(img(&a.su2, 110.0, 110.0));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(&bold, 11.5, TITLE, "library only · not on the donut"));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "colour · 27-group · 3 families · N×N",
                    ));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "chamber · θ,E ∈ Z/65536 on 256² Links",
                    ));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(&bold, 11.5, TITLE, "the pipeline"));
                    c.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "ring 256 → machine 16² → blanket 256²",
                    ));
                    c.spawn(label(&mono, 10.0, DIM, "→ gauge 256² → ladder 32²→1"));
                    c.spawn(label(&mono, 10.0, DIM, "A or the atlas radio: back"));
                });
            });
        });
}
