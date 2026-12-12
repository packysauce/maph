//! The document: the graph under edit, plus the layout the graph does not carry.
//!
//! Structure belongs to [`maph::nodegraph::Graph`], and this module never restates its rules. In
//! particular a link may only point **backwards** — an input may read an earlier node's output and
//! nothing else — so [`Doc::connect`] calls [`Graph::feed`] and reports the refusal it gets back
//! instead of predicting it.
//!
//! Positions are editor state and live beside the graph, not in it: the graph's indices are
//! evaluation order, and a layout stored inside it would give a second, weaker ordering room to
//! disagree with the first.

use bevy::prelude::*;
use maph::nodegraph::{Add, Differentiate, Graph, Multiply, NodeKind, Source, ToNodeKind, blender};
use maph_macros::maph;

/// A node card's width, in graph units.
pub const CARD_W: f32 = 208.0;
/// The header strip's height.
pub const HEADER_H: f32 = 30.0;
/// One socket row's height.
pub const ROW_H: f32 = 24.0;
/// The first socket row's centre, measured from the card's top edge.
pub const PORT_Y: f32 = HEADER_H + 14.0;
/// A card's bottom padding.
pub const CARD_PAD: f32 = 12.0;

/// How tall a card with `inputs` sockets is.
pub fn card_height(inputs: usize) -> f32 {
    HEADER_H + inputs.max(1) as f32 * ROW_H + CARD_PAD
}

/// The centre of an input socket, in graph units.
pub fn input_anchor(at: Vec2, row: usize) -> Vec2 {
    at + Vec2::new(0.0, PORT_Y + row as f32 * ROW_H)
}

/// The centre of a node's single output socket, in graph units.
pub fn output_anchor(at: Vec2) -> Vec2 {
    at + Vec2::new(CARD_W, PORT_Y)
}

/// One wire as the picture needs it: which node feeds which socket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub from: u32,
    pub to: u32,
    pub socket: String,
}

/// The demo's wiring, as `(from, to, socket)`.
///
/// One table, read by the builder and by the statement below — a second copy of the edges is how a claim comes to
/// describe a graph nobody draws.
pub const DEMO_LINKS: [(u32, u32, &str); 3] = [(0, 2, "A"), (1, 2, "B"), (2, 3, "A")];

/// A canvas link is writable exactly when it points backwards.
///
/// `Graph::feed` enforces this while the editor runs: it refuses a source that is not strictly before its target,
/// which is what makes a cycle unwritable rather than merely refused. The same rule as a statement means the demo
/// above cannot name a forward link without failing the build, and the two refusals are the check saying it can fail
/// — a drop on an earlier node, and a drop on the node itself.
#[maph]
fn a_canvas_link_is_writable_only_backwards() {
    let mut links = [(0u32, 0u32); DEMO_LINKS.len()];
    let mut index = 0usize;
    while index < links.len() {
        links[index] = (DEMO_LINKS[index].0, DEMO_LINKS[index].1);
        index += 1;
    }
    assert!(
        maph::nodegraph::points_backwards(&links),
        "the demo wires a link that points forwards, which `Graph::feed` would refuse"
    );
    assert!(!maph::nodegraph::points_backwards(&[(0, 2), (2, 1)]));
    assert!(!maph::nodegraph::points_backwards(&[(2, 2)]));
}

/// The whole editable state.
#[derive(Resource)]
pub struct Doc {
    pub graph: Graph,
    /// The kind each node was appended with, one per node, in evaluation order.
    ///
    /// The graph stores a kind's **protocol name**, and a name is enough to find its row again — but the canvas
    /// keeps the rows beside the layout anyway, so a card reads its sockets and its target without a lookup per
    /// frame, and an append cannot disagree with the graph about what was appended.
    pub kinds: Vec<NodeKind>,
    /// One position per node, indexed like [`Graph::nodes`].
    pub positions: Vec<Vec2>,
    pub selected: Option<u32>,
    pub status: String,
    /// Bumped when the set of nodes or links changes; the view rebuilds on it.
    pub revision: u64,
    /// Bumped when a card moves; the wires re-derive on it.
    pub moves: u64,
}

impl Doc {
    /// The graph the editor opens with: two derivatives added, then multiplied.
    pub fn demo() -> Self {
        let kinds = vec![
            Differentiate::KIND,
            Differentiate::KIND,
            Add::KIND,
            Multiply::KIND,
        ];
        let mut graph = Graph::default();
        for kind in &kinds {
            graph.push_kind(*kind);
        }
        for (from, to, socket) in DEMO_LINKS {
            let _ = graph.feed(
                to,
                socket,
                Source::Back {
                    node: from,
                    port: 0,
                },
            );
        }
        Self {
            graph,
            kinds,
            positions: vec![
                Vec2::new(150.0, 250.0),
                Vec2::new(150.0, 430.0),
                Vec2::new(440.0, 340.0),
                Vec2::new(740.0, 340.0),
            ],
            selected: Some(3),
            status: "drag a card to move it · drag from an output dot to wire it · scroll to zoom"
                .into(),
            revision: 1,
            moves: 0,
        }
    }

    /// The kind a node was appended with.
    pub fn kind(&self, node: u32) -> Option<NodeKind> {
        self.kinds.get(node as usize).copied()
    }

    /// A short label for the card header. It is the kind's protocol name, and the inspector is where the Blender
    /// spelling is shown exactly.
    pub fn title(&self, node: u32) -> String {
        match self.kind(node) {
            Some(kind) => kind.name.to_string(),
            None => self.graph.nodes()[node as usize].kind.clone(),
        }
    }

    /// Every backwards link in the graph, in node order.
    pub fn links(&self) -> Vec<Link> {
        let mut links = Vec::new();
        for (to, node) in self.graph.nodes().iter().enumerate() {
            for input in &node.inputs {
                if let Source::Back { node: from, .. } = input.source {
                    links.push(Link {
                        from,
                        to: to as u32,
                        socket: input.name.clone(),
                    });
                }
            }
        }
        links
    }

    /// Which row an input socket sits on.
    pub fn row_of(&self, node: u32, socket: &str) -> Option<usize> {
        self.graph
            .nodes()
            .get(node as usize)?
            .inputs
            .iter()
            .position(|input| input.name == socket)
    }

    /// Feed `socket` on `to` from `from`'s output, and say whether the graph took it.
    pub fn connect(&mut self, from: u32, to: u32, socket: &str) -> bool {
        match self.graph.feed(
            to,
            socket,
            Source::Back {
                node: from,
                port: 0,
            },
        ) {
            Ok(()) => {
                self.status = format!("linked #{from} → #{to} · {socket}");
                self.revision += 1;
                true
            }
            Err(_) => {
                self.status = format!(
                    "refused #{from} → #{to}: a link may only point backwards, and #{from} is not before #{to}"
                );
                false
            }
        }
    }

    /// Append a kind, put it somewhere free, and select it.
    pub fn add(&mut self, kind: NodeKind) -> u32 {
        let index = self.graph.push_kind(kind);
        self.kinds.push(kind);
        let slot = self.positions.len();
        self.positions.push(Vec2::new(
            150.0 + (slot % 3) as f32 * (CARD_W + 70.0),
            620.0 + (slot / 3) as f32 * 190.0,
        ));
        self.selected = Some(index);
        self.status = format!("added {} as #{index}", kind.name);
        self.revision += 1;
        index
    }

    /// Throw the document away and start from the demo graph again.
    pub fn reset(&mut self) {
        *self = Self::demo();
        self.status = "reset to the demo graph".into();
    }

    /// Record a drag without touching the graph.
    pub fn move_to(&mut self, node: u32, at: Vec2) {
        if let Some(slot) = self.positions.get_mut(node as usize) {
            *slot = at;
            self.moves += 1;
        }
    }

    pub fn input_anchor(&self, node: u32, row: usize) -> Vec2 {
        input_anchor(self.positions[node as usize], row)
    }

    pub fn output_anchor(&self, node: u32) -> Vec2 {
        output_anchor(self.positions[node as usize])
    }

    /// The graph as the JSON `maph-py` reads: the protocol graph, **spelled for Blender**.
    ///
    /// The document stores protocol names; the extension calls `nodes.new(kind)`, so the target is applied here, at
    /// the boundary. A kind Blender cannot build is refused by name instead of written as a phantom node.
    pub fn blender_json(&self) -> Result<String, String> {
        let spelled = self.graph.spelled(blender::idname)?;
        serde_json::to_string_pretty(&spelled)
            .map_err(|error| format!("the graph did not serialise: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The const statement above proves the table is *writable*; this proves `feed` took every row of it, so the demo
    /// on screen is the graph the table declares and not one with a silently refused link in it.
    #[test]
    fn the_demo_draws_the_table_it_declares() {
        let doc = Doc::demo();
        let links = doc.links();
        let drawn: Vec<(u32, u32, &str)> = links
            .iter()
            .map(|link| (link.from, link.to, link.socket.as_str()))
            .collect();

        assert_eq!(
            drawn,
            DEMO_LINKS.to_vec(),
            "the wires and the table disagree"
        );
    }

    #[test]
    fn a_forward_link_is_refused_and_changes_nothing() {
        let mut doc = Doc::demo();
        let before = doc.graph.clone();
        let revision = doc.revision;

        assert!(!doc.connect(3, 0, "Value"));
        assert_eq!(doc.graph, before, "a refusal must not touch the graph");
        assert_eq!(doc.revision, revision, "a refusal is not an edit");
        assert!(doc.status.starts_with("refused"));
    }

    #[test]
    fn a_same_node_link_is_refused() {
        let mut doc = Doc::demo();
        assert!(!doc.connect(2, 2, "A"));
        assert!(doc.status.starts_with("refused"));
    }

    #[test]
    fn a_backward_link_lands_and_becomes_a_wire() {
        let mut doc = Doc::demo();
        let revision = doc.revision;

        assert!(doc.connect(1, 3, "B"));
        assert_eq!(doc.revision, revision + 1);
        assert!(
            doc.links()
                .iter()
                .any(|link| link.from == 1 && link.to == 3 && link.socket == "B")
        );
        assert_eq!(doc.row_of(3, "B"), Some(1));
    }

    #[test]
    fn adding_appends_a_node_with_a_free_slot() {
        let mut doc = Doc::demo();
        let nodes = doc.graph.nodes().len();

        let index = doc.add(Multiply::KIND);

        assert_eq!(index as usize, nodes);
        assert_eq!(doc.positions.len(), nodes + 1);
        assert_eq!(doc.kinds.len(), nodes + 1);
        assert_eq!(doc.selected, Some(index));
        assert_eq!(doc.graph.nodes()[index as usize].kind, "multiply");
        assert_eq!(doc.graph.nodes()[index as usize].inputs.len(), 2);
    }

    /// `Add` and `Multiply` are both `ShaderNodeMath` in Blender, so the *target* cannot tell them apart. The graph
    /// stores the protocol name, which can — and the rows the editor kept are the ones it appended.
    #[test]
    fn arithmetic_nodes_keep_the_kind_they_were_appended_with() {
        let doc = Doc::demo();
        let add = blender::idname(&Add::KIND);
        let multiply = blender::idname(&Multiply::KIND);
        assert_eq!(
            add, multiply,
            "the two are the same Blender node, which is why the name is not the idname"
        );
        assert_eq!(doc.kind(2).map(|kind| kind.name), Some("add"));
        assert_eq!(doc.kind(3).map(|kind| kind.name), Some("multiply"));
        assert_eq!(doc.title(2), "add");
        assert_eq!(doc.title(3), "multiply");

        let mut doc = doc;
        let index = doc.add(Multiply::KIND);
        assert_eq!(doc.kind(index).map(|kind| kind.name), Some("multiply"));
    }

    /// The Blender handoff is `Graph`'s own serialisation, so the only thing to check is that what the editor writes
    /// is what `maph-py` reads back.
    #[test]
    fn the_blender_handoff_round_trips() {
        let doc = Doc::demo();

        let json = doc.blender_json().expect("a graph writes");

        let read_back: Graph = serde_json::from_str(&json).expect("a graph reads");
        // the file is the **spelled** graph: protocol names become the idnames `nodes.new` takes
        let spelled = doc
            .graph
            .spelled(blender::idname)
            .expect("Blender builds it");
        assert_eq!(read_back, spelled);
        assert_eq!(read_back.nodes()[0].kind, "FunctionNodeDifferentiate");
        assert!(json.contains("ShaderNodeMath"), "{json}");
    }

    /// The statement's two generated halves, seen from the crate that wrote it: the compile-time half is the build
    /// itself, and these are the rows `#[maph]` registered in this binary's registry.
    #[cfg(feature = "registry")]
    #[test]
    fn the_editors_statement_registered_itself() {
        let sentences: Vec<&str> = maph::registry::sentences()
            .map(|sentence| sentence.name)
            .collect();
        assert!(
            sentences.contains(&"a_canvas_link_is_writable_only_backwards"),
            "the statement's registry row is missing: {sentences:?}"
        );

        let functions: Vec<&str> = maph::registry::functions().map(|node| node.name).collect();
        assert!(
            functions.contains(&"a_canvas_link_is_writable_only_backwards"),
            "the statement is missing from the function graph: {functions:?}"
        );
    }
}
