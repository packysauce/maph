//! The interaction: drags, clicks, scrolls, and keys, each observed where it lands.
//!
//! Two rules keep this module honest.
//!
//! **A handler stops what it handles.** Pointer events bubble through the hierarchy, so a drag that
//! starts on a card would otherwise also pan the canvas underneath it. Every card and socket handler
//! calls `propagate(false)`, and the canvas only pans on drags it received itself.
//!
//! **Dragging a card is not editing the graph.** A drag writes one position and bumps the move
//! counter; only [`Doc::connect`] changes structure, and it changes it through `Graph::feed`, which is
//! free to refuse.

use bevy::picking::events::{
    PointerDrag, PointerDragDrop, PointerDragEnd, PointerDragStart, PointerPress, PointerScroll,
};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::doc::Doc;
use super::inspector::ExportGraph;
use super::view::{Canvas, NodeCard, Port, Selected};

/// Pan in screen pixels and zoom in graph units per pixel.
#[derive(Resource)]
pub struct View {
    pub pan: Vec2,
    pub zoom: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl View {
    fn zoom_by(&mut self, factor: f32, centre: Vec2) {
        let next = (self.zoom * factor).clamp(0.35, 2.5);
        let scale = next / self.zoom;
        self.pan = centre - (centre - self.pan) * scale;
        self.zoom = next;
    }
}

/// The wire currently being dragged out of a socket, and where its free end is.
#[derive(Resource, Default)]
pub struct Connecting {
    pub from: Option<u32>,
    pub cursor: Vec2,
}

/// Where a card sat when its drag began.
#[derive(Component)]
pub struct DragAnchor(pub Vec2);

/// Where the view sat when a canvas pan began.
#[derive(Resource, Default)]
pub struct PanDrag {
    origin: Vec2,
    entity: Option<Entity>,
}

pub fn press_card(
    mut press: On<PointerPress>,
    mut commands: Commands,
    mut doc: ResMut<Doc>,
    cards: Query<&NodeCard>,
    selected: Query<Entity, (With<NodeCard>, With<Selected>)>,
) {
    if press.button != PointerButton::Primary {
        return;
    }
    let Ok(card) = cards.get(press.event_target()) else {
        return;
    };
    for entity in &selected {
        commands.entity(entity).remove::<Selected>();
    }
    commands.entity(press.event_target()).insert(Selected);
    doc.selected = Some(card.index);
    press.propagate(false);
}

pub fn press_canvas(
    press: On<PointerPress>,
    mut commands: Commands,
    mut doc: ResMut<Doc>,
    selected: Query<Entity, (With<NodeCard>, With<Selected>)>,
) {
    if press.button != PointerButton::Primary {
        return;
    }
    for entity in &selected {
        commands.entity(entity).remove::<Selected>();
    }
    doc.selected = None;
}

pub fn start_card_drag(
    mut start: On<PointerDragStart>,
    mut commands: Commands,
    doc: Res<Doc>,
    cards: Query<&NodeCard>,
) {
    if start.button != PointerButton::Primary {
        return;
    }
    let Ok(card) = cards.get(start.event_target()) else {
        return;
    };
    commands
        .entity(start.event_target())
        .insert(DragAnchor(doc.positions[card.index as usize]));
    start.propagate(false);
}

pub fn drag_card(
    mut drag: On<PointerDrag>,
    mut doc: ResMut<Doc>,
    view: Res<View>,
    mut cards: Query<(&NodeCard, &DragAnchor, &mut Node)>,
) {
    if drag.button != PointerButton::Primary {
        return;
    }
    let Ok((card, anchor, mut node)) = cards.get_mut(drag.event_target()) else {
        return;
    };
    let at = anchor.0 + drag.distance / view.zoom;
    doc.move_to(card.index, at);
    node.left = px(at.x);
    node.top = px(at.y);
    drag.propagate(false);
}

pub fn end_card_drag(mut end: On<PointerDragEnd>, mut commands: Commands) {
    commands.entity(end.event_target()).remove::<DragAnchor>();
    end.propagate(false);
}

pub fn start_pan(start: On<PointerDragStart>, mut pan: ResMut<PanDrag>, view: Res<View>) {
    if start.button != PointerButton::Primary {
        return;
    }
    pan.origin = view.pan;
    pan.entity = Some(start.event_target());
}

pub fn drag_pan(drag: On<PointerDrag>, pan: ResMut<PanDrag>, mut view: ResMut<View>) {
    if pan.entity != Some(drag.event_target()) || drag.button != PointerButton::Primary {
        return;
    }
    view.pan = pan.origin + drag.distance;
}

pub fn end_pan(end: On<PointerDragEnd>, mut pan: ResMut<PanDrag>) {
    if pan.entity == Some(end.event_target()) {
        pan.entity = None;
    }
}

pub fn scroll_zoom(
    mut scroll: On<PointerScroll>,
    mut view: ResMut<View>,
    canvas: Query<(&ComputedNode, &UiGlobalTransform), With<Canvas>>,
) {
    let Ok((node, transform)) = canvas.get(scroll.event_target()) else {
        return;
    };
    // Zoom about the middle of the viewport, expressed in the content's own coordinates.
    let centre = transform
        .affine()
        .inverse()
        .transform_point2(node.size() * 0.5);
    let factor = if scroll.y > 0.0 { 1.1 } else { 1.0 / 1.1 };
    view.zoom_by(factor, centre);
    scroll.propagate(false);
}

pub fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut view: ResMut<View>,
    mut doc: ResMut<Doc>,
    selected: Query<Entity, (With<NodeCard>, With<Selected>)>,
) {
    if keys.just_pressed(KeyCode::KeyF) {
        *view = View::default();
        doc.status = "framed the graph".into();
    }
    if keys.just_pressed(KeyCode::KeyE) {
        export(&mut doc);
    }
    if keys.just_pressed(KeyCode::Escape) {
        for entity in &selected {
            commands.entity(entity).remove::<Selected>();
        }
        doc.selected = None;
    }
}

/// Where the editor writes the Blender handoff.
pub const BLENDER_JSON: &str = "out/graph.json";

/// Write the graph as the JSON `maph-py` deserialises, and say what to run in Blender.
///
/// The node tree is built by the extension, not here: `maph.build` takes the same `Graph` this document edits, so
/// the canvas and Blender cannot disagree about which node feeds which socket.
fn export(doc: &mut Doc) {
    match write_blender_json(doc) {
        Ok(bytes) => {
            doc.status = format!(
                "wrote {BLENDER_JSON} ({bytes} bytes) · in Blender: maph.build(open(\"{BLENDER_JSON}\").read())"
            );
        }
        Err(why) => doc.status = format!("export failed: {why}"),
    }
}

fn write_blender_json(doc: &Doc) -> Result<usize, String> {
    let json = doc
        .blender_json()
        .map_err(|error| format!("the graph did not serialise: {error}"))?;
    std::fs::create_dir_all("out").map_err(|error| format!("out/: {error}"))?;
    std::fs::write(BLENDER_JSON, &json).map_err(|error| format!("{BLENDER_JSON}: {error}"))?;
    Ok(json.len())
}

pub fn export_graph(activate: On<Activate>, mut doc: ResMut<Doc>, buttons: Query<&ExportGraph>) {
    if buttons.contains(activate.event_target()) {
        export(&mut doc);
    }
}

pub fn begin_link(
    mut start: On<PointerDragStart>,
    mut connecting: ResMut<Connecting>,
    doc: Res<Doc>,
    ports: Query<&Port>,
) {
    if start.button != PointerButton::Primary {
        return;
    }
    if let Ok(port) = ports.get(start.event_target())
        && port.row.is_none()
    {
        connecting.from = Some(port.node);
        connecting.cursor = doc.output_anchor(port.node);
    }
    start.propagate(false);
}

pub fn drag_link(
    mut drag: On<PointerDrag>,
    mut connecting: ResMut<Connecting>,
    doc: Res<Doc>,
    view: Res<View>,
) {
    let Some(from) = connecting.from else {
        return;
    };
    connecting.cursor = doc.output_anchor(from) + drag.distance / view.zoom;
    drag.propagate(false);
}

pub fn end_link(
    mut end: On<PointerDragEnd>,
    mut connecting: ResMut<Connecting>,
    ports: Query<&Port>,
) {
    if let Ok(port) = ports.get(end.event_target())
        && port.row.is_none()
    {
        connecting.from = None;
    }
    end.propagate(false);
}

pub fn drop_on_input(
    mut drop: On<PointerDragDrop>,
    mut doc: ResMut<Doc>,
    mut connecting: ResMut<Connecting>,
    ports: Query<&Port>,
) {
    let Ok(target) = ports.get(drop.event_target()) else {
        return;
    };
    if let Some((from, to, socket)) = dropped_link(target, connecting.from) {
        doc.connect(from, to, socket);
    }
    connecting.from = None;
    drop.propagate(false);
}

/// The link a drop would write: only an **input** socket takes a wire, and only while one is in flight.
fn dropped_link<'a>(target: &'a Port, from: Option<u32>) -> Option<(u32, u32, &'a str)> {
    target.row?;
    Some((from?, target.node, target.socket.as_str()))
}

/// Register the interaction's resources, keys, and the panel's action observers.
pub fn plugin(app: &mut App) {
    app.init_resource::<View>()
        .init_resource::<Connecting>()
        .init_resource::<PanDrag>()
        .add_systems(Update, keys.run_if(in_state(crate::scene::Scene::Graph)))
        .add_observer(export_graph);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The handoff is a file the Blender extension reads, so the test is the round trip: export, read the bytes back,
    /// and compare them to the document that wrote them.
    #[test]
    fn exporting_writes_the_graph_where_blender_reads_it() {
        let mut doc = Doc::demo();

        export(&mut doc);

        assert!(
            doc.status.starts_with("wrote "),
            "the export failed: {}",
            doc.status
        );
        let text = std::fs::read_to_string(BLENDER_JSON).expect("the export exists");
        let read_back: maph::nodegraph::Graph =
            serde_json::from_str(&text).expect("the export is a graph");
        // the document holds protocol names; the file holds the target's spellings, which is what `maph-py` calls
        // `nodes.new` with
        assert_eq!(doc.graph.nodes()[0].kind, "differentiate");
        assert_eq!(read_back.nodes()[0].kind, "FunctionNodeDifferentiate");
    }
}

#[cfg(test)]
mod wiring {
    use super::*;
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerDragDrop};
    use bevy::picking::pointer::{Location, PointerId};

    fn pointer() -> Pointer {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::None {
                    width: 1,
                    height: 1,
                },
                position: Vec2::ZERO,
            },
        )
    }

    /// The drop path without a mouse: trigger the event the picking backend would send and watch the document.
    #[test]
    fn a_wire_dropped_on_a_later_socket_lands() {
        let mut app = App::new();
        app.insert_resource(Doc::demo())
            .init_resource::<Connecting>()
            .add_observer(drop_on_input);
        let target = app
            .world_mut()
            .spawn(Port {
                node: 3,
                socket: "b".into(),
                row: Some(1),
            })
            .id();
        app.world_mut().resource_mut::<Connecting>().from = Some(1);

        app.world_mut().trigger(PointerDragDrop {
            entity: target,
            pointer: pointer(),
            button: PointerButton::Primary,
            dropped: Entity::PLACEHOLDER,
            hit: HitData {
                camera: Entity::PLACEHOLDER,
                depth: 0.0,
                position: None,
                normal: None,
                extra: None,
            },
        });

        let doc = app.world().resource::<Doc>();
        assert!(
            doc.links()
                .iter()
                .any(|link| link.from == 1 && link.to == 3 && link.socket == "b"),
            "the drop did not wire the socket: {:?}",
            doc.links()
        );
        assert_eq!(
            doc.status, "linked #1 → #3 · b",
            "the status line should say what landed"
        );
        assert_eq!(
            app.world().resource::<Connecting>().from,
            None,
            "the wire is no longer in flight"
        );
    }

    /// An output socket is not a drop target, and a drop with nothing in flight writes nothing.
    #[test]
    fn only_an_input_takes_a_dropped_wire() {
        let input = Port {
            node: 3,
            socket: "b".into(),
            row: Some(1),
        };
        let output = Port {
            node: 3,
            socket: "value".into(),
            row: None,
        };

        assert_eq!(dropped_link(&input, Some(1)), Some((1, 3, "b")));
        assert_eq!(dropped_link(&input, None), None);
        assert_eq!(dropped_link(&output, Some(1)), None);
    }
}
