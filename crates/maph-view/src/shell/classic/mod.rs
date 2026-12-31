//! Back to Classic: the workbench's interface in the design of the Figma
//! community kit *Back to Classic Figma*, built as real Bevy UI out of the
//! widget kit (`classic/kit.rs`).
//!
//! Nothing on screen is a screenshot: the windows, menu bar, tabs, fields,
//! rows and buttons are Bevy nodes and real text, the three stretchy shapes
//! come from the SDF skin sheet (`assets/skin/shell.svg`), and every control
//! is pickable. The layer list is the workbench's nine scenes: click a row to
//! select it, double-click (or LOGIN, or Enter) to open it, QUIT to leave.
//! Press `V` to flip between this toolkit view and the Figma export the kit
//! was drawn from (`classic/svg.rs`, drawn by Vello).
//!
//! The window takes the kit's own frame size (1292×820) while this scene is
//! active and is restored to the workbench square on the way out.

use bevy::input_focus::tab_navigation::TabGroup;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::{Activate, ScrollArea};
use bevy::window::PrimaryWindow;
use bevy_vello::prelude::{UiVelloSvg, VelloSvg, VelloView};

use crate::palette;
use crate::scene::Scene;

pub mod kit;
pub mod svg;

use kit::{Kit, Row as KitRow, TEXT};

/// The exported Figma frame, compiled in for the `V` source view.
const SOURCE: &str = include_str!("../../../assets/classic/main_window.svg");

/// The kit's frame size in logical pixels.
const WIDTH: f32 = 1292.0;
const HEIGHT: f32 = 820.0;

/// The workbench's window size; restored when another scene opens.
const WORKBENCH: (f32, f32) = (1024.0, 1024.0);

/// The workbench's own void (main.rs's initial `ClearColor`), restored on exit.
const VOID: Color = Color::srgb(0.018, 0.020, 0.026);

/// The last scene that was not this one: entering Back to Classic selects it.
#[derive(Resource)]
struct LastScene(Scene);

impl Default for LastScene {
    fn default() -> Self {
        Self(Scene::Donut)
    }
}

/// The scene the layer list has selected (the login card's `Name` field).
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
struct Choice(Option<Scene>);

/// Showing the Figma export itself (Vello) instead of the kit-built UI.
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
struct SourceView(bool);

/// A layer-list row that opens one workbench scene.
#[derive(Component, Clone, Copy, Reflect)]
#[reflect(Component)]
struct SceneRow(Scene);

/// The login card's editable name field (a real `TextInput`).
#[derive(Component, Reflect)]
#[reflect(Component)]
struct NameField;

/// The login card's scene field text.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct ChoiceTitle;

/// The inspector's selected-scene line.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct InspectChoice;

/// The inspector's current-scene line.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct InspectNow;

/// The kit-built desktop root (hidden while the source view is up).
#[derive(Component, Reflect)]
#[reflect(Component)]
struct KitUi;

/// The Vello source view node.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct SourceUi;

/// The login card's two buttons.
#[derive(Component, Clone, Copy, Reflect)]
#[reflect(Component)]
enum CardButton {
    Login,
    Quit,
}

/// One action on the classic interface. Every input becomes one of these:
/// pointer observers, keyboard shortcuts, the editable `Name:` field and
/// bevy-mcp/BRP all push into [`ClassicActs`]; [`apply_acts`] is the single
/// place that mutates the launcher state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
pub enum Act {
    /// Select a scene in the Layers list (`Name:` field + inspector follow).
    Select(Scene),
    /// Open a scene now.
    Open(Scene),
    /// LOGIN: open the selected scene.
    Login,
    /// QUIT: leave the app.
    Quit,
    /// `V`: flip between the kit UI and the Figma export.
    ToggleSource,
}

/// The action queue. Widget observers and the keyboard push here; BRP can
/// push too — `world_insert_resources` `maph_shell::classic::ClassicActs`
/// with `{"queue": ["Login"]}` or `{"queue": [{"Select": "Nca"}]}` — and
/// [`apply_acts`] applies it exactly as a click would. Drained every frame.
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct ClassicActs {
    pub queue: Vec<Act>,
}

pub struct ClassicPlugin;

impl Plugin for ClassicPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(kit::KitPlugin)
            .init_resource::<LastScene>()
            .init_resource::<Choice>()
            .init_resource::<SourceView>()
            .init_resource::<ClassicActs>()
            .add_systems(OnEnter(Scene::Classic), (enter, seed, setup).chain())
            .add_systems(OnExit(Scene::Classic), leave)
            .add_systems(Update, remember)
            .add_systems(
                Update,
                (keyboard_acts, read_name, apply_acts, sync_name, sync_choice)
                    .chain()
                    .run_if(in_state(Scene::Classic)),
            );
        crate::shot::install(app, Scene::Classic, 90);
    }
}

fn enter(
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut clear: ResMut<ClearColor>,
) {
    // The kit's frame is 1292×820; the workbench gets its square back on exit.
    if let Ok(mut window) = windows.single_mut() {
        window.resolution.set(WIDTH, HEIGHT);
    }
    // The desktop behind everything: the kit's lavender.
    clear.0 = kit::DESKTOP;
}

fn leave(mut windows: Query<&mut Window, With<PrimaryWindow>>, mut clear: ResMut<ClearColor>) {
    if let Ok(mut window) = windows.single_mut() {
        window.resolution.set(WORKBENCH.0, WORKBENCH.1);
    }
    clear.0 = VOID;
}

fn seed(last: Res<LastScene>, mut choice: ResMut<Choice>) {
    choice.0 = Some(last.0);
}

fn setup(
    mut commands: Commands,
    kit: Res<Kit>,
    mut sheets: ResMut<Assets<VelloSvg>>,
    mut source: ResMut<SourceView>,
) {
    *source = SourceView(false);
    let export = svg::build(SOURCE).unwrap_or_else(|error| panic!("classic source: {error}"));
    let sheet = sheets.add(export);

    // Vello draws through the scene's camera; it is the scene's only camera.
    commands.spawn((Camera2d, VelloView));

    // The Figma export itself, drawn by Vello: hidden until `V` flips to it.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(WIDTH),
            height: px(HEIGHT),
            ..default()
        },
        UiVelloSvg(sheet),
        Visibility::Hidden,
        SourceUi,
    ));

    let mut rows: Vec<(Entity, Scene)> = Vec::new();
    let mut name_field = Entity::PLACEHOLDER;
    let mut choice_title = Entity::PLACEHOLDER;
    let mut inspect_choice = Entity::PLACEHOLDER;
    let mut inspect_now = Entity::PLACEHOLDER;
    let mut quit_button = Entity::PLACEHOLDER;
    let mut login_button = Entity::PLACEHOLDER;

    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: px(WIDTH),
                height: px(HEIGHT),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            KitUi,
            TabGroup::new(0),
            Name::new("classic desktop"),
        ))
        .id();

    commands.entity(root).with_children(|ui| {
        // The classic Mac menu bar.
        ui.spawn((
            Node {
                width: percent(100),
                height: px(19.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(14),
                padding: UiRect::horizontal(px(10)),
                border: UiRect::bottom(px(1)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(kit::WHITE),
            BorderColor::all(kit::INK),
        ))
        .with_children(|bar| {
            bar.spawn(palette::label(&kit.bold, 12.0, kit::INK, "maph"));
            for item in ["File", "Edit", "View", "Scenes", "Window"] {
                bar.spawn(palette::label(&kit.mono, TEXT, kit::INK, item));
            }
        });

        // The desk: left sidebar, centre canvas, right inspector.
        ui.spawn(Node {
            flex_direction: FlexDirection::Row,
            width: percent(100),
            flex_grow: 1.0,
            column_gap: px(2),
            padding: UiRect::all(px(1)),
            ..default()
        })
        .with_children(|desk| {
            // LEFT: the kit's Figma sidebar (tabs + menu list) over the
            // Layers window that lists the workbench's scenes.
            desk.spawn(Node {
                flex_direction: FlexDirection::Column,
                width: px(277.0),
                row_gap: px(2),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|left| {
                kit::window(left, &kit, "Figma", (275.0, 169.0), |w| {
                    let _ = kit::tabs(w, &kit, &["Layers", "Assets", "Pages"], 0);
                    let _ = kit::panel(w, |p| {
                        for item in ["File", "Text", "Object", "Vector", "Effects", "Settings"] {
                            let _ = kit::text(p, &kit, item);
                        }
                    });
                });
                kit::window(left, &kit, "Layers", (275.0, 628.0), |w| {
                    w.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            width: percent(100),
                            flex_grow: 1.0,
                            padding: UiRect::top(px(2)),
                            overflow: Overflow::scroll_y(),
                            flex_shrink: 1.0,
                            min_height: px(0.0),
                            ..default()
                        },
                        BackgroundColor(kit::PAPER),
                        ScrollArea,
                    ))
                    .with_children(|list| {
                        for (index, scene) in Scene::ALL.into_iter().enumerate() {
                            let label = format!("# {} {}", index + 1, scene.name());
                            let id = kit::row(list, &kit, &label);
                            rows.push((id, scene));
                        }
                    });
                });
            });

            // CENTRE: the canvas strip and the login card.
            desk.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                min_width: px(0),
                ..default()
            })
            .with_children(|center| {
                center
                    .spawn((
                        Node {
                            width: percent(100),
                            height: px(19.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::bottom(px(1)),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(kit::FACE),
                        BorderColor::all(kit::INK),
                    ))
                    .with_children(|strip| {
                        strip.spawn(palette::label(
                            &kit.bold,
                            11.5,
                            kit::INK,
                            "Back to Classic on maph",
                        ));
                    });
                center
                    .spawn((
                        Node {
                            flex_grow: 1.0,
                            width: percent(100),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(kit::WHITE),
                    ))
                    .with_children(|canvas| {
                        canvas
                            .spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    width: px(363.0),
                                    height: px(266.0),
                                    border: UiRect::all(px(1)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    padding: UiRect::axes(px(12), px(8)),
                                    row_gap: px(6),
                                    ..default()
                                },
                                BackgroundColor(kit::WHITE),
                                BorderColor::all(kit::INK),
                            ))
                            .with_children(|card| {
                                let _ = kit::title_text(card, &kit, "maph", 50.0, kit::NAVY);
                                card.spawn(palette::label(
                                    &kit.mono,
                                    TEXT,
                                    kit::INK,
                                    "the workbench of exact mathematics.",
                                ));
                                for (label, editable) in [("Name:", true), ("Scene:", false)] {
                                    card.spawn(Node {
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(6),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|line| {
                                        let _ =
                                            line.spawn(palette::label(&kit.mono, TEXT, kit::INK, label));
                                        if editable {
                                            name_field =
                                                kit::text_input(line, &kit, "", (163.0, 21.0));
                                        } else {
                                            let (_, text) =
                                                kit::field(line, &kit, "", (163.0, 21.0));
                                            choice_title = text;
                                        }
                                    });
                                }
                                card.spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(18),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    margin: UiRect::top(px(4)),
                                    ..default()
                                })
                                .with_children(|line| {
                                    quit_button = kit::button(line, &kit, "QUIT", (77.0, 20.0));
                                    login_button = kit::button(line, &kit, "LOGIN", (83.0, 24.0));
                                });
                            });
                    });
            });

            // RIGHT: the inspector, live from the workbench state.
            desk.spawn(Node {
                flex_direction: FlexDirection::Column,
                width: px(277.0),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|right| {
                kit::window(right, &kit, "Inspector", (275.0, 797.0), |w| {
                    let _ = kit::tabs(w, &kit, &["Design", "Prototype", "Inspect"], 0);
                    w.spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(px(6)),
                            row_gap: px(5),
                            width: percent(100),
                            flex_grow: 1.0,
                            overflow: Overflow::scroll_y(),
                            flex_shrink: 1.0,
                            min_height: px(0.0),
                            ..default()
                        },
                        ScrollArea,
                    ))
                    .with_children(|body| {
                        body.spawn(palette::label(&kit.bold, 11.0, kit::INK, "Selection"));
                        let _ = kit::panel(body, |p| {
                            p.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(px(4)),
                                row_gap: px(2),
                                ..default()
                            })
                            .with_children(|inner| {
                                inner.spawn(palette::label(&kit.mono, TEXT, kit::INK, "scene"));
                                inspect_choice = inner
                                    .spawn((
                                        palette::label(&kit.mono, TEXT, kit::INK, ""),
                                        InspectChoice,
                                    ))
                                    .id();
                                inner.spawn(palette::label(
                                    &kit.mono,
                                    TEXT,
                                    kit::INK,
                                    "open: double click · login · enter",
                                ));
                            });
                        });
                        body.spawn(palette::label(&kit.bold, 11.0, kit::INK, "Workbench"));
                        let _ = kit::panel(body, |p| {
                            p.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(px(4)),
                                row_gap: px(2),
                                ..default()
                            })
                            .with_children(|inner| {
                                inner.spawn(palette::label(&kit.mono, TEXT, kit::INK, "now"));
                                inspect_now = inner
                                    .spawn((
                                        palette::label(&kit.mono, TEXT, kit::INK, ""),
                                        InspectNow,
                                    ))
                                    .id();
                                inner.spawn(palette::label(
                                    &kit.mono,
                                    TEXT,
                                    kit::INK,
                                    "nine scenes · SDF skin · V source",
                                ));
                            });
                        });
                        body.spawn(palette::label(&kit.bold, 11.0, kit::INK, "About"));
                        let _ = kit::panel(body, |p| {
                            p.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                padding: UiRect::all(px(4)),
                                row_gap: px(2),
                                ..default()
                            })
                            .with_children(|inner| {
                                for line in [
                                    "the Back to Classic Figma kit as Bevy UI.",
                                    "windows, tabs, rows, fields, buttons: real",
                                    "nodes, real text, SDF shapes from the skin",
                                    "sheet. press V for the Figma source.",
                                ] {
                                    inner.spawn(palette::label(&kit.mono, TEXT, kit::INK, line));
                                }
                            });
                        });
                    });
                });
            });
        });
    });

    // Attach components and observers once the tree exists.
    for (id, scene) in rows {
        commands
            .entity(id)
            .insert(SceneRow(scene))
            .observe(select_row)
            .observe(open_row);
    }
    commands.entity(name_field).insert(NameField);
    commands.entity(choice_title).insert(ChoiceTitle);
    commands
        .entity(quit_button)
        .insert(CardButton::Quit)
        .observe(activate_button);
    commands
        .entity(login_button)
        .insert(CardButton::Login)
        .observe(activate_button);
}

/// Keep track of the scene before Back to Classic so returning selects it.
fn remember(state: Res<State<Scene>>, mut last: ResMut<LastScene>) {
    if state.is_changed() && *state.get() != Scene::Classic {
        last.0 = *state.get();
    }
}

/// `Activate` (pointer click, or Enter/Space on a focused row) selects it.
fn select_row(activate: On<Activate>, rows: Query<&SceneRow>, mut acts: ResMut<ClassicActs>) {
    let Ok(row) = rows.get(activate.entity) else {
        return;
    };
    acts.queue.push(Act::Select(row.0));
}

/// A double click on a row opens its scene.
fn open_row(
    mut click: On<PointerClick>,
    rows: Query<&SceneRow>,
    mut acts: ResMut<ClassicActs>,
) {
    if click.button != PointerButton::Primary || click.count < 2 {
        return;
    }
    let Ok(row) = rows.get(click.entity) else {
        return;
    };
    acts.queue.push(Act::Open(row.0));
    click.propagate(false);
}

/// `Activate` from the login card: LOGIN opens the chosen scene, QUIT leaves.
fn activate_button(
    activate: On<Activate>,
    buttons: Query<&CardButton>,
    mut acts: ResMut<ClassicActs>,
) {
    match buttons.get(activate.entity) {
        Ok(CardButton::Login) => acts.queue.push(Act::Login),
        Ok(CardButton::Quit) => acts.queue.push(Act::Quit),
        Err(_) => {}
    }
}

/// Keyboard shortcuts become the same actions: Enter = LOGIN, `V` = flip to
/// the Figma source export (not while typing in a text input — `v` is a
/// letter there).
fn keyboard_acts(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<bevy::input_focus::InputFocus>,
    inputs: Query<(), With<bevy::ui_widgets::TextInput>>,
    mut acts: ResMut<ClassicActs>,
) {
    let typing = focus.get().is_some_and(|entity| inputs.contains(entity));
    if keys.just_pressed(KeyCode::Enter) {
        acts.queue.push(Act::Login);
    }
    if keys.just_pressed(KeyCode::KeyV) && !typing {
        acts.queue.push(Act::ToggleSource);
    }
}

/// The one place launcher state moves: drain [`ClassicActs`] and apply each
/// action (the same path for a click, a key, a typed name and BRP).
fn apply_acts(
    mut acts: ResMut<ClassicActs>,
    mut choice: ResMut<Choice>,
    mut next: ResMut<NextState<Scene>>,
    mut exit: MessageWriter<AppExit>,
    mut source: ResMut<SourceView>,
    mut kit_ui: Query<&mut Visibility, (With<KitUi>, Without<SourceUi>)>,
    mut source_ui: Query<&mut Visibility, (With<SourceUi>, Without<KitUi>)>,
) {
    if acts.queue.is_empty() {
        return;
    }
    for act in std::mem::take(&mut acts.queue) {
        match act {
            Act::Select(scene) => choice.0 = Some(scene),
            Act::Open(scene) => next.set(scene),
            Act::Login => {
                if let Some(scene) = choice.0 {
                    next.set(scene);
                }
            }
            Act::Quit => {
                exit.write(AppExit::Success);
            }
            Act::ToggleSource => {
                source.0 = !source.0;
                let (kit_vis, source_vis) = if source.0 {
                    (Visibility::Hidden, Visibility::Inherited)
                } else {
                    (Visibility::Inherited, Visibility::Hidden)
                };
                if let Ok(mut visibility) = kit_ui.single_mut() {
                    *visibility = kit_vis;
                }
                if let Ok(mut visibility) = source_ui.single_mut() {
                    *visibility = source_vis;
                }
            }
        }
    }
}

/// Paint the choice into the widgets: the rows' selected state, the login
/// card's scene readout and the inspector's live lines.
fn sync_choice(
    choice: Res<Choice>,
    state: Res<State<Scene>>,
    mut last: Local<Option<(Option<Scene>, Scene)>>,
    mut rows: Query<(&SceneRow, &mut KitRow)>,
    mut texts: Query<(
        &mut Text,
        Option<&ChoiceTitle>,
        Option<&InspectChoice>,
        Option<&InspectNow>,
    )>,
) {
    let now = (choice.0, *state.get());
    if *last == Some(now) {
        return;
    }
    *last = Some(now);
    let chosen = choice.0;
    for (row, mut kit_row) in &mut rows {
        let selected = Some(row.0) == chosen;
        if kit_row.selected != selected {
            kit_row.selected = selected;
        }
    }
    for (mut text, title, inspect_choice, inspect_now) in &mut texts {
        let want = if title.is_some() {
            chosen.map(|scene| scene.title().to_string())
        } else if inspect_choice.is_some() {
            chosen.map(|scene| {
                let index = Scene::ALL.iter().position(|s| *s == scene).unwrap_or(0);
                format!("#{} {}", index + 1, scene.name())
            })
        } else if inspect_now.is_some() {
            Some(state.get().name().to_string())
        } else {
            None
        };
        if let Some(want) = want {
            if text.0 != want {
                text.0 = want;
            }
        }
    }
}

/// The editable `Name:` field mirrors the choice: when a row (or BRP) changes
/// the selection, the field's buffer is replaced unless it already reads it.
fn sync_name(
    choice: Res<Choice>,
    mut first: Local<bool>,
    mut names: Query<&mut EditableText, With<NameField>>,
) {
    if *first && !choice.is_changed() {
        return;
    }
    *first = true;
    let want = choice.0.map(|scene| scene.name().to_string()).unwrap_or_default();
    for mut editable in &mut names {
        if editable.value().to_string() != want {
            *editable = EditableText::new(want.clone());
        }
    }
}

/// Typing a scene's name into the `Name:` field selects that scene; anything
/// else leaves the selection alone (the field is still a normal text input).
/// Only a *change* of the buffer is read — so a programmatic choice change
/// (row click, BRP) that rewrites the field does not bounce back as input.
fn read_name(
    names: Query<&EditableText, With<NameField>>,
    mut last: Local<Option<String>>,
    mut acts: ResMut<ClassicActs>,
) {
    let Ok(editable) = names.single() else {
        return;
    };
    let text = editable.value().to_string();
    if last.as_deref() == Some(text.as_str()) {
        return;
    }
    *last = Some(text.clone());
    let needle = text.trim();
    if needle.is_empty() {
        return;
    }
    let Some(scene) = Scene::ALL
        .iter()
        .copied()
        .find(|scene| scene.name().eq_ignore_ascii_case(needle))
    else {
        return;
    };
    acts.queue.push(Act::Select(scene));
}
