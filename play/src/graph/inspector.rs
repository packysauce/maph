//! The inspector: the graph's own numbers, the selection, and the buttons that append operations.
//!
//! The panel is a Feathers pane — `pane`/`pane_header`/`pane_body` supply the surface levels and the
//! theme tokens, and the buttons are `FeathersButton`s, so hover, focus, and the accessible role come
//! from the widget rather than from this file. The one thing the panel owns is a [`Slot`] marker on
//! each text entity: four labels, one component with a case for each, so [`refresh`] is one query.

use bevy::feathers::{
    containers::{flex_spacer, pane, pane_body, pane_header},
    controls::FeathersButton,
    display::{caption, label, label_dim, label_small},
};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use maph::nodegraph::{Operation, Source};

use super::doc::Doc;

/// Which label an entity is. One component with a case per slot beats four marker types.
#[derive(Component, Clone, Copy, PartialEq, Eq, Default)]
pub enum Slot {
    #[default]
    Title,
    Body,
    Stats,
    Status,
}

/// The operation a button appends.
#[derive(Component, Clone, Copy)]
pub struct AddOp(pub Operation);

impl Default for AddOp {
    fn default() -> Self {
        Self(Operation::Add)
    }
}

/// The button that throws the document away.
#[derive(Component, Clone, Default)]
pub struct ResetGraph;

/// The button that writes the graph where Blender can read it.
#[derive(Component, Clone, Default)]
pub struct ExportGraph;

/// The inspector pane, ready to be included in a `bsn!` scene.
pub fn panel() -> impl Scene {
    bsn! {
        @pane()
        Node {
            width: px(332),
            min_width: px(332),
            height: percent(100),
        }
        Children [
            @pane_header() Children [
                @caption("node graph")
                --
                @label_dim("maph::nodegraph")
            ]
            --
            @pane_body()
            Node {
                flex_grow: 1.0,
            }
            Children [
                @label_dim("selection")
                --
                @label("none") Slot::Title
                --
                @label_small("") Slot::Body
                --
                @label_dim("graph")
                --
                @label_small("") Slot::Stats
                --
                @label_dim("last action")
                --
                @label_small("") Slot::Status
                --
                @flex_spacer()
                --
                @label_dim("add operation")
                --
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(4),
                }
                Children [
                    @FeathersButton Children [ @caption("d/dt") ] AddOp(Operation::Differentiate)
                    --
                    @FeathersButton Children [ @caption("+") ] AddOp(Operation::Add)
                    --
                    @FeathersButton Children [ @caption("×") ] AddOp(Operation::Multiply)
                ]
                --
                @FeathersButton Children [ @caption("reset demo graph") ] ResetGraph
                --
                @FeathersButton Children [ @caption("export blender json") ] ExportGraph
                --
                @label_dim("the model appends and rewires: an input reads one earlier node, and the ordering is the identity")
            ]
        ]
    }
}

pub fn add_operation(activate: On<Activate>, mut doc: ResMut<Doc>, buttons: Query<&AddOp>) {
    if let Ok(AddOp(operation)) = buttons.get(activate.event_target()) {
        doc.add(*operation);
    }
}

pub fn reset_graph(activate: On<Activate>, mut doc: ResMut<Doc>, buttons: Query<&ResetGraph>) {
    if buttons.contains(activate.event_target()) {
        doc.reset();
    }
}

/// Rewrite the four labels when the document says something new.
pub fn refresh(
    doc: Res<Doc>,
    mut texts: Query<(&mut Text, &Slot)>,
    mut seen: Local<Option<(u64, u64, Option<u32>, String)>>,
) {
    let key = (doc.revision, doc.moves, doc.selected, doc.status.clone());
    if seen.as_ref() == Some(&key) {
        return;
    }
    *seen = Some(key);

    let (title, body) = match doc.selected {
        Some(node) => describe(&doc, node),
        None => ("none".to_string(), "click a card to inspect it".to_string()),
    };
    let stats = format!(
        "{} nodes · {} wires",
        doc.graph.nodes().len(),
        doc.links().len()
    );

    for (mut text, slot) in &mut texts {
        let value = match slot {
            Slot::Title => title.clone(),
            Slot::Body => body.clone(),
            Slot::Stats => stats.clone(),
            Slot::Status => doc.status.clone(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}

fn describe(doc: &Doc, node: u32) -> (String, String) {
    let entry = &doc.graph.nodes()[node as usize];
    let operation = doc.operation(node);

    let mut body = entry.kind.clone();
    body.push('\n');
    for input in &entry.inputs {
        match input.source {
            Source::Back { node, port } => {
                body.push_str(&format!("{}  <- #{node}.{port}\n", input.name));
            }
            Source::Fixed(value) => {
                body.push_str(&format!("{}  = {value}\n", input.name));
            }
        }
    }
    if let Some(operation) = operation {
        for output in operation.outputs() {
            body.push_str(&format!(
                "{}  -> {}\n",
                output.name,
                output.connector.socket_type()
            ));
        }
    }
    body.push_str(&format!("\nnode {node} of {}", doc.graph.nodes().len()));
    (format!("#{node} · {}", doc.title(node)), body)
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, refresh)
        .add_observer(add_operation)
        .add_observer(reset_graph);
}
