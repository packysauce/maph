//! The `formula!` front end writes the math in the ideal format and lands it in the const IR.

use maph::expr::IsPrime;
use maph::formula::{Graph, Lean, Tex, Typst};

const REFLEXIVE: Graph<'static> = maph_macros::formula!(forall n, n + 0 = n);
const PRIME: Graph<'static> = maph_macros::formula!(and(isPrime(7), 7 % 4 = 3));

#[test]
fn the_ideal_format_lowers_to_the_graph_and_renders() {
    assert_eq!(
        REFLEXIVE.nodes[REFLEXIVE.root as usize].ty,
        maph::formula::Ty::Prop,
        "the root of a forall is a proposition"
    );
    assert_eq!(
        REFLEXIVE.render(&mut Lean::claim()).unwrap(),
        "∀ n : Nat, (n + 0) = n"
    );
    assert_eq!(
        PRIME.render(&mut Lean::claim()).unwrap(),
        "(isPrime 7 ∧ (7 % 4) = 3)"
    );
    assert_eq!(
        PRIME.render(&mut Tex).unwrap(),
        "(\\operatorname{isPrime}(7) \\land (7 \\bmod 4) = 3)"
    );
    assert_eq!(
        PRIME.render(&mut Typst).unwrap(),
        "(op(\"isPrime\")(7) and (7 mod 4) = 3)"
    );
}
