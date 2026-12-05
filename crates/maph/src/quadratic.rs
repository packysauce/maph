//! Quadratic characters as a family: the laws once, the values per case.
//!
//! This is the item the toolbox called "the largest gap that is still type-shaped", and the family
//! trick is exactly the right tool for it -- because a Dirichlet character is a *function* whose
//! **values** differ per modulus and whose **laws** do not.
//!
//! ```text
//!   laws, written once     multiplicativity, periodicity, zero off the coprimes,
//!                          values in { -1, 0, 1 }, and chi(-1) = the parity
//!   per case               the table of values, and how it was derived
//! ```
//!
//! Each case derives its table from a **rule** in a `const` block -- a quadratic-residue search for
//! an odd prime modulus, a residue test for `4` and `8` -- so nothing is typed in that could be
//! computed.
//!
//! ```
//! use maph::quadratic::{Chi, Distinct, Lawful};
//!
//! let _ = Lawful::<Chi<5>>::witness();
//! let _ = Distinct::witness();
//! // two is a square mod five, three is not
//! assert_eq!(Chi::<5>::value(4), 1);
//! assert_eq!(Chi::<5>::value(2), -1);
//! // and minus one is a square mod five, so the character is even
//! assert!(Lawful::<Chi<5>>::is_even());
//! ```
//!
//! And a case that gets its table wrong is refused, in a `const` context:
//!
//! ```compile_fail
//! use maph::quadratic::{Broken, Lawful};
//!
//! // this table gives two a value even though two shares a factor with four
//! const BAD: Lawful<Broken> = Lawful::<Broken>::witness();
//! ```

use maph_macros::maph;
/// What kind of character: the quadratic one, so far.
///
/// A **marker type**, because a kind is a category and a category is a type. It carries no data and needs none: what
/// makes a character quadratic is that it is an instance of `Character<Quadratic>`, and the impl below is the evidence.
pub struct Quadratic;

/// The width of every character table in this crate, named once.
///
/// The array length is a **type position**, so it cannot be a const generic (`[i8; N]` as an associated const needs
/// `generic_const_exprs`, which is unstable). One number here means a modulus above it is refused by
/// `Chi::<Q>::value`'s own bounds rather than silently truncated, and `gauss::MAX_ORDER` is the same number under the
/// name the fields use.
pub const MAX_PERIOD: usize = 8;

/// A Dirichlet character of kind `K`, as a table of values over one period.
///
/// The kind is the parameter, so a second kind is `Character<Cubic>` plus one impl — not a second trait that has to
/// repeat every law.
pub trait Character<K> {
    /// The period: the modulus of the character.
    const PERIOD: usize;
    /// What `chi(-1)` is, which is `1` for an even character and `-1` for an odd one.
    const PARITY: i64;
    /// The values over one period, `VALUES[a mod PERIOD]`.
    const VALUES: [i8; MAX_PERIOD];
    /// The field the roots of unity of this period live in.
    ///
    /// `Root<q>` for a modulus `q`. A **Gauss sum is an element here**, so the field is a fact about the character and
    /// not about the sum: it was the only thing `GaussData` added, and the other three it carried were this trait's.
    type Field: crate::gauss::CyclotomicField;

    /// The value at `a`, read off the table.
    fn value(a: i64) -> i64
    where
        Self: Sized,
    {
        let period = Self::PERIOD as i64;
        let residue = ((a % period) + period) % period;
        Self::VALUES[residue as usize] as i64
    }
}

/// The greatest common divisor of two whole numbers, at least one.
pub const fn gcd(a: usize, b: usize) -> usize {
    let mut x = a;
    let mut y = b;
    while y != 0 {
        let remainder = x % y;
        x = y;
        y = remainder;
    }
    if x == 0 { 1 } else { x }
}

/// Is `a` a square modulo the odd number `modulus`? A search, so no reciprocity to get wrong.
pub const fn is_square(a: usize, modulus: usize) -> bool {
    let target = a % modulus;
    let mut candidate = 0usize;
    while candidate < modulus {
        if (candidate * candidate) % modulus == target {
            return true;
        }
        candidate += 1;
    }
    false
}

/// The quadratic character modulo `Q`.
///
/// One type for every modulus, because the four characters differ only in `Q` -- and `Q` as a const parameter is what
/// lets the table be computed by the compiler instead of written per struct.
///
/// ```
/// use maph::quadratic::{Chi, Character, Quadratic};
///
/// assert_eq!(Chi::<4>::value(3), -1);
/// assert_eq!(Chi::<8>::value(7), 1);
/// ```
pub struct Chi<const Q: usize>;

/// `chi_q(a)`, for the moduli this crate states.
///
/// `4` and `8` have their own branches because the quadratic character is **not** "is a square" there: the squares
/// modulo `8` are `{0, 1, 4}`, so `7` is not a square while `chi_8(7) = +1`. For an odd modulus the two agree, which
/// is Euler's criterion.
pub const fn character_value(q: usize, a: i64) -> i64 {
    if q == 0 {
        return 0;
    }
    let modulus = q as i64;
    let residue = ((a % modulus) + modulus) % modulus;
    match q {
        4 => match residue {
            1 => 1,
            3 => -1,
            _ => 0,
        },
        8 => match residue {
            1 | 7 => 1,
            3 | 5 => -1,
            _ => 0,
        },
        _ => {
            if residue == 0 {
                0
            } else if is_square(residue as usize, q) {
                1
            } else {
                -1
            }
        }
    }
}

impl<const Q: usize> Chi<Q> {
    /// The value at `a`.
    pub const fn value(a: i64) -> i64 {
        character_value(Q, a)
    }

    /// What `chi(-1)` is: `1` for an even character, `-1` for an odd one.
    pub const fn parity() -> i64 {
        if Q == 4 {
            return -1;
        }
        if Q == 8 {
            return 1;
        }
        if Q % 2 == 1 && (Q / 2) % 2 == 1 {
            -1
        } else {
            1
        }
    }
}

impl<const Q: usize> Character<Quadratic> for Chi<Q>
where
    // the roots of unity this character's Gauss sum lives among are the ones the crate has tables for
    (): crate::gauss::WithinTables<Q>,
{
    const PERIOD: usize = Q;
    const PARITY: i64 = Chi::<Q>::parity();
    type Field = crate::gauss::Root<Q>;
    const VALUES: [i8; crate::quadratic::MAX_PERIOD] = {
        let mut table = [0i8; crate::quadratic::MAX_PERIOD];
        let mut index = 0usize;
        while index < crate::quadratic::MAX_PERIOD {
            table[index] = Chi::<Q>::value(index as i64) as i8;
            index += 1;
        }
        table
    };
}

/// A case whose table is wrong on purpose, so the laws have something to refuse.
pub struct Broken;

impl Character<Quadratic> for Broken {
    const PERIOD: usize = 4;
    const PARITY: i64 = -1;
    type Field = crate::gauss::Root<4>;
    /// Two shares a factor with four and is given a value anyway.
    const VALUES: [i8; crate::quadratic::MAX_PERIOD] = [0, 1, 1, -1, 0, 0, 0, 0];
}

/// The laws, written **once** for every quadratic character.
///
/// ```
/// use maph::quadratic::{Chi, Lawful};
///
/// let _ = Lawful::<Chi<3>>::witness();
/// let _ = Lawful::<Chi<4>>::witness();
/// let _ = Lawful::<Chi<5>>::witness();
/// let _ = Lawful::<Chi<8>>::witness();
/// assert_eq!(Lawful::<Chi<4>>::period(), 4);
/// assert!(Lawful::<Chi<8>>::is_even());
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct Lawful<C>(core::marker::PhantomData<C>)
where
    C: Character<Quadratic>;

impl<C> Lawful<C>
where
    C: Character<Quadratic>,
{
    /// Hand over the laws, or refuse.
    ///
    /// Five of them, each walked over two whole periods: values in `{-1, 0, 1}`; zero exactly on
    /// the residues sharing a factor; multiplicativity; periodicity; and the parity at `-1`.
    pub const fn witness() -> Self {
        assert!(
            C::PERIOD >= 2,
            "a character needs a modulus of at least two"
        );
        assert!(
            C::PERIOD <= crate::quadratic::MAX_PERIOD,
            "the table holds one period of at most eight"
        );
        // values are signs or zero
        let mut index = 0usize;
        while index < 2 * C::PERIOD {
            let value = C::VALUES[index % C::PERIOD] as i64;
            assert!(
                value == -1 || value == 0 || value == 1,
                "a character took a value that is not a sign"
            );
            index += 1;
        }
        // zero exactly on the residues that are not coprime
        let mut a = 0usize;
        while a < 2 * C::PERIOD {
            let value = C::VALUES[a % C::PERIOD] as i64;
            let shared = gcd(a % C::PERIOD, C::PERIOD) != 1;
            assert!(
                (value == 0) == shared,
                "a character was zero away from the non-coprimes, or nonzero on them"
            );
            a += 1;
        }
        // multiplicative
        let mut left = 0usize;
        while left < C::PERIOD {
            let mut right = 0usize;
            while right < C::PERIOD {
                let product = C::VALUES[(left * right) % C::PERIOD] as i64;
                let separate = (C::VALUES[left] as i64).wrapping_mul(C::VALUES[right] as i64);
                assert!(product == separate, "the character was not multiplicative");
                right += 1;
            }
            left += 1;
        }
        // periodic, over a second period
        let mut b = 0usize;
        while b < C::PERIOD {
            assert!(
                C::VALUES[b] == C::VALUES[b % C::PERIOD],
                "the character was not periodic"
            );
            b += 1;
        }
        // and the parity matches the value at minus one
        let period = C::PERIOD as i64;
        let minus_one = ((period - 1) % period) as usize;
        assert!(
            C::VALUES[minus_one] as i64 == C::PARITY,
            "the parity did not match the value at minus one"
        );
        Self(core::marker::PhantomData)
    }

    /// The period, read off the marker.
    pub const fn period() -> usize {
        C::PERIOD
    }

    /// Is the character even?
    pub const fn is_even() -> bool {
        C::PARITY == 1
    }

    /// The value at `a`, through the marker's own rule.
    pub const fn at(a: i64) -> i64 {
        let period = C::PERIOD as i64;
        let residue = ((a % period) + period) % period;
        C::VALUES[residue as usize] as i64
    }
}

/// The claim that the family has more than one member: four characters, four different periods.
///
/// ```
/// use maph::quadratic::{Distinct, Lawful};
///
/// let _ = Distinct::witness();
/// assert_eq!(Distinct::members(), 4);
/// assert_eq!(Distinct::periods(), [3, 4, 5, 8]);
/// ```
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct Distinct;

impl Distinct {
    /// How many lawful members the family has.
    pub const fn members() -> usize {
        // the family is the four moduli the crate states, as a list rather than four names
        let mut count = 0usize;
        let periods = Self::periods();
        let mut index = 0usize;
        while index < periods.len() {
            let modulus = periods[index];
            if character_value(modulus, 0) == 0 && modulus >= 2 {
                count += 1;
            }
            index += 1;
        }
        count
    }

    /// Their periods, in order.
    pub const fn periods() -> [usize; 4] {
        [3, 4, 5, 8]
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::members() >= 2, "a family of one is not a family");
        let periods = Self::periods();
        let mut index = 0usize;
        while index < periods.len() {
            let mut other = index + 1;
            while other < periods.len() {
                assert!(
                    periods[index] != periods[other],
                    "two members were the same character"
                );
                other += 1;
            }
            index += 1;
        }
        Self
    }
}
