//! The socket structure axis: what the node editor draws as a shape, and its one-way wiring rule.

use maph::nodegraph::{ABroadcastIsFreeAndASamplingIsNot, Structure, broadcasts_into};

const LAW: ABroadcastIsFreeAndASamplingIsNot = ABroadcastIsFreeAndASamplingIsNot::witness();

const ALL: [Structure; 4] = [
    Structure::Single,
    Structure::Field,
    Structure::Grid,
    Structure::List,
];

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = LAW;
}

#[test]
fn every_structure_accepts_itself() {
    for here in ALL {
        assert!(broadcasts_into(here, here), "{here:?} refused itself");
    }
}

#[test]
fn the_relation_is_strictly_asymmetric_on_the_one_free_lift() {
    assert!(broadcasts_into(Structure::Single, Structure::Field));
    assert!(
        !broadcasts_into(Structure::Field, Structure::Single),
        "a field would be accepted where a single value is wanted"
    );
}

#[test]
fn grid_and_list_are_never_interchangeable() {
    assert!(!broadcasts_into(Structure::Grid, Structure::List));
    assert!(!broadcasts_into(Structure::List, Structure::Grid));
    assert!(!broadcasts_into(Structure::Single, Structure::Grid));
    assert!(!broadcasts_into(Structure::Grid, Structure::Single));
    assert!(!broadcasts_into(Structure::Single, Structure::List));
    assert!(!broadcasts_into(Structure::List, Structure::Single));
}

#[test]
fn five_of_the_sixteen_wirings_are_free() {
    let allowed: Vec<(Structure, Structure)> = ALL
        .iter()
        .flat_map(|from| ALL.iter().map(move |to| (*from, *to)))
        .filter(|(from, to)| broadcasts_into(*from, *to))
        .collect();
    assert_eq!(
        ALL.len() * ALL.len(),
        16,
        "the sweep did not cover every pair"
    );
    assert_eq!(
        allowed.len(),
        5,
        "the free wirings were {allowed:?}: four identities plus one broadcast, and nothing else"
    );
}

use maph::nodegraph::{
    Add, AnOperationDeclaresWhatItProduces, Connector, Differentiate, Graph, KINDS, Multiply,
    Socket, Source, ToNodeKind, add, blender, compatible_from, kind, multiply,
};

const DRAGS: AnOperationDeclaresWhatItProduces = AnOperationDeclaresWhatItProduces::witness();

#[test]
fn the_drag_filter_claim_evaluates() {
    let _ = DRAGS;
}

#[test]
fn every_kind_declares_both_sides_of_every_socket() {
    for kind in KINDS {
        assert!(!kind.outputs.is_empty(), "{} produces nothing", kind.name);
        assert!(!kind.inputs.is_empty(), "{} accepts nothing", kind.name);
        // the Blender target is a node family this crate has checked
        let idname = blender::idname(&kind).expect("every declared kind draws in Blender");
        assert!(idname.starts_with("FunctionNode") || idname.starts_with("ShaderNode"));
        for socket in kind.inputs.iter().chain(kind.outputs) {
            assert!(
                !socket.name.is_empty(),
                "{} has an unnamed socket",
                kind.name
            );
            assert!(blender::socket(socket.connector).starts_with("NodeSocket"));
        }
    }
}

#[test]
fn dragging_off_a_number_offers_every_kind() {
    let offered = compatible_from(Differentiate::KIND);

    assert!(offered.contains(&Add::KIND));
    assert!(offered.contains(&Multiply::KIND));
    assert!(Differentiate::KIND.feeds(Add::KIND));
    assert_eq!(offered.len(), KINDS.len());
}

#[test]
fn a_graph_built_from_kinds_can_answer_the_question() {
    let mut graph = Graph::default();
    let first = graph.push_kind(Differentiate::KIND);
    let second = graph.push_kind(Add::KIND);
    assert!(graph.compatible_after(first).contains(&Add::KIND));
    // the node carries its declared socket, so the list has one entry and not two
    assert_eq!(graph.nodes()[first as usize].inputs.len(), 1);
    // wiring sets the source rather than adding a socket
    graph
        .feed(
            second,
            "a",
            Source::Back {
                node: first,
                port: 0,
            },
        )
        .expect("a backwards link");
    assert_eq!(
        graph.nodes()[second as usize].inputs.len(),
        2,
        "a math node takes two"
    );
    assert!(matches!(
        graph.nodes()[second as usize].inputs[0].source,
        Source::Back { .. }
    ));
}

/// The graph stores the **protocol** name; the target is applied at the boundary, so a second dialect is a spelling
/// function and not a second kind.
#[test]
fn the_graph_is_protocol_and_the_export_is_the_target() {
    let mut graph = Graph::default();
    graph.push_kind(Differentiate::KIND);
    assert_eq!(graph.nodes()[0].kind, "differentiate");
    assert_eq!(
        kind("differentiate").map(|kind| kind.name),
        Some("differentiate")
    );

    let spelled = graph.spelled(blender::idname).expect("Blender builds this");
    assert_eq!(spelled.nodes()[0].kind, "FunctionNodeDifferentiate");

    // a kind nobody declares is refused by name rather than written as a phantom node
    let mut odd = Graph::default();
    odd.push("imaginary");
    let refused = odd.spelled(blender::idname).unwrap_err();
    assert!(refused.contains("imaginary"), "{refused}");
}

/// The row is **derived from the definition**: the parameters are the inputs, the return is the output, and the
/// only thing written down is the target's socket names. If `add` changed its types, this would fail.
#[test]
fn the_row_is_derived_from_the_definition() {
    // the body is the node's meaning, so it is worth checking on its own
    assert_eq!(add(2.0, 3.0), 5.0);
    assert_eq!(multiply(2.0, 3.0), 6.0);

    let add = Add::KIND;
    assert_eq!(add.inputs.len(), 2);
    assert_eq!(add.inputs[0], Socket::new("a", Connector::Float));
    assert_eq!(add.inputs[1], Socket::new("b", Connector::Float));
    assert_eq!(add.outputs.len(), 1);
    assert_eq!(add.outputs[0], Socket::new("value", Connector::Float));
}

/// The target lives on the **marker**, not on the row: the two arithmetic kinds are the same Blender node, and the
/// visitor is the one place a protocol name becomes one.
#[test]
fn the_marker_carries_the_target() {
    use maph::ir::{BlenderNode, ToBlenderNode};

    assert_eq!(
        <Differentiate as ToBlenderNode>::NODE,
        BlenderNode::Native("FunctionNodeDifferentiate")
    );
    assert_eq!(
        <Add as ToBlenderNode>::NODE,
        BlenderNode::Native("ShaderNodeMath")
    );
    assert_eq!(
        <Multiply as ToBlenderNode>::NODE,
        BlenderNode::Native("ShaderNodeMath")
    );
    assert_eq!(blender::idname(&Add::KIND), Some("ShaderNodeMath"));
}

#[test]
fn the_connector_set_is_closed_and_distinct() {
    let mut names: Vec<&str> = maph::nodegraph::Connector::ALL
        .iter()
        .map(|connector| blender::socket(*connector))
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(
        names.len(),
        maph::nodegraph::Connector::ALL.len(),
        "two connectors share a socket type"
    );
}
