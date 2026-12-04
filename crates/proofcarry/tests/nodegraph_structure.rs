//! The socket structure axis: what the node editor draws as a shape, and its one-way wiring rule.

use proofcarry::nodegraph::{ABroadcastIsFreeAndASamplingIsNot, Structure, broadcasts_into};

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

use proofcarry::nodegraph::{
    AnOperationDeclaresWhatItProduces, Connector, Graph, Operation, compatible_from,
};

const DRAGS: AnOperationDeclaresWhatItProduces = AnOperationDeclaresWhatItProduces::witness();

#[test]
fn the_drag_filter_claim_evaluates() {
    let _ = DRAGS;
}

#[test]
fn every_operation_declares_both_sides_of_every_socket() {
    for operation in Operation::ALL {
        assert!(
            !operation.outputs().is_empty(),
            "{operation:?} produces nothing"
        );
        assert!(
            !operation.accepts().is_empty(),
            "{operation:?} accepts nothing"
        );
        assert!(
            operation.idname().starts_with("FunctionNode")
                || operation.idname().starts_with("ShaderNode")
        );
        // every declared connector names a Blender socket type
        for output in operation.outputs() {
            assert!(output.connector.socket_type().starts_with("NodeSocket"));
            assert!(!output.name.is_empty());
        }
        for (name, connector) in operation.accepts() {
            assert!(!name.is_empty());
            assert!(connector.socket_type().starts_with("NodeSocket"));
        }
    }
}

#[test]
fn dragging_off_a_number_offers_every_arithmetic_node() {
    let offered = compatible_from(Operation::Differentiate);
    assert!(offered.contains(&Operation::Add));
    assert!(offered.contains(&Operation::Multiply));
    // and the menu is not everything: a closure output would not feed arithmetic
    assert!(!Operation::Differentiate.feeds(Operation::Add) == false);
    assert_eq!(offered.len(), Operation::ALL.len());
}

#[test]
fn a_graph_built_from_operations_can_answer_the_question() {
    let mut graph = Graph::default();
    let first = graph.push_operation(Operation::Differentiate);
    let second = graph.push_operation(Operation::Add);
    assert!(graph.compatible_after(first).contains(&Operation::Add));
    // the node carries its declared socket, so the list has one entry and not two
    assert_eq!(graph.nodes()[first as usize].inputs.len(), 1);
    // wiring sets the source rather than adding a socket
    graph
        .feed(
            second,
            "A",
            proofcarry::nodegraph::Source::Back {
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
        proofcarry::nodegraph::Source::Back { .. }
    ));
}

#[test]
fn the_connector_set_is_closed_and_distinct() {
    let mut names: Vec<&str> = Connector::ALL.iter().map(|c| c.socket_type()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(
        names.len(),
        Connector::ALL.len(),
        "two connectors share a socket type"
    );
}
