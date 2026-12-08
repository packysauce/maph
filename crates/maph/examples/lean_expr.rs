//! Print a Lean `Expr` graph for a small statement.
//!
//! Run with:
//!
//! ```text
//! cargo run -q -p maph --example lean_expr > /tmp/expr.json
//! lean --run lean/sources/ExprShim.lean /tmp/expr.json
//! ```

use maph::formula::Graph;
use maph::lean_expr::to_expr;

const REFLEXIVE: Graph<'static> = maph_macros::formula!(forall n, n = n);

fn main() {
    let graph = to_expr(&REFLEXIVE).expect("the statement is serializable");
    println!("{}", graph.to_json().expect("the graph serializes"));
}
