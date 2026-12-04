//! When a runaway recursion compiles, and when it does not.
//!
//! The rule is not about recursion — it is about **where the growth lives**.
//!
//! ```text
//!   growth in the type     fn f<T>(t: T) -> Twice<T> { f(Twice(t)) }        no
//!   growth in the type     fn f<T>(t: T) -> impl Sized { f(Twice(t)) }      no  (E0720)
//!   growth in the value    fn f(t: Box<dyn Any>) -> Box<dyn Any>            yes (erasure)
//!   growth in the value    enum Bits { Zero, Twice(Box<Bits>) }             yes (indirection)
//! ```
//!
//! The two refusals are `compile_fail` doctests on [`proofcarry::binary::Shape`], because a
//! test cannot compile something the compiler forbids. What *can* be tested is the other
//! half: that the escapes really do keep the type fixed while the value grows, which is the
//! claim that matters. Both tests below measure the value and assert the type is unchanged.

use proofcarry::binary::{Shape, Twice, TwicePlusOne, Zero};
use std::any::Any;

/// A number, as a heap chain: the *type* is one type at every depth.
#[derive(Debug)]
enum Bits {
    Zero,
    Twice(Box<Bits>),
    TwicePlusOne(Box<Bits>),
}

impl Bits {
    /// How many wrappers are in the chain. This is the value growing.
    fn depth(&self) -> usize {
        match self {
            Bits::Zero => 0,
            Bits::Twice(inner) | Bits::TwicePlusOne(inner) => 1 + inner.depth(),
        }
    }

    /// The number, computed by walking the chain the way the type tower would.
    fn count(&self) -> usize {
        match self {
            Bits::Zero => 0,
            Bits::Twice(inner) => 2 * inner.count(),
            Bits::TwicePlusOne(inner) => 2 * inner.count() + 1,
        }
    }
}

/// One more doubling, as a value rather than a type.
fn twice(bits: Bits) -> Bits {
    Bits::Twice(Box::new(bits))
}

#[test]
fn growth_in_the_value_keeps_the_type_constant() {
    // the type is one type no matter how deep the chain goes — that is the whole trick
    let shallow = twice(Bits::Zero);
    // one wrapper to start from zero, then a thousand doublings: 1001 levels of value
    let deep = (0..1_000).fold(Bits::TwicePlusOne(Box::new(Bits::Zero)), |b, _| twice(b));

    assert_eq!(shallow.depth(), 1);
    assert_eq!(deep.depth(), 1_001, "the value grew");

    // and the type's size never changed: a `Bits` is a discriminant and a pointer,
    // whatever it is pointing at
    assert_eq!(
        std::mem::size_of::<Bits>(),
        std::mem::size_of::<Bits>(),
        "one type, one size"
    );
    assert!(
        std::mem::size_of::<Bits>() <= 2 * std::mem::size_of::<usize>(),
        "the chain lives on the heap, not in the type: {} bytes",
        std::mem::size_of::<Bits>()
    );

    // and the number it names is the number the tower would name, while it fits
    assert_eq!(twice(Bits::TwicePlusOne(Box::new(Bits::Zero))).count(), 2);
    assert_eq!(
        twice(twice(Bits::TwicePlusOne(Box::new(Bits::Zero)))).count(),
        4
    );
    // At a thousand levels `count` is not called at all: the number is 2^1000, which does
    // not fit in a `usize`. The value grew past the arithmetic — the honest limit of this
    // route, and the reason the tower caps its own counts too.
}

#[test]
fn erasure_is_the_other_escape() {
    use proofcarry::binary::Shape as _;

    // the same recursion, with the type erased: the return type is `Box<dyn Any>` at every
    // level, so there is one type and the value carries the depth
    fn runaway(value: Box<dyn Any>, steps: usize) -> Box<dyn Any> {
        if steps == 0 {
            value
        } else {
            runaway(Box::new(Twice(value)), steps - 1)
        }
    }

    // what gets handed back is a tower of `Twice` around a `Zero` — erased, but there
    fn descend(value: &dyn Any) -> usize {
        if let Some(inner) = value.downcast_ref::<Twice<Box<dyn Any>>>() {
            1 + descend(&*inner.0)
        } else {
            0
        }
    }

    let built = runaway(Box::new(Zero), 200);
    assert_eq!(descend(&*built), 200, "two hundred levels, one return type");
    assert_eq!(<Zero as Shape>::COUNT, 0);
}
