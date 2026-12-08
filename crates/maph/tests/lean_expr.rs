//! The formula graph lowers to the Lean `Expr` graph without Lean syntax.

use maph::formula::Graph;
use maph::lean_expr::{to_expr, LeanExprNode};

const REFLEXIVE: Graph<'static> = maph_macros::formula!(forall n, n = n);
const AND: Graph<'static> = maph_macros::formula!(and(1 = 1, 2 = 2));

#[test]
fn a_forall_becomes_a_lean_forall_e_with_a_bvar() {
    let graph = to_expr(&REFLEXIVE).expect("the statement is serializable");
    assert!(matches!(
        &graph.nodes[graph.root],
        LeanExprNode::ForallE { .. }
    ));
    let json = graph.to_json().expect("the graph serializes");
    assert!(json.contains("\"tag\": \"forall_e\""), "{json}");
    assert!(json.contains("\"tag\": \"bvar\""), "{json}");
    assert!(json.contains("\"name\": \"Nat\""), "{json}");
}

#[test]
fn conjunction_is_one_const_application_per_side() {
    let graph = to_expr(&AND).expect("the statement is serializable");
    let json = graph.to_json().expect("the graph serializes");
    assert!(json.contains("\"name\": \"And\""), "{json}");
    assert!(json.contains("\"name\": \"Eq\""), "{json}");
}
