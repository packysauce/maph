//! The view: one entity per card, one dot per socket, one entity per wire segment.
//!
//! Nothing here owns graph structure. Cards are rebuilt from [`Doc`] whenever its revision moves, and
//! every wire is re-derived from the same document, so there is exactly one place a link is added and
//! exactly one place the picture learns about it.
//!
//! Wires are cubic Béziers approximated by [`SEGS`] rotated UI nodes, because `bevy_ui` draws
//! rectangles and nothing else. The rotation is about each segment's top-left corner, which is the
//! start point, so a segment is placed by giving it the tangent's angle and the distance to the next
//! sample — no trigonometry beyond one `atan2`.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use maph::nodegraph::Source;

use super::doc::{self, Doc};
use super::interact::{self, Connecting};

const DOT_SPACING: f32 = 44.0;
const DOT_FIELD: Vec2 = Vec2::new(1400.0, 1000.0);
const WIRE_H: f32 = 2.0;
/// Segments per wire. Twenty is smooth at the zoom range this editor allows.
const SEGS: usize = 20;
const PREVIEW_SEGS: usize = 20;
const PORT_R: f32 = 6.5;

pub const CANVAS_BG: Color = Color::srgb(0.045, 0.050, 0.062);
const DOT: Color = Color::srgb(0.140, 0.152, 0.180);
const CARD_BG: Color = Color::srgb(0.098, 0.106, 0.126);
const CARD_BG_HOVER: Color = Color::srgb(0.122, 0.132, 0.156);
const CARD_BORDER: Color = Color::srgb(0.190, 0.205, 0.235);
const CARD_BORDER_SELECTED: Color = Color::srgb(0.390, 0.680, 0.780);
const HEADER_BG: Color = Color::srgb(0.128, 0.138, 0.162);
const TEXT: Color = Color::srgb(0.820, 0.850, 0.880);
const TEXT_DIM: Color = Color::srgb(0.480, 0.530, 0.590);
const WIRE: Color = Color::srgb(0.360, 0.560, 0.640);
const PORT: Color = Color::srgb(0.400, 0.620, 0.700);
const PORT_HOT: Color = Color::srgb(0.620, 0.920, 1.000);
const PORT_ILLEGAL: Color = Color::srgb(0.240, 0.250, 0.280);
const PREVIEW: Color = Color::srgb(0.560, 0.860, 0.960);

/// The clipping viewport. Drags that reach this node and no card pan the graph.
#[derive(Component, Clone, Copy, Default)]
pub struct Canvas;

/// The transformed root: everything in graph space is a child of this.
#[derive(Component, Clone, Copy, Default)]
pub struct CanvasContent;

/// The dot field's wrapper, moved by `pan % spacing` so the canvas looks endless.
#[derive(Component)]
pub struct DotField;

/// A node card. Picking and hover state arrive through `#[require]`, not through the spawn site.
#[derive(Component)]
#[require(Pickable, Hovered)]
pub struct NodeCard {
    pub index: u32,
}

/// A socket dot. `row` is `Some` for an input and `None` for a node's single output.
#[derive(Component)]
#[require(Pickable, Hovered)]
pub struct Port {
    pub node: u32,
    pub socket: String,
    pub row: Option<usize>,
}

/// One segment of one wire, carrying the link it belongs to.
#[derive(Component)]
pub struct WireSegment {
    pub from: u32,
    pub to: u32,
    pub row: usize,
    pub t: f32,
}

/// A segment of the wire being dragged out of an output socket.
#[derive(Component)]
pub struct PreviewSegment {
    pub t: f32,
}

/// Selection is a component, so a card's look is decided by what the card *is*.
#[derive(Component, Default)]
#[component(storage = "SparseSet")]
pub struct Selected;

fn seed_canvas(added: On<Add<Canvas>>, mut commands: Commands) {
    let canvas = added.event_target();
    let field = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(-DOT_SPACING),
                top: px(-DOT_SPACING),
                ..default()
            },
            UiTransform::default(),
            GlobalZIndex(0),
            Pickable::IGNORE,
            ChildOf(canvas),
            DotField,
        ))
        .id();

    let columns = (DOT_FIELD.x / DOT_SPACING).ceil() as usize;
    let rows = (DOT_FIELD.y / DOT_SPACING).ceil() as usize;
    for row in 0..rows {
        for column in 0..columns {
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(column as f32 * DOT_SPACING),
                    top: px(row as f32 * DOT_SPACING),
                    width: px(2.0),
                    height: px(2.0),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(DOT),
                Pickable::IGNORE,
                ChildOf(field),
            ));
        }
    }
}

fn seed_content(added: On<Add<CanvasContent>>, mut commands: Commands) {
    let content = added.event_target();
    for step in 0..PREVIEW_SEGS {
        commands.spawn(preview_segment(content, step as f32 / PREVIEW_SEGS as f32));
    }
}

fn preview_segment(content: Entity, t: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            display: Display::None,
            ..default()
        },
        UiTransform::default(),
        BackgroundColor(PREVIEW),
        GlobalZIndex(2),
        Pickable::IGNORE,
        ChildOf(content),
        PreviewSegment { t },
    )
}

/// Rebuild the cards, sockets, and wires when the document's structure changes.
pub fn rebuild(
    mut commands: Commands,
    doc: Res<Doc>,
    content: Single<Entity, With<CanvasContent>>,
    cards: Query<Entity, With<NodeCard>>,
    ports: Query<Entity, With<Port>>,
    segments: Query<Entity, With<WireSegment>>,
    mut last: Local<u64>,
) {
    if doc.revision == *last {
        return;
    }
    *last = doc.revision;
    let content = *content;

    for entity in cards.iter().chain(ports.iter()).chain(segments.iter()) {
        commands.entity(entity).despawn();
    }

    for (index, node) in doc.graph.nodes().iter().enumerate() {
        let index = index as u32;
        let at = doc.positions[index as usize];
        let title = doc.title(index);

        let card = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(at.x),
                    top: px(at.y),
                    width: px(doc::CARD_W),
                    height: px(doc::card_height(node.inputs.len())),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(9)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(CARD_BG),
                BorderColor::all(CARD_BORDER),
                GlobalZIndex(3),
                ChildOf(content),
                NodeCard { index },
                AccessibleLabel::new(format!("#{index} {title}")),
            ))
            .observe(interact::press_card)
            .observe(interact::start_card_drag)
            .observe(interact::drag_card)
            .observe(interact::end_card_drag)
            .id();
        if doc.selected == Some(index) {
            commands.entity(card).insert(Selected);
        }

        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: px(doc::HEADER_H),
                padding: UiRect::horizontal(px(10)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(HEADER_BG),
            ChildOf(card),
            Pickable::IGNORE,
            children![
                (
                    Text::new(title),
                    TextFont {
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(TEXT),
                ),
                (
                    Text::new(format!("#{index}")),
                    TextFont {
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(TEXT_DIM),
                ),
            ],
        ));

        for (row, input) in node.inputs.iter().enumerate() {
            let source = match input.source {
                Source::Back { node, .. } => format!("<- #{node}"),
                Source::Fixed(value) => format!("= {value}"),
                Source::FixedFloat(bits) => format!("= {}", f32::from_bits(bits)),
                Source::Parameter { ref name, .. } => format!("<- ({name})"),
            };
            commands.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(16),
                    top: px(doc::PORT_Y + row as f32 * doc::ROW_H - 9.0),
                    ..default()
                },
                Text::new(format!("{}  {source}", input.name)),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(TEXT),
                Pickable::IGNORE,
                ChildOf(card),
            ));

            let centre = doc::input_anchor(at, row);
            commands
                .spawn((
                    socket_node(centre),
                    BackgroundColor(PORT),
                    BorderColor::all(CARD_BORDER),
                    GlobalZIndex(4),
                    ChildOf(content),
                    Port {
                        node: index,
                        socket: input.name.clone(),
                        row: Some(row),
                    },
                    AccessibleLabel::new(format!("#{index} · {}", input.name)),
                ))
                .observe(interact::drop_on_input);
        }

        let centre = doc::output_anchor(at);
        let output_name = doc
            .kind(index)
            .and_then(|kind| kind.outputs.first())
            .map(|socket| socket.name)
            .unwrap_or("value");
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(16),
                top: px(doc::PORT_Y - 9.0),
                ..default()
            },
            Text::new(output_name),
            TextFont {
                font_size: FontSize::Px(11.5),
                ..default()
            },
            TextColor(TEXT_DIM),
            Pickable::IGNORE,
            ChildOf(card),
        ));

        commands
            .spawn((
                socket_node(centre),
                BackgroundColor(PORT),
                BorderColor::all(CARD_BORDER),
                GlobalZIndex(4),
                ChildOf(content),
                Port {
                    node: index,
                    socket: output_name.into(),
                    row: None,
                },
                AccessibleLabel::new(format!("#{index} · Value output")),
            ))
            .observe(interact::begin_link)
            .observe(interact::drag_link)
            .observe(interact::end_link);
    }

    for link in doc.links() {
        let Some(row) = doc.row_of(link.to, &link.socket) else {
            continue;
        };
        let a = doc.output_anchor(link.from);
        let b = doc.input_anchor(link.to, row);
        for step in 0..SEGS {
            let t = step as f32 / SEGS as f32;
            let mut node = Node {
                position_type: PositionType::Absolute,
                ..default()
            };
            let mut transform = UiTransform::default();
            let (start, end) = curve_segment(a, b, t, SEGS);
            place(&mut node, &mut transform, start, end);
            commands.spawn((
                node,
                transform,
                BackgroundColor(WIRE),
                GlobalZIndex(1),
                Pickable::IGNORE,
                ChildOf(content),
                WireSegment {
                    from: link.from,
                    to: link.to,
                    row,
                    t,
                },
            ));
        }
    }
}

fn socket_node(centre: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(centre.x - PORT_R),
        top: px(centre.y - PORT_R),
        width: px(PORT_R * 2.0),
        height: px(PORT_R * 2.0),
        border: UiRect::all(px(1.0)),
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

/// Re-derive every wire from the document. Runs when the document moved, not every frame.
pub fn update_wires(
    doc: Res<Doc>,
    mut segments: Query<(&WireSegment, &mut Node, &mut UiTransform)>,
) {
    if !doc.is_changed() {
        return;
    }
    for (segment, mut node, mut transform) in &mut segments {
        let a = doc.output_anchor(segment.from);
        let b = doc.input_anchor(segment.to, segment.row);
        let (start, end) = curve_segment(a, b, segment.t, SEGS);
        place(&mut node, &mut transform, start, end);
    }
}

/// Show the dragged wire while a connection is in flight.
pub fn update_preview(
    doc: Res<Doc>,
    connecting: Res<Connecting>,
    mut segments: Query<(&PreviewSegment, &mut Node, &mut UiTransform)>,
) {
    if !connecting.is_changed() && !doc.is_changed() {
        return;
    }
    for (segment, mut node, mut transform) in &mut segments {
        let Some(from) = connecting.from else {
            node.display = Display::None;
            continue;
        };
        node.display = Display::Flex;
        let a = doc.output_anchor(from);
        let (start, end) = curve_segment(a, connecting.cursor, segment.t, PREVIEW_SEGS);
        place(&mut node, &mut transform, start, end);
    }
}

/// Keep the dot field in step with the pan, and the graph in step with pan and zoom.
pub fn apply_view(
    view: Res<interact::View>,
    mut content: Query<&mut UiTransform, (With<CanvasContent>, Without<DotField>)>,
    mut field: Query<&mut UiTransform, With<DotField>>,
) {
    if !view.is_changed() {
        return;
    }
    for mut transform in &mut content {
        transform.translation = Val2::px(view.pan.x, view.pan.y);
        transform.scale = Vec2::splat(view.zoom);
    }
    for mut transform in &mut field {
        transform.translation = Val2::px(
            view.pan.x.rem_euclid(DOT_SPACING),
            view.pan.y.rem_euclid(DOT_SPACING),
        );
    }
}

/// Selected and hovered are components; the look follows from them.
pub fn style_cards(
    mut cards: Query<
        (
            &Hovered,
            Has<Selected>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<NodeCard>,
    >,
) {
    for (hovered, selected, mut background, mut border) in &mut cards {
        let want_bg = if hovered.get() {
            CARD_BG_HOVER
        } else {
            CARD_BG
        };
        if background.0 != want_bg {
            background.0 = want_bg;
        }
        let want_border = if selected {
            CARD_BORDER_SELECTED
        } else {
            CARD_BORDER
        };
        if border.top != want_border {
            border.set_all(want_border);
        }
    }
}

/// While a wire is being dragged, the sockets that could receive it say so.
pub fn style_ports(
    connecting: Res<Connecting>,
    mut ports: Query<(&Port, &Hovered, &mut BackgroundColor, &mut BorderColor)>,
) {
    if !connecting.is_changed() {
        return;
    }
    for (port, hovered, mut background, mut border) in &mut ports {
        let colour = match (connecting.from, port.row) {
            (Some(from), Some(_)) if port.node > from => PORT_HOT,
            (Some(_), Some(_)) => PORT_ILLEGAL,
            _ => PORT,
        };
        background.0 = if hovered.get() { PORT_HOT } else { colour };
        let edge = if hovered.get() { PORT_HOT } else { CARD_BORDER };
        border.set_all(edge);
    }
}

/// The four control points of a wire. The handles lean out horizontally, so a link leaves a socket
/// level and arrives level even when the two cards are at different heights.
fn curve(a: Vec2, b: Vec2) -> [Vec2; 4] {
    let handle = ((b.x - a.x) * 0.5).abs().max(45.0);
    [
        a,
        Vec2::new(a.x + handle, a.y),
        Vec2::new(b.x - handle, b.y),
        b,
    ]
}

fn bezier(points: [Vec2; 4], t: f32) -> Vec2 {
    let u = 1.0 - t;
    points[0] * (u * u * u)
        + points[1] * (3.0 * u * u * t)
        + points[2] * (3.0 * u * t * t)
        + points[3] * (t * t * t)
}

/// The start and end of the segment at `t`, extended slightly so neighbours overlap.
fn curve_segment(a: Vec2, b: Vec2, t: f32, steps: usize) -> (Vec2, Vec2) {
    let points = curve(a, b);
    let start = bezier(points, t);
    let end = bezier(points, (t + 1.0 / steps as f32).min(1.0));
    let direction = (end - start).normalize_or_zero();
    (start, end + direction * 1.2)
}

/// Lay a segment from `a` towards `b`: rotation is about the node's top-left, and the width is the
/// distance, so the start of the rectangle is the start of the segment.
fn place(node: &mut Node, transform: &mut UiTransform, a: Vec2, b: Vec2) {
    let delta = b - a;
    node.left = px(a.x);
    node.top = px(a.y - WIRE_H * 0.5);
    node.width = px(delta.length().max(0.01));
    node.height = px(WIRE_H);
    *transform = UiTransform::from_rotation(Rot2::radians(delta.y.atan2(delta.x)));
}

/// Register the view's systems and observers.
pub fn plugin(app: &mut App) {
    app.add_observer(seed_canvas)
        .add_observer(seed_content)
        .add_systems(
            Update,
            (
                rebuild,
                update_wires,
                update_preview,
                style_cards,
                style_ports,
                apply_view,
            )
                .run_if(in_state(crate::scene::Scene::Graph)),
        );
}
