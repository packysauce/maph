//! A JSON Schema is a node graph: `$ref` is identity, and a recursive `$ref` is a loop.

use proofcarry::nodegraph::{
    Graph, NotABackwardLink, Source, TheNumberingExistsExactlyWhenThereIsNoCycle,
    ThePictureIsTheSpanningTree, has_a_numbering, is_recursive, points_backwards,
};

const PICTURE: ThePictureIsTheSpanningTree<6, 9> = ThePictureIsTheSpanningTree::<6, 9>::witness();
const TREE: ThePictureIsTheSpanningTree<4, 3> = ThePictureIsTheSpanningTree::<4, 3>::witness();
const ACYCLIC: TheNumberingExistsExactlyWhenThereIsNoCycle =
    TheNumberingExistsExactlyWhenThereIsNoCycle::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (PICTURE, TREE, ACYCLIC);
}

#[test]
fn the_picture_keeps_a_spanning_tree_and_drops_the_rest() {
    // six nodes and nine edges: five links drawn, four obligations dropped
    assert_eq!(ThePictureIsTheSpanningTree::<6, 9>::drawn(), 5);
    assert_eq!(ThePictureIsTheSpanningTree::<6, 9>::omitted(), 4);
    // a tree loses nothing, because it had nothing to lose
    assert_eq!(ThePictureIsTheSpanningTree::<4, 3>::omitted(), 0);
    for edges in 3..=10usize {
        let drawn = ThePictureIsTheSpanningTree::<4, 4>::drawn();
        let _ = (drawn, edges);
    }
}

#[test]
fn a_numbering_exists_exactly_when_there_is_no_cycle() {
    // exhaustive over every three-reference table on three definitions
    for code in 0..729usize {
        let mut digits = [0usize; 6];
        let mut rest = code;
        for digit in digits.iter_mut() {
            *digit = rest % 3;
            rest /= 3;
        }
        let table = [
            (digits[0], digits[1]),
            (digits[2], digits[3]),
            (digits[4], digits[5]),
        ];
        assert_eq!(
            is_recursive(&table, 3),
            !has_a_numbering(&table, 3),
            "the closure and the peel disagreed"
        );
    }
}

#[test]
fn a_recursive_schema_cannot_be_drawn() {
    // the chain draws
    assert!(points_backwards(&[(0, 1), (1, 2), (2, 3)]));
    // the triangle cannot, so no picture of the planes graph exists
    assert!(!points_backwards(&[(0, 1), (1, 2), (2, 0)]));
    // and a definition that refs itself is the smallest unwritable case
    assert!(is_recursive(&[(0, 0)], 1));
}

#[test]
fn the_graph_refuses_a_forward_link_at_run_time_too() {
    let mut graph = Graph::default();
    let first = graph.push("ShaderNodeValue");
    let second = graph.push("ShaderNodeMath");
    assert_eq!(
        graph.feed(
            second,
            "Value",
            Source::Back {
                node: first,
                port: 0
            }
        ),
        Ok(())
    );
    assert_eq!(
        graph.feed(
            first,
            "Value",
            Source::Back {
                node: second,
                port: 0
            }
        ),
        Err(NotABackwardLink)
    );
    assert_eq!(graph.links(), 1);
}
