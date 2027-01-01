//! The cyclotomic music bench: a sheet that turns into rule 110 and plays
//! itself.
//!
//! Left: the exact readout (`Z[ζ₁₂]` DFT, energies in `Z[√3]`, interval vector
//! and `X(1)`), plus the controls. Right: the circle of fifths, the sheet →
//! automaton roll, and the energy spectrum. The warm written columns are a
//! melody ending in a 12-bit seed chord; rule 110 (the Bell machine's own
//! lane rule) grows the cool half; every column is audio.
//!
//! Keys: `space` play/pause, `N` step, `R` rewind, `C` cycle rule 110/90,
//! `M` sheet-only/sheet+CA, `[`/`]` tempo, `←`/`→` scrub. Click a written
//! cell to toggle a note; the last written column is the CA seed.
//!
//! `--scene music`; scene-only flags `--music-step N`, `--music-paused`,
//! `--music-silent`, `--music-rule 90`, `--music-bpm 96`,
//! `--music-profile`.

mod audio;
mod draw;
mod score;

use bevy::asset::Asset;
use bevy::feathers::constants::fonts;
use bevy::picking::events::PointerClick;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::view::Tonemapping;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};

use crate::palette::{DIM, EDGE, INK, TITLE, label, new_image};
use crate::scene::Scene;
use crate::shot;

use score::{
    Analysis, CaRule, DEFAULT_SHEET, N, SHEET_STEPS, STEPS, build_frames, fmt_energy, names,
    next_step, prev_step, step_sound, total_steps,
};

/// The bench's background material.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct MusicBackdrop {
    /// `(beats per second, playing, unused, unused)`; time comes from
    /// Bevy's `globals`, so this only changes with tempo or play state.
    #[uniform(0)]
    params: Vec4,
}

impl Material2d for MusicBackdrop {
    fn fragment_shader() -> ShaderRef {
        "music.wesl".into()
    }
}

/// The scene plugin; registered as the tenth scene in `shell::main`.
pub struct MusicScene;

impl Plugin for MusicScene {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<MusicBackdrop>::default())
            .register_type::<RollCanvas>()
            .add_systems(OnEnter(Scene::Music), setup)
            .add_systems(OnExit(Scene::Music), teardown)
            .add_systems(
                Update,
                (keys, tick, paint, animate)
                    .chain()
                    .run_if(in_state(Scene::Music)),
            );
        shot::install(app, Scene::Music, 20);
    }
}

/// The image handles the painter fills.
#[derive(Resource)]
struct Canvases {
    wheel: Handle<Image>,
    roll: Handle<Image>,
    spectrum: Handle<Image>,
}

/// The roll image; clicks on it toggle written notes.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct RollCanvas;

/// A dynamic text line in the left column.
#[derive(Component, Clone, Copy)]
enum Readout {
    State,
    Position,
    Chord,
    Interval,
    Energy,
    Exact,
    Audio,
    Perf,
}

/// The moving playhead overlays on the roll.
#[derive(Component)]
struct PlayheadLine;

/// The soft band that travels with the playhead.
#[derive(Component)]
struct PlayheadBand;

/// The whole bench, alive only while the scene is on screen. Dropping it closes
/// the audio device.
#[derive(Resource)]
struct Bench {
    sheet: [u16; SHEET_STEPS],
    frames: [u16; STEPS],
    step: usize,
    playing: bool,
    ca_play: bool,
    rule: CaRule,
    bpm: f32,
    timer: f32,
    dirty: bool,
    flash: f32,
    fps: f32,
    paint_ms: f32,
    profile: bool,
    audio: audio::Audio,
}

impl Bench {
    fn enter(
        silent: bool,
        playing: bool,
        step: usize,
        rule: CaRule,
        bpm: f32,
        profile: bool,
    ) -> Self {
        let audio = if silent {
            audio::Audio::silent()
        } else {
            audio::Audio::start()
        };
        let frames = build_frames(&DEFAULT_SHEET, rule);
        let total = total_steps(true);
        let mut bench = Self {
            sheet: DEFAULT_SHEET,
            frames,
            step: step.min(total - 1),
            playing,
            ca_play: true,
            rule,
            bpm,
            timer: 0.0,
            dirty: true,
            flash: 0.0,
            fps: 60.0,
            paint_ms: 0.0,
            profile,
            audio,
        };
        if playing {
            bench.play_current();
        }
        bench
    }

    fn rebuild_ca(&mut self) {
        self.frames = build_frames(&self.sheet, self.rule);
    }

    /// Toggle one written cell and rebuild the automaton from the edited
    /// sheet. Returns false for a click outside the edited half.
    fn toggle_cell(&mut self, col: usize, pc: usize) -> bool {
        if col >= SHEET_STEPS || pc >= N {
            return false;
        }
        self.sheet[col] ^= 1 << pc;
        self.rebuild_ca();
        self.step = self.step.min(total_steps(self.ca_play) - 1);
        self.timer = 0.0;
        self.dirty = true;
        true
    }

    fn play_current(&mut self) {
        self.step = self.step.min(total_steps(self.ca_play) - 1);
        let sound = step_sound(&self.frames, self.step, self.ca_play);
        self.audio.play(&sound, 60.0 / self.bpm);
        self.flash = 1.0;
        self.dirty = true;
    }

    fn go_to(&mut self, step: usize) {
        self.step = step.min(total_steps(self.ca_play) - 1);
        self.timer = 0.0;
        self.play_current();
    }

    fn next(&mut self) {
        self.go_to(next_step(self.step, self.ca_play));
    }

    fn prev(&mut self) {
        self.go_to(prev_step(self.step, self.ca_play));
    }

    fn reset(&mut self) {
        self.frames = build_frames(&self.sheet, self.rule);
        self.step = 0;
        self.timer = 0.0;
        if self.playing {
            self.play_current();
        } else {
            self.dirty = true;
        }
    }
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MusicBackdrop>>,
    assets: Res<AssetServer>,
) {
    let mono: Handle<Font> = assets.load(fonts::MONO);
    let bold: Handle<Font> = assets.load(fonts::BOLD);
    let regular: Handle<Font> = assets.load(fonts::REGULAR);

    // The three canvases; `paint` fills them on the first tick.
    let wheel = images.add(new_image(
        draw::WHEEL_W,
        draw::WHEEL_H,
        vec![0u8; draw::WHEEL_W * draw::WHEEL_H * 4],
    ));
    let roll = images.add(new_image(
        draw::ROLL_W,
        draw::ROLL_H,
        vec![0u8; draw::ROLL_W * draw::ROLL_H * 4],
    ));
    let spectrum = images.add(new_image(
        draw::SPEC_W,
        draw::SPEC_H,
        vec![0u8; draw::SPEC_W * draw::SPEC_H * 4],
    ));
    commands.insert_resource(Canvases {
        wheel: wheel.clone(),
        roll: roll.clone(),
        spectrum: spectrum.clone(),
    });

    // Command-line flags. A `--screenshot` run is silent and paused by default so
    // the captured frame is deterministic.
    let screenshot = shot::path().is_some();
    let silent = screenshot || has_flag("--music-silent");
    let paused = screenshot || has_flag("--music-paused");
    let rule = match shot::flag("--music-rule").as_deref() {
        Some("90") => CaRule::Rule90,
        _ => CaRule::Rule110,
    };
    let default_step = if screenshot { SHEET_STEPS } else { 0 };
    let step = shot::flag("--music-step")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(default_step);
    let bpm = shot::flag("--music-bpm")
        .and_then(|s| s.parse::<f32>().ok())
        .unwrap_or(92.0)
        .clamp(60.0, 180.0);
    let profile = has_flag("--music-profile");
    let bench = Bench::enter(silent, !paused, step, rule, bpm, profile);
    info!(
        "music bench: {} · audio {}",
        if paused { "paused" } else { "playing" },
        if bench.audio.available() {
            "device on"
        } else {
            "silent"
        }
    );
    commands.insert_resource(bench);

    // The backdrop: one fullscreen quad on a 2D camera, under the UI.
    commands.spawn((Camera2d, Tonemapping::Linear));
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(2048.0, 2048.0))),
        MeshMaterial2d(materials.add(MusicBackdrop {
            params: Vec4::new(bpm / 60.0, if paused { 0.0 } else { 1.0 }, 0.0, 0.0),
        })),
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            padding: UiRect {
                left: px(16),
                right: px(16),
                top: px(12),
                bottom: px(30),
            },
            flex_direction: FlexDirection::Row,
            column_gap: px(12),
            ..default()
        })
        .with_children(|root| {
            // ---- left: the words and the exact readout ----
            root.spawn(Node {
                width: px(312),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..default()
            })
            .with_children(|col| {
                col.spawn(label(&bold, 20.0, TITLE, "cyclotomic music bench"));
                col.spawn(label(
                    &mono,
                    10.0,
                    DIM,
                    "maph / music · sheet → rule 110 → μ₁₂",
                ));
                col.spawn((
                    Node {
                        max_width: px(296),
                        ..default()
                    },
                    label(
                        &regular,
                        11.5,
                        INK,
                        "A written melody fills the warm half. Its last column is a \
                         12-bit seed; rule 110 grows the cool half in Z[ζ₁₂], and every \
                         column plays itself. Click a written note to edit the melody, \
                         or a seed-column note to rewrite the automaton.",
                    ),
                ));
                col.spawn(card(312.0, 10.0)).with_children(|card| {
                    card.spawn(label(&mono, 10.0, DIM, "controls"));
                    card.spawn(label(
                        &mono,
                        10.0,
                        INK,
                        "SPACE  play / pause\n\
                         N      step one column\n\
                         R      rewind to the sheet\n\
                         C      rule 110 ↔ 90\n\
                         M      sheet only ↔ sheet + CA\n\
                         [ ]    tempo down / up\n\
                         ← →    scrub one column\n\
                         click  toggle a written note",
                    ));
                });
                col.spawn(card(312.0, 10.0)).with_children(|card| {
                    card.spawn(label(&mono, 10.0, DIM, "now playing"));
                    card.spawn((label(&mono, 11.0, TITLE, "—"), Readout::State));
                    card.spawn((label(&mono, 10.0, INK, "—"), Readout::Position));
                    card.spawn((label(&mono, 10.0, INK, "—"), Readout::Chord));
                    card.spawn((label(&mono, 10.0, INK, "—"), Readout::Interval));
                    card.spawn((label(&mono, 10.0, INK, "—"), Readout::Energy));
                    card.spawn((label(&mono, 9.0, INK, "—"), Readout::Exact));
                    card.spawn((label(&mono, 9.5, DIM, "—"), Readout::Audio));
                    card.spawn((label(&mono, 9.5, DIM, "—"), Readout::Perf));
                });
                col.spawn(label(
                    &mono,
                    9.0,
                    DIM,
                    "display exact in Z[ζ₁₂] · audio = real 2^(k/12)",
                ));
            });

            // ---- right: wheel, roll, spectrum ----
            root.spawn(Node {
                width: px(660),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..default()
            })
            .with_children(|col| {
                col.spawn(card(660.0, 8.0)).with_children(|card| {
                    card.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "circle of fifths · μ₁₂ · active notes glow",
                    ));
                    card.spawn((
                        ImageNode::new(wheel.clone()),
                        Node {
                            width: px(draw::WHEEL_W as f32),
                            height: px(draw::WHEEL_H as f32),
                            ..default()
                        },
                    ));
                });
                col.spawn(card(660.0, 8.0)).with_children(|card| {
                    card.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "sheet → cellular automaton · click the warm half to edit",
                    ));
                    card.spawn(Node {
                        width: px(draw::ROLL_W as f32),
                        height: px(draw::ROLL_H as f32),
                        ..default()
                    })
                    .with_children(|frame| {
                        frame
                            .spawn((
                                ImageNode::new(roll.clone()),
                                Node {
                                    width: px(draw::ROLL_W as f32),
                                    height: px(draw::ROLL_H as f32),
                                    ..default()
                                },
                                RollCanvas,
                                Pickable::default(),
                            ))
                            .observe(click_roll);
                        frame.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(draw::roll_column_left(0)),
                                top: px(draw::roll_grid_top() - 4.0),
                                width: px(draw::roll_column_width()),
                                height: px(draw::roll_grid_height() + 8.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 0.98, 0.9, 0.065)),
                            PlayheadBand,
                            Pickable::IGNORE,
                        ));
                        frame.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(draw::roll_column_left(0) - 1.0),
                                top: px(draw::roll_grid_top() - 6.0),
                                width: px(2.0),
                                height: px(draw::roll_grid_height() + 10.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.96, 0.82)),
                            PlayheadLine,
                            Pickable::IGNORE,
                        ));
                    });
                });
                col.spawn(card(660.0, 8.0)).with_children(|card| {
                    card.spawn(label(
                        &mono,
                        10.0,
                        DIM,
                        "DFT energy · E(k) = |X(k)|² in Z[√3] · species-coloured",
                    ));
                    card.spawn((
                        ImageNode::new(spectrum.clone()),
                        Node {
                            width: px(draw::SPEC_W as f32),
                            height: px(draw::SPEC_H as f32),
                            ..default()
                        },
                    ));
                });
            });
        });
}

fn teardown(mut commands: Commands) {
    commands.remove_resource::<Bench>();
    commands.remove_resource::<Canvases>();
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut bench: ResMut<Bench>) {
    if keys.just_pressed(KeyCode::Space) {
        bench.playing = !bench.playing;
        bench.timer = 0.0;
        if bench.playing {
            bench.play_current();
        } else {
            bench.dirty = true;
        }
    }
    if keys.just_pressed(KeyCode::KeyN) {
        bench.playing = false;
        bench.next();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        bench.reset();
    }
    if keys.just_pressed(KeyCode::KeyC) {
        bench.rule = bench.rule.next();
        bench.rebuild_ca();
        bench.step = bench.step.min(total_steps(bench.ca_play) - 1);
        bench.dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        bench.ca_play = !bench.ca_play;
        bench.step = bench.step.min(total_steps(bench.ca_play) - 1);
        bench.timer = 0.0;
        if bench.playing {
            bench.play_current();
        } else {
            bench.dirty = true;
        }
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        bench.bpm = (bench.bpm - 6.0).clamp(60.0, 180.0);
        bench.dirty = true;
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        bench.bpm = (bench.bpm + 6.0).clamp(60.0, 180.0);
        bench.dirty = true;
    }
    if keys.just_pressed(KeyCode::ArrowLeft) {
        bench.playing = false;
        bench.prev();
    }
    if keys.just_pressed(KeyCode::ArrowRight) {
        bench.playing = false;
        bench.next();
    }
}

/// A click on the roll image: the picking backend's `HitData.position` is
/// normalized to the node with `(-0.5, -0.5)` at the top-left, so this works
/// identically when the window manager mirrors the pointer into the app's
/// sub-viewport and when the scene runs alone.
fn click_roll(mut click: On<PointerClick>, mut bench: ResMut<Bench>) {
    if click.button != PointerButton::Primary {
        return;
    }
    let Some(hit) = click.hit.position else {
        return;
    };
    let Some((col, pc)) = draw::roll_cell_from_cursor([hit.x, hit.y]) else {
        return;
    };
    if bench.toggle_cell(col, pc) && !bench.playing {
        bench.play_current();
    }
    click.propagate(false);
}

fn tick(time: Res<Time>, mut bench: ResMut<Bench>) {
    let dt = time.delta_secs();
    if dt > 0.0 {
        bench.fps += (1.0 / dt - bench.fps) * 0.06;
    }
    bench.flash = (bench.flash - dt * 4.5).max(0.0);
    if !bench.playing {
        return;
    }
    bench.timer += dt;
    let step_seconds = 60.0 / bench.bpm;
    if bench.timer >= step_seconds {
        bench.timer -= step_seconds;
        let next = next_step(bench.step, bench.ca_play);
        bench.step = next;
        bench.play_current();
    }
}

fn fmt_iv(iv: &[usize; 6]) -> String {
    format!(
        "[{}, {}, {}, {}, {}, {}]",
        iv[0], iv[1], iv[2], iv[3], iv[4], iv[5]
    )
}

fn fmt_range(energies: &[(i64, i64); N], from: usize, to: usize) -> String {
    energies[from..to]
        .iter()
        .map(|&e| fmt_energy(e))
        .collect::<Vec<_>>()
        .join(", ")
}

fn paint(
    mut images: ResMut<Assets<Image>>,
    canvases: Res<Canvases>,
    mut bench: ResMut<Bench>,
    mut readouts: Query<(&Readout, &mut Text)>,
) {
    if !bench.dirty {
        return;
    }
    let started = Stopwatch::new();
    bench.dirty = false;

    let current = bench.frames[bench.step];
    let previous = if bench.step > 0 {
        bench.frames[bench.step - 1]
    } else {
        0
    };
    let evolved = bench.step >= SHEET_STEPS;
    let born = if evolved {
        current & !previous
    } else {
        current
    };
    let analysis: Analysis = score::analyze(current);

    let t_wheel = Stopwatch::new();
    let wheel = draw::draw_wheel(current, born, evolved);
    let wheel_ms = t_wheel.ms();
    if let Some(mut image) = images.get_mut(&canvases.wheel) {
        image.data = Some(wheel.into_rgba());
    }
    let t_roll = Stopwatch::new();
    let roll = draw::draw_roll(&bench.frames, bench.step, bench.ca_play, bench.rule);
    let roll_ms = t_roll.ms();
    if let Some(mut image) = images.get_mut(&canvases.roll) {
        image.data = Some(roll.into_rgba());
    }
    let t_spec = Stopwatch::new();
    let spectrum = draw::draw_spectrum(&analysis, evolved);
    let spec_ms = t_spec.ms();
    if let Some(mut image) = images.get_mut(&canvases.spectrum) {
        image.data = Some(spectrum.into_rgba());
    }
    let paint_ms = started.ms();
    bench.paint_ms = paint_ms;

    let total = total_steps(bench.ca_play);
    let source = if bench.step < SHEET_STEPS {
        if bench.step == SHEET_STEPS - 1 {
            "seed chord".to_string()
        } else {
            "written score".to_string()
        }
    } else {
        format!("CA generation {}", bench.step - SHEET_STEPS + 1)
    };
    let audio = if bench.audio.available() {
        "audio · device on · real 2^(k/12)"
    } else {
        "audio · silent (no device, or screenshot run)"
    };
    for (readout, mut text) in &mut readouts {
        **text = match readout {
            Readout::State => format!(
                "{} · {:.0} bpm · rule {}",
                if bench.playing { "playing" } else { "paused" },
                bench.bpm,
                bench.rule.label()
            ),
            Readout::Position => format!("step {:02}/{:02} · {}", bench.step + 1, total, source),
            Readout::Chord => format!("chord · {}", names(current)),
            Readout::Interval => format!(
                "IV {} · X(1) {}",
                fmt_iv(&analysis.interval_vector),
                if analysis.root_sum_zero {
                    "= 0 (symmetric)"
                } else {
                    "≠ 0"
                }
            ),
            Readout::Energy => format!("E(1) = |X(1)|² = {}", fmt_energy(analysis.energies[1])),
            Readout::Exact => format!(
                "E[0..5]  = {}\nE[6..11] = {}",
                fmt_range(&analysis.energies, 0, 6),
                fmt_range(&analysis.energies, 6, N)
            ),
            Readout::Audio => audio.to_string(),
            Readout::Perf => format!("{:.0} fps · paint {:.1} ms", bench.fps, bench.paint_ms),
        };
    }
    if bench.profile {
        info!(
            "music bench: step {} painted in {:.2} ms (wheel {:.2}, roll {:.2}, spectrum {:.2})",
            bench.step + 1,
            paint_ms,
            wheel_ms,
            roll_ms,
            spec_ms
        );
    }
}

fn animate(
    time: Res<Time>,
    bench: Res<Bench>,
    materials: Query<&MeshMaterial2d<MusicBackdrop>>,
    mut assets: ResMut<Assets<MusicBackdrop>>,
    mut playheads: Query<(
        &mut Node,
        &mut BackgroundColor,
        Option<&PlayheadLine>,
        Option<&PlayheadBand>,
    )>,
    mut frames: Local<u32>,
    mut seconds: Local<f64>,
) {
    // The playhead is a UI overlay, so it travels smoothly at frame rate while
    // the canvases only repaint once per column.
    let step_seconds = 60.0 / bench.bpm;
    let progress = if bench.playing {
        (bench.timer / step_seconds).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let x = draw::roll_column_left(bench.step) + progress * draw::roll_column_width();
    let evolved = bench.step >= SHEET_STEPS;
    for (mut node, mut background, line, band) in &mut playheads {
        if line.is_some() {
            node.left = px(x - 1.0);
            background.0 = if evolved {
                Color::srgba(0.84, 1.0, 1.0, 0.72 + 0.28 * bench.flash)
            } else {
                Color::srgba(1.0, 0.96, 0.82, 0.72 + 0.28 * bench.flash)
            };
        }
        if band.is_some() {
            node.left = px(x - draw::roll_column_width() * 0.5);
            background.0 = if evolved {
                Color::srgba(0.55, 0.95, 1.0, 0.035 + 0.055 * bench.flash)
            } else {
                Color::srgba(1.0, 0.94, 0.78, 0.035 + 0.055 * bench.flash)
            };
        }
    }

    *frames += 1;
    *seconds += time.delta_secs() as f64;
    if *frames >= 120 && bench.profile {
        info!(
            "music bench: {} frames in {:.2} s = {:.1} fps",
            *frames,
            *seconds,
            *frames as f64 / *seconds
        );
        *frames = 0;
        *seconds = 0.0;
    }
    let want = Vec4::new(
        bench.bpm / 60.0,
        if bench.playing { 1.0 } else { 0.0 },
        0.0,
        0.0,
    );
    for material in &materials {
        if let Some(mut material) = assets.get_mut(&material.0)
            && material.params != want
        {
            material.params = want;
        }
    }
}

/// A card: a translucent indigo pane with the workbench's one-pixel edge.
fn card(width: f32, padding: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            flex_direction: FlexDirection::Column,
            row_gap: px(4),
            padding: UiRect::all(px(padding)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.040, 0.034, 0.095, 0.84)),
        BorderColor::all(EDGE),
    )
}

/// Does the process carry a bare boolean flag? (The valued flags use
/// [`shot::flag`]; a bare flag at the end of argv has no value to read.)
fn has_flag(name: &str) -> bool {
    if cfg!(target_arch = "wasm32") {
        return false;
    }
    std::env::args().skip(1).any(|argument| argument == name)
}

/// A tiny cross-platform timer for the paint readout. The browser build has
/// no direct `std::time::Instant::now`, and the bench does not need a clock
/// there; it reports 0 ms instead of panicking.
struct Stopwatch {
    #[cfg(not(target_arch = "wasm32"))]
    start: std::time::Instant,
}

impl Stopwatch {
    fn new() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            start: std::time::Instant::now(),
        }
    }

    fn ms(&self) -> f32 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.start.elapsed().as_secs_f32() * 1000.0
        }
        #[cfg(target_arch = "wasm32")]
        {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::score::SEED_MAJOR;

    #[test]
    fn toggling_a_written_cell_rebuilds_the_ca() {
        let mut bench = Bench::enter(true, false, 0, CaRule::Rule110, 92.0, false);
        let before = bench.frames[12];
        assert_eq!(bench.sheet[SHEET_STEPS - 1], SEED_MAJOR);
        // The seed column is the CA's initial condition.
        assert!(bench.toggle_cell(SHEET_STEPS - 1, 0));
        assert_ne!(
            bench.frames[12], before,
            "the CA is seeded from the seed column"
        );
        assert!(bench.toggle_cell(SHEET_STEPS - 1, 0));
        assert_eq!(bench.frames[12], before);
        // A melody edit leaves the automaton alone; it changes the warm half.
        assert_eq!(bench.sheet[0], 1 << 4);
        assert!(bench.toggle_cell(0, 4));
        assert_eq!(bench.sheet[0], 0);
        assert_eq!(bench.frames[12], before);
        // The generated half is not editable.
        assert!(!bench.toggle_cell(SHEET_STEPS, 0));
    }

    #[test]
    fn the_mode_switch_keeps_the_step_inside_the_playable_roll() {
        let mut bench = Bench::enter(true, false, 20, CaRule::Rule110, 92.0, false);
        assert_eq!(bench.step, 20);
        bench.ca_play = false;
        bench.step = bench.step.min(total_steps(bench.ca_play) - 1);
        assert_eq!(bench.step, SHEET_STEPS - 1);
    }
}
