//! The order rules, checked over many triples while compiling.
//!
//! They cannot be *derived* — a blanket impl would overlap every structural
//! one — so what is checked instead is that the impls agree with each other.

use proofcarry::binary::{
    AtMost, Plus, assert_at_most_plus_preserved, assert_at_most_transitive, number,
};

/// `a ≤ b ≤ c` should already give `a ≤ c`.
const fn chain<A, B, C>()
where
    A: AtMost<B>,
    B: AtMost<C>,
    A: AtMost<C>,
{
}

/// And adding a constant on both sides should keep the order.
const fn preserved<A, B, C>()
where
    A: AtMost<B>,
    A: Plus<C>,
    B: Plus<C>,
    <A as Plus<C>>::Output: AtMost<<B as Plus<C>>::Output>,
{
}

macro_rules! rules {
    ($($a:literal, $b:literal, $c:literal;)*) => {
        $(
            const _: () = chain::<number!($a), number!($b), number!($c)>();
            const _: () = preserved::<number!($a), number!($b), number!($c)>();
        )*
    };
}

rules! {
    0, 0, 0;
    0, 1, 2;
    1, 1, 1;
    1, 5, 9;
    2, 2, 7;
    3, 8, 8;
    4, 4, 4;
    5, 6, 7;
    7, 7, 12;
    8, 15, 31;
    1, 15, 16;
    16, 17, 18;
}

#[test]
fn the_rules_are_callable() {
    assert_at_most_transitive::<number!(1), number!(5), number!(9)>();
    assert_at_most_plus_preserved::<number!(2), number!(5), number!(7)>();
}
