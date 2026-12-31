//! The Standard Model scene: one generation's exact table beside the three
//! gauge link fields running live on their tori.
//!
//! Left: the ledger, every number taken from `maph::standard_model` and the
//! group constants — the five Weyl fields and the Higgs (colour × weak rep,
//! `6Y`, dimension, the electric charges `6Q = 6T3 + 6Y`), the four anomaly
//! columns (which cancel: the totals are computed, not written), and the
//! gauge sector (the adjoints 8 + 3 + 1, the products, the field count).
//!
//! Right: the three link fields, live. Each is the real object from the
//! crate, stepped one local sweep per tick:
//!
//! - `U(1)_Y`: `pipeline::link::Links` on the 256² blanket torus — the exact
//!   Gauss-law solution of the blanket's ±1 charges — with the charged
//!   scalar living on it: the picture is the matter phase sheet `θ`, hopping
//!   one greedy sweep a tick (gauge-invariant covariant differences only);
//!   the links also take a unit plaquette-flip sweep (a closed loop, so
//!   Gauss's law survives every step);
//! - `SU(2)_L`: `su2_lattice::Su2Links<32>` — links in the 24 Hurwitz units
//!   of `2T`, plaquette action `2 − tr` in 0..4, greedy `relax_sweep`;
//! - `SU(3)_c`: `color_lattice::ColorLinks<32>` — links in the 27 monomials
//!   on the triangular torus, action `6S = Σ (6 − 2 Re tr)` in sixths.
//!
//! Keys: `space` run/pause, `S` one sweep, `R` re-seed the two random link
//! fields. `--screenshot PATH` frames at 90 frames (a few sweeps in).

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};

use maph::gauge::Su2;
use maph::pipeline::link::{
    Links, Matter, SIDE as BLANKET, action as u1_action, blanket_charges, coupled_action,
    matter_from_blanket, matter_sweep, relax_sweep as u1_relax, solve_gauss,
};
use maph::standard_model::{
    BBoson, Contribution, DownSinglet, ElectronSinglet, Gluon, Hand, Higgs, Left, LeptonDoublet,
    Multiplet, QuarkDoublet, Right, UpSinglet, WBoson, one_generation,
};
use maph::structure::color_lattice::{
    ColorLinks, action as colour_action, holonomy_down, holonomy_up, relax_sweep as colour_relax,
};
use maph::structure::lattice_qcd::action_of as triangle_action;
use maph::structure::su2_lattice::{
    Su2Links, UNITS, action as weak_action, action_of as weak_action_of,
    plaquette as weak_plaquette, relax_sweep as weak_relax,
};
use maph::structure::su3::{Su3, TheMonomialGroupCloses};

use crate::palette::{DIM, INK, TITLE, card_bg, img, label, new_image, sheet};
use crate::scene::Scene;

/// The SU(2) and SU(3) lattice side: 32 × 32 = 1,024 cells.
const SIDE: usize = 32;
/// Each SU(2)/SU(3) cell is drawn as a `BLOCK × BLOCK` square: 128 × 128.
const BLOCK: usize = 4;
/// The pixel side of a drawn SU(2)/SU(3) sheet.
const PIXELS: usize = SIDE * BLOCK;
/// Seconds between sweeps while running.
const SWEEP_SECONDS: f32 = 0.30;
/// The starting seed (re-seeded by `R`).
const SEED: u64 = 0x9e37_79b9_7f4a_7c15;

/// The five Weyl fields of one generation, plus the Higgs row.
type Ledger = Vec<(Row, Contribution)>;

/// One row of the multiplet table, as numbers.
struct Row {
    name: &'static str,
    colour: usize,
    weak: usize,
    sixths: i64,
}

/// The live model: three link fields, the clock and the sweep count.
#[derive(Resource)]
struct Model {
    /// `U(1)_Y`: the Gauss-law solution on the 256² blanket torus, and the
    /// charged scalar field hopping on its links.
    hyper: Links,
    matter: Matter,
    /// How many sites the matter sweep has moved so far.
    moved: u64,
    /// `SU(2)_L`: the 32² square torus over the 24 Hurwitz units.
    weak: Su2Links<SIDE>,
    /// `SU(3)_c`: the 32² triangular torus over the 27 monomials.
    colour: ColorLinks<SIDE>,
    running: bool,
    sweeps: u32,
    seed: u64,
    clock: f32,
    dirty: bool,
}

/// The three field-sheet image handles.
#[derive(Resource)]
struct Sheets {
    hyper: Handle<Image>,
    weak: Handle<Image>,
    colour: Handle<Image>,
}

/// A dynamic status line, repainted after every sweep.
#[derive(Component, Clone, Copy)]
enum Line {
    Sweep,
    Hyper,
    Weak,
    Colour,
}

/// A 64-bit xorshift: the deterministic seed for the random link fields.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

impl Model {
    /// The starting configuration: the exact Gauss solution for hypercharge,
    /// and Hurwitz / monomial links uniformly drawn for the other two.
    fn fresh(seed: u64) -> Self {
        let mut state = seed | 1;
        let hyper = solve_gauss(&blanket_charges());
        let matter = matter_from_blanket();
        let mut weak = Su2Links::<SIDE>::vacuum();
        for i in 0..SIDE * SIDE {
            weak.one[i] = UNITS[(next(&mut state) % 24) as usize];
            weak.two[i] = UNITS[(next(&mut state) % 24) as usize];
        }
        let monomials = TheMonomialGroupCloses::elements();
        let mut colour = ColorLinks::<SIDE>::vacuum();
        for i in 0..SIDE * SIDE {
            colour.one[i] = monomials[(next(&mut state) % 27) as usize];
            colour.two[i] = monomials[(next(&mut state) % 27) as usize];
            colour.three[i] = monomials[(next(&mut state) % 27) as usize];
        }
        Self {
            hyper,
            matter,
            moved: 0,
            weak,
            colour,
            running: true,
            sweeps: 0,
            seed,
            clock: 0.0,
            dirty: true,
        }
    }

    /// One local sweep of every field, in its own group.
    fn sweep(&mut self) {
        self.sweeps += 1;
        u1_relax(&mut self.hyper);
        self.moved += matter_sweep(&self.hyper, &mut self.matter);
        weak_relax(&mut self.weak);
        colour_relax(&mut self.colour);
        self.dirty = true;
    }
}

/// What a paint pass measured, for the status lines.
struct Stats {
    energy: i64,
    moved: u64,
    flux: i64,
    weak: i64,
    colour: i64,
}

/// Repaint the three field sheets and measure their actions.
fn paint(model: &Model, images: &mut Assets<Image>, sheets: &Sheets) -> Stats {
    // U(1): the charged scalar's phase sheet (0 and a half turn are the two
    // blanket colours; the gauge links carry the Gauss-solved flux).
    let mut phase = Vec::with_capacity(BLANKET * BLANKET);
    for y in 0..BLANKET {
        for x in 0..BLANKET {
            phase.push(model.matter.at(x, y) as f32 / 65536.0);
        }
    }
    if let Some(mut image) = images.get_mut(&sheets.hyper) {
        image.data = Some(sheet(&phase, BLANKET, BLANKET, 1));
    }
    // SU(2): the plaquette action 2 - tr in 0..4, one square a site.
    let mut weak = Vec::with_capacity(SIDE * SIDE);
    for y in 0..SIDE {
        for x in 0..SIDE {
            weak.push(weak_action_of(&weak_plaquette(&model.weak, x, y)) as f32 / 4.0);
        }
    }
    if let Some(mut image) = images.get_mut(&sheets.weak) {
        image.data = Some(sheet(&weak, SIDE, SIDE, BLOCK));
    }
    // SU(3): the mean of the two triangles' action in sixths, 0..9 each.
    let mut colour = Vec::with_capacity(SIDE * SIDE);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let up = triangle_action(&holonomy_up(&model.colour, x, y));
            let down = triangle_action(&holonomy_down(&model.colour, x, y));
            colour.push((up + down) as f32 / 18.0);
        }
    }
    if let Some(mut image) = images.get_mut(&sheets.colour) {
        image.data = Some(sheet(&colour, SIDE, SIDE, BLOCK));
    }
    Stats {
        energy: coupled_action(&model.hyper, &model.matter),
        moved: model.moved,
        flux: u1_action(&model.hyper),
        weak: weak_action(&model.weak),
        colour: colour_action(&model.colour),
    }
}

/// One multiplet row and its anomaly contribution, from the table's types.
fn row<P: Multiplet, H: Hand>(name: &'static str) -> (Row, Contribution) {
    (
        Row {
            name,
            colour: P::COLOR_DIMENSION,
            weak: P::ISOSPIN_DIMENSION,
            sixths: P::SIXTHS,
        },
        Contribution::of::<P, H>(),
    )
}

/// A charge held in sixths as reduced text: `4` -> `2/3`, `-6` -> `-1`, `0` -> `0`.
fn sixths(n: i64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let sign = if n < 0 { "-" } else { "" };
    let m = n.abs();
    let g = gcd(m, 6);
    let (num, den) = (m / g, 6 / g);
    if den == 1 {
        format!("{sign}{num}")
    } else {
        format!("{sign}{num}/{den}")
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// A signed integer with an explicit plus: `+2`, `-4`, `0`.
fn sgn(v: i64) -> String {
    if v > 0 {
        format!("+{v}")
    } else {
        v.to_string()
    }
}

/// A ledger row as one table line: rep, 6Y, dimension, the 6Q list.
fn matter_line(r: &Row, note: &str) -> String {
    let dim = r.colour * r.weak;
    let charges = if r.weak == 2 {
        format!("{}, {}", sixths(3 + r.sixths), sixths(-3 + r.sixths))
    } else {
        sixths(r.sixths)
    };
    format!(
        "{:<6}{:<8}{:>+4}{:>6}   {}{}",
        r.name,
        format!("{} × {}", r.colour, r.weak),
        r.sixths,
        dim,
        charges,
        note
    )
}

/// An anomaly row: the four coefficients side by side.
fn anomaly_line(name: &str, c: &Contribution) -> String {
    format!(
        "{:<6}{:>11}{:>12}{:>10}{:>10}",
        name,
        sgn(c.color),
        sgn(c.weak),
        sgn(c.cubic),
        sgn(c.gravitational)
    )
}

/// The static text blocks, built from the crate's own table.
struct LedgerText {
    matter: String,
    anomalies: String,
    gauge: String,
}

fn ledger() -> LedgerText {
    let rows: Ledger = vec![
        row::<QuarkDoublet, Left>("Q_L"),
        row::<UpSinglet, Right>("u_R"),
        row::<DownSinglet, Right>("d_R"),
        row::<LeptonDoublet, Left>("L_L"),
        row::<ElectronSinglet, Right>("e_R"),
    ];
    let higgs = Row {
        name: "H",
        colour: Higgs::COLOR_DIMENSION,
        weak: Higgs::ISOSPIN_DIMENSION,
        sixths: Higgs::SIXTHS,
    };

    let mut matter = format!(
        "{:<6}{:<8}{:>4}{:>6}   {}\n",
        "field", "rep", "6Y", "dim", "6Q = 6T3 + 6Y"
    );
    for (r, _) in &rows {
        matter.push_str(&matter_line(r, ""));
        matter.push('\n');
    }
    matter.push_str(&matter_line(&higgs, "   (scalar)"));

    let total = one_generation();
    let mut anomalies = format!(
        "{:<6}{:>11}{:>12}{:>10}{:>10}\n",
        "field", "SU3²·U1", "SU2²·U1", "U1³", "grav·U1"
    );
    for (r, c) in &rows {
        anomalies.push_str(&anomaly_line(r.name, c));
        anomalies.push('\n');
    }
    anomalies.push_str(&anomaly_line("total", &total));

    let gluons = Gluon::DIMENSION;
    let weak = WBoson::DIMENSION;
    let hyper = BBoson::DIMENSION;
    let bosons = gluons + weak + hyper;
    let weyl_gen = QuarkDoublet::DIMENSION
        + UpSinglet::DIMENSION
        + DownSinglet::DIMENSION
        + LeptonDoublet::DIMENSION
        + ElectronSinglet::DIMENSION;
    let gauge = format!(
        "SU(3) octet {gluons} + SU(2) triplet {weak} + U(1) singlet {hyper} = {bosons} bosons\n\
         the adjoints: 3²−1 + 2²−1 + 1 = {gluons} + {weak} + {hyper}\n\
         the products: 3×3bar = 8+1 · 2×2 = 3+1 · 3×3×3 holds a 1 (the baryon)\n\
         matter: {weyl_gen} Weyl fields a generation ({dims}) × 3 families = {total45}\n\
         not here: masses, mixings, Yukawa matrices — the exact gauge arithmetic only",
        dims = format!(
            "{}+{}+{}+{}+{}",
            QuarkDoublet::DIMENSION,
            UpSinglet::DIMENSION,
            DownSinglet::DIMENSION,
            LeptonDoublet::DIMENSION,
            ElectronSinglet::DIMENSION
        ),
        total45 = weyl_gen * 3,
    );

    LedgerText {
        matter,
        anomalies,
        gauge,
    }
}

/// A dynamic status line: `label` plus its [`Line`] marker.
fn status(
    font: &Handle<Font>,
    size: f32,
    color: Color,
    line: Line,
    s: &str,
) -> (Text, TextFont, TextColor, Line) {
    let (text, font, color) = label(font, size, color, s);
    (text, font, color, line)
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, assets: Res<AssetServer>) {
    let mono: Handle<Font> = assets.load(bevy::feathers::constants::fonts::MONO);
    let bold: Handle<Font> = assets.load(bevy::feathers::constants::fonts::BOLD);

    // The three sheets: `paint` fills them on the first tick.
    let hyper = images.add(new_image(
        BLANKET,
        BLANKET,
        vec![0u8; BLANKET * BLANKET * 4],
    ));
    let weak = images.add(new_image(PIXELS, PIXELS, vec![0u8; PIXELS * PIXELS * 4]));
    let colour = images.add(new_image(PIXELS, PIXELS, vec![0u8; PIXELS * PIXELS * 4]));
    commands.insert_resource(Sheets {
        hyper: hyper.clone(),
        weak: weak.clone(),
        colour: colour.clone(),
    });
    commands.insert_resource(Model::fresh(SEED));

    let ledger = ledger();

    commands.spawn(Camera2d);
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            padding: UiRect {
                left: px(14),
                right: px(14),
                top: px(12),
                bottom: px(32),
            },
            flex_direction: FlexDirection::Row,
            column_gap: px(10),
            ..default()
        })
        .with_children(|root| {
            // ---- the ledger ----
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                width: px(452),
                ..default()
            })
            .with_children(|col| {
                col.spawn(label(&bold, 17.0, INK, "the standard model"));
                col.spawn(label(
                    &mono,
                    10.0,
                    DIM,
                    "one generation, exact integers · three gauge fields live on their tori",
                ));
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(
                        &bold,
                        11.5,
                        TITLE,
                        "the matter · colour × weak rep, 6Y, dimension, 6Q = 6T3 + 6Y",
                    ));
                    c.spawn(label(&mono, 10.5, INK, &ledger.matter));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(
                        &bold,
                        11.5,
                        TITLE,
                        "the anomalies · one generation · every column cancels",
                    ));
                    c.spawn(label(&mono, 10.5, INK, &ledger.anomalies));
                });
                col.spawn(card_bg()).with_children(|c| {
                    c.spawn(label(&bold, 11.5, TITLE, "the gauge sector"));
                    c.spawn(label(&mono, 10.5, INK, &ledger.gauge));
                });
            });

            // ---- the live fields ----
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                ..default()
            })
            .with_children(|col| {
                col.spawn(label(
                    &bold,
                    12.0,
                    TITLE,
                    "the gauge fields · live · space pause · S sweep · R re-seed",
                ));
                col.spawn(status(&mono, 10.5, DIM, Line::Sweep, ""));

                let field = |col: &mut ChildSpawnerCommands,
                             handle: &Handle<Image>,
                             name: &str,
                             a: &str,
                             b: &str,
                             line: Line| {
                    col.spawn(card_bg()).with_children(|c| {
                        c.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(8),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(img(handle, 144.0, 144.0));
                            row.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: px(2),
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                ..default()
                            })
                            .with_children(|t| {
                                t.spawn(label(&bold, 11.5, TITLE, name));
                                t.spawn(label(&mono, 10.0, DIM, a));
                                t.spawn(label(&mono, 10.0, DIM, b));
                                t.spawn(status(&mono, 10.5, INK, line, ""));
                            });
                        });
                    });
                };

                field(
                    col,
                    &hyper,
                    "U(1)_Y · hypercharge · the 256² blanket torus",
                    "links in Z/65536 · Gauss solved for the blanket's ±1 charges",
                    "the charged scalar's phase θ: one greedy hop a sweep",
                    Line::Hyper,
                );
                field(
                    col,
                    &weak,
                    "SU(2)_L · weak isospin · 32² square torus",
                    "links in the 24 Hurwitz units of 2T = Q8 : Z/3",
                    "plaquette action 2 − tr in 0..4",
                    Line::Weak,
                );
                field(
                    col,
                    &colour,
                    "SU(3)_c · colour · 32² triangular torus",
                    "links in the 27 monomials (clock · shift)",
                    "6S = Σ (6 − 2 Re tr) in 0..9 a triangle, in sixths",
                    Line::Colour,
                );
            });
        });
}

/// Keys: space run/pause, S one sweep, R re-seed the random link fields.
fn keys(keys: Res<ButtonInput<KeyCode>>, mut model: ResMut<Model>) {
    if keys.just_pressed(KeyCode::Space) {
        model.running = !model.running;
        model.dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyS) {
        model.sweep();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let seed = model
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *model = Model::fresh(seed);
    }
}

/// Advance the clock (one sweep a `SWEEP_SECONDS`) and repaint when dirty.
fn tick(
    time: Res<Time>,
    mut model: ResMut<Model>,
    mut images: ResMut<Assets<Image>>,
    sheets: Res<Sheets>,
    mut lines: Query<(&Line, &mut Text)>,
) {
    if model.running {
        model.clock += time.delta_secs();
        while model.clock >= SWEEP_SECONDS {
            model.clock -= SWEEP_SECONDS;
            model.sweep();
        }
    }
    if !model.dirty {
        return;
    }
    model.dirty = false;
    let stats = paint(&model, &mut images, &sheets);
    for (line, mut text) in &mut lines {
        text.0 = match line {
            Line::Sweep => format!(
                "sweep {} · {} · period {:.2} s",
                model.sweeps,
                if model.running { "running" } else { "paused" },
                SWEEP_SECONDS
            ),
            Line::Hyper => format!(
                "Σ|Dθ| {} · moved {} · links Σ|φ| {}",
                stats.energy, stats.moved, stats.flux
            ),
            Line::Weak => format!(
                "Σ(2 − tr) {} of {} · 24 Hurwitz units",
                stats.weak,
                4 * SIDE * SIDE
            ),
            Line::Colour => format!("6S {} of {} · 27 monomials", stats.colour, 18 * SIDE * SIDE),
        };
    }
}

fn shot_path() -> Option<String> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    arguments
        .iter()
        .position(|argument| argument == "--screenshot")
        .and_then(|index| arguments.get(index + 1))
        .cloned()
}

/// Where a `--screenshot` run writes its frame.
#[derive(Resource)]
struct Shot {
    path: String,
    frames: u32,
}

fn take_shot(mut shot: ResMut<Shot>, mut commands: Commands) {
    shot.frames += 1;
    // A few sweeps in (90 frames at ~60 fps is ~5 sweeps), then frame and exit.
    if shot.frames == 90 {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(shot.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}

/// The Standard Model scene.
pub struct StandardScene;

impl Plugin for StandardScene {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Scene::Standard), setup)
            .add_systems(
                Update,
                (keys, tick).chain().run_if(in_state(Scene::Standard)),
            );
        if let Some(path) = shot_path() {
            app.insert_resource(Shot { path, frames: 0 })
                .add_systems(Update, take_shot.run_if(in_state(Scene::Standard)));
        }
    }
}

// The table's arithmetic is checked by `maph::standard_model`'s own claims;
// the scene's ledger reads it, and these two names keep the imports honest.
const _: () = assert!(Su3::GENERATORS == 8);
const _: () = assert!(Su2::GENERATORS == 3);
