//! A typed binder and a typed call, without a name string in the IR.

use maph::expr::Re;
use maph::formula::{Graph, Lean};

const TYPED: Graph<'static> = maph_macros::formula!(forall rho : Complex, Re(rho) = Re(rho));

#[test]
fn the_binder_and_the_call_carry_their_types() {
    assert_eq!(
        TYPED.render(&mut Lean::claim()).unwrap(),
        "∀ rho : Complex, Re rho = Re rho"
    );
}
