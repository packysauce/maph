//! Which claims can refuse, and which cannot.
//!
//! A claim in this crate is a `const fn witness()` that either answers or panics. The
//! interesting question is not "does it compile" but **"is there any input that makes
//! it refuse, for a mathematical reason?"** This file answers it by trying inputs and
//! recording what happens.
//!
//! Three kinds, and they are not equally strong:
//!
//! | kind | refuses | worth what |
//! |---|---|---|
//! | gate | a real input, for a real reason | a check |
//! | degenerate-only | only a malformed input (`N = 0`) | a guard rail |
//! | never | nothing | a verification, or a combinator |
//!
//! A gate that only rejects `N = 0` is not checking the mathematics. It is checking
//! that nobody asked a question with no content. Both are useful; they are not the
//! same, and a reader should be able to tell which one they are holding.

use std::panic::{AssertUnwindSafe, catch_unwind};

use maph::character::{
    ChiFourAt, ModFourMultiplicative, Multiplicative, MultiplicativeOnCircle, Orthogonal,
    SameValue, SumsToTotient,
};
use maph::index::Index;
use maph::interval::SignChange;
use maph::leibniz::ShrinkingPair;
use maph::ratio::RootBound;
use maph::roots::RootsSumToZero;
use maph::symbol::{EulerTurn, ExpTurn, GammaAtWhole, TrivialZero, UnitModulus};

fn refuses(body: impl FnOnce()) -> bool {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let answer = catch_unwind(AssertUnwindSafe(body)).is_err();
    std::panic::set_hook(previous);
    answer
}

/// Try a claim at one set of parameters and print what it did.
macro_rules! probe {
    ($name:expr, $($body:tt)*) => {{
        let refused = refuses(|| { let _ = $($body)*; });
        println!("{:<52} {}", $name, if refused { "REFUSES" } else { "accepts" });
        refused
    }};
}

#[test]
fn the_audit() {
    println!();
    println!("--- gates: refuse a real input for a real reason ---");
    // one root is just 1, which does not sum to zero
    assert!(probe!(
        "RootsSumToZero<1> (one root is 1)",
        RootsSumToZero::<1>::witness()
    ));
    assert!(!probe!("RootsSumToZero<2>", RootsSumToZero::<2>::witness()));

    // -2k with k = 0 is the point s = 0, not a trivial zero
    assert!(probe!(
        "TrivialZero<Index<0>>",
        TrivialZero::<Index<0>>::witness()
    ));
    assert!(!probe!(
        "TrivialZero<Index<1>>",
        TrivialZero::<Index<1>>::witness()
    ));

    // p = 1 has no Euler factor at all
    assert!(probe!("EulerTurn<1>", EulerTurn::<1>::witness()));
    assert!(!probe!("EulerTurn<2>", EulerTurn::<2>::witness()));

    // chi(3) is -1, so claiming 1 must be refused
    assert!(probe!(
        "ChiFourAt<3, 0> (wrong value)",
        ChiFourAt::<3, 0>::witness()
    ));
    assert!(!probe!("ChiFourAt<3, 2>", ChiFourAt::<3, 2>::witness()));
    // and there is no value at all on an even argument
    assert!(probe!(
        "ChiFourAt<2, 0> (off the circle)",
        ChiFourAt::<2, 0>::witness()
    ));

    // the total at 3 is zero, not two
    assert!(probe!(
        "Orthogonal<3, 2> (wrong total)",
        Orthogonal::<3, 2>::witness()
    ));
    assert!(!probe!("Orthogonal<3, 0>", Orthogonal::<3, 0>::witness()));

    // a totient claim with the wrong total
    assert!(refuses(|| {
        SumsToTotient::<4, 99>::witness();
    }));

    println!();
    println!("--- degenerate-only: the mathematics never fails ---");
    // every rational turn closes; only N = 0 is refused, and N = 0 has no content
    assert!(probe!(
        "ExpTurn<0, 0> (malformed)",
        ExpTurn::<0, 0>::witness()
    ));
    assert!(!probe!("ExpTurn<4, 3>", ExpTurn::<4, 3>::witness()));
    assert!(!probe!("ExpTurn<7, 5>", ExpTurn::<7, 5>::witness()));

    // likewise the modulus: every point is on the circle once the turn is defined
    assert!(probe!(
        "UnitModulus<0, 0> (malformed)",
        UnitModulus::<0, 0>::witness()
    ));
    assert!(!probe!("UnitModulus<4, 3>", UnitModulus::<4, 3>::witness()));

    // the pairs shrink for every k >= 1
    assert!(probe!(
        "ShrinkingPair<0> (no previous pair)",
        ShrinkingPair::<0>::witness()
    ));
    assert!(!probe!("ShrinkingPair<1>", ShrinkingPair::<1>::witness()));
    assert!(!probe!("ShrinkingPair<9>", ShrinkingPair::<9>::witness()));

    // a sign change needs adjacent integers; the analysis is cited, not checked
    assert!(probe!(
        "SignChange<14, 16> (not adjacent)",
        SignChange::<14, 16>::cited()
    ));
    assert!(!probe!("SignChange<14, 15>", SignChange::<14, 15>::cited()));

    println!();
    println!("--- gates continued: exactly one accepted value ---");
    probe!("RootBound<1, 4> (margin 1/4)", RootBound::<1, 4>::witness());
    probe!("RootBound<1, 1> (margin 1)", RootBound::<1, 1>::witness());
    probe!("RootBound<1, 2> (margin 1/2)", RootBound::<1, 2>::witness());

    println!();
    println!("--- never: same number computed twice, or nothing at all ---");
    // the recurrence and the factorial are the same number by construction
    assert!(!probe!("GammaAtWhole<6>", GammaAtWhole::<6>::witness()));
    // multiplicativity holds for every pair
    assert!(!probe!(
        "Multiplicative<7, 3, 5>",
        Multiplicative::<7, 3, 5>::witness()
    ));
    assert!(!probe!(
        "ModFourMultiplicative<3, 3>",
        ModFourMultiplicative::<3, 3>::witness()
    ));
    assert!(!probe!(
        "MultiplicativeOnCircle<3, 7>",
        MultiplicativeOnCircle::<3, 7>::witness()
    ));
    // and SameValue only guards the two values the character can take
    assert!(probe!(
        "SameValue<1> (not a value)",
        SameValue::<1>::witness()
    ));
    assert!(!probe!("SameValue<2>", SameValue::<2>::witness()));

    // RootBound accepts exactly one margin, so it belongs with the gates
    assert!(refuses(|| {
        RootBound::<1, 4>::witness();
    }));
    assert!(refuses(|| {
        RootBound::<1, 1>::witness();
    }));
    assert!(!refuses(|| {
        RootBound::<1, 2>::witness();
    }));
    assert!(!refuses(|| {
        RootBound::<2, 4>::witness();
    }));
}

#[test]
fn the_tower_is_a_one_way_valve_type_to_value_only() {
    use maph::binary::Shape;
    use maph_macros::number;

    // type -> value: reading a type's number is free and total
    assert_eq!(<number!(0)>::COUNT, 0);
    assert_eq!(<number!(4)>::COUNT, 4);
    assert_eq!(<number!(9)>::COUNT, 9);

    // value -> type: refused at the definition, not at a call site. The `compile_fail`
    // doctest on `binary::Shape` is the test; this one records why the crate is built the
    // way it is: every gate that needs a computed shape states the shape and checks the
    // numbers, because the type cannot be computed from them.
    //
    // So the arithmetic that could not become a type stays a value, and the two agree
    // here — by the compiler's count, not ours.
    assert_eq!(2 * <number!(4)>::COUNT + 1, <number!(9)>::COUNT);
    let _ = core::marker::PhantomData::<number!(4)>;
}
