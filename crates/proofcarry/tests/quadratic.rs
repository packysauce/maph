//! Four quadratic characters, one set of laws.

use proofcarry::quadratic::{Character, Chi, Distinct, Lawful, Quadratic, gcd, is_square};

// `Lawful<C>` is generic, so it needs one instantiation per character -- Rust has no loop over types, and that is the
// only reason these lines exist. `Distinct` is **not** generic, so the macro already evaluated it inside the crate;
// naming it here again would be a second evaluation of the same claim in a second crate.
const _: () = {
    let _ = Lawful::<Chi<3>>::witness();
    let _ = Lawful::<Chi<4>>::witness();
    let _ = Lawful::<Chi<5>>::witness();
    let _ = Lawful::<Chi<8>>::witness();
};

#[test]
fn the_values_are_the_known_ones() {
    // the character mod three: 1, -1, 0
    assert_eq!(
        [Chi::<3>::value(0), Chi::<3>::value(1), Chi::<3>::value(2)],
        [0, 1, -1]
    );
    // mod four: 0 on the evens, alternating on the odds
    assert_eq!(
        [
            Chi::<4>::value(0),
            Chi::<4>::value(1),
            Chi::<4>::value(2),
            Chi::<4>::value(3)
        ],
        [0, 1, 0, -1]
    );
    // mod five: the squares are 1 and 4
    assert_eq!(
        [
            Chi::<5>::value(0),
            Chi::<5>::value(1),
            Chi::<5>::value(2),
            Chi::<5>::value(3),
            Chi::<5>::value(4)
        ],
        [0, 1, -1, -1, 1]
    );
    // mod eight: 1 and 7 are the units that are squares
    assert_eq!(
        [
            Chi::<8>::value(1),
            Chi::<8>::value(3),
            Chi::<8>::value(5),
            Chi::<8>::value(7)
        ],
        [1, -1, -1, 1]
    );
}

/// The laws hold, and they hold for **every** character the crate states: values are units or zero, zero falls exactly
/// on the residues sharing a factor, multiplication carries, the table repeats, and the sign at minus one is the
/// parity. Written as a proof generic in `C`, so the body is one copy and each character is one instance.
fn the_laws_hold<C>()
where
    C: Character<Quadratic>,
{
    assert!(
        C::PERIOD >= 2,
        "a character needs a modulus of at least two"
    );
    let period = C::PERIOD as i64;

    let mut a = 0i64;
    while a < 2 * period {
        let value = C::value(a);
        assert!(
            value == -1 || value == 0 || value == 1,
            "a character value left the units and zero"
        );
        // zero on the residues that share a factor, and only there
        assert_eq!(
            value == 0,
            gcd(
                ((a % period) + period) as usize % period as usize,
                C::PERIOD
            ) != 1,
            "the zero of the table is not exactly the non-coprime residues"
        );
        // multiplicativity, and periodicity
        let mut b = 0i64;
        while b < period {
            assert_eq!(C::value(a * b), C::value(a) * C::value(b), "multiplicative");
            b += 1;
        }
        assert_eq!(C::value(a), C::value(a + period), "periodic");
        a += 1;
    }
    // and the parity is the value at minus one
    assert_eq!(C::value(-1), C::PARITY, "chi(-1) is not the stated parity");
}

#[test]
fn the_laws_hold_for_every_member_without_a_special_case() {
    the_laws_hold::<Chi<3>>();
    the_laws_hold::<Chi<4>>();
    the_laws_hold::<Chi<5>>();
    the_laws_hold::<Chi<8>>();
}

#[test]
fn multiplicativity_and_periodicity_by_hand() {
    // multiplication on a couple of the members, checked outside the witness as well
    for left in 0..8i64 {
        for right in 0..8i64 {
            let product = Chi::<8>::value(left * right);
            let separate = Chi::<8>::value(left) * Chi::<8>::value(right);
            assert_eq!(product, separate, "{left} * {right}");
        }
    }
    // periodic, including for negative arguments
    assert_eq!(Chi::<5>::value(-1), Chi::<5>::value(4));
    assert_eq!(Chi::<5>::value(-2), Chi::<5>::value(3));
    assert_eq!(Chi::<4>::value(-1), Chi::<4>::value(3));
}

#[test]
fn the_family_is_not_a_singleton() {
    assert_eq!(Distinct::members(), 4);
    assert_eq!(Distinct::periods(), [3, 4, 5, 8]);
}

#[test]
fn the_rules_are_rules() {
    // the search behind the prime-modulus characters
    assert!(is_square(4, 5) && is_square(1, 5));
    assert!(!is_square(2, 5));
    assert_eq!(gcd(2, 4), 2);
    assert_eq!(gcd(3, 5), 1);
    // and the tables were built from those rules, not typed
    assert_eq!(<Chi<5> as Character<Quadratic>>::VALUES[4], 1);
    assert_eq!(<Chi<5> as Character<Quadratic>>::VALUES[2], -1);
}
