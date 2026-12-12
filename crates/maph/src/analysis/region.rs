//! Regions with no zeros in them, built rather than assumed.
//!
//! The classical zero-free region says `zeta(s)` has no zeros with
//!
//! ```text
//! Re(s)  >  1 - 1/(6 log |t|)
//! ```
//!
//! and every account of it rests on a piece of trigonometry so small it looks like a
//! trick:
//!
//! ```text
//! 3 + 4 cos(theta) + cos(2 theta)  =  2 (1 + cos theta)^2
//! ```
//!
//! That is not an inequality with a constant to tune. It is an **identity**, and the
//! right-hand side is a square — so it is never negative, and it is zero exactly once,
//! at a half turn. Everything the region needs is in that one line, and this module
//! holds it as coefficients rather than as functions, because coefficients are
//! integers and integers are what this crate can check.
//!
//! # The shape of the construction
//!
//! ```text
//!   the identity          coefficient equality in Z          checked
//!   the height's log      a bit length, not a logarithm      checked
//!   margin under the bound   one integer inequality           checked, and it refuses
//!   Euler product -> region   the step from a square to a
//!                             statement about zeta           cited
//! ```

use crate::binary::bit_length;
use crate::symbol::Rule;
use maph_macros::maph;

/// The trigonometric polynomial `3 + 4c + cos(2 theta)` as coefficients in `c = cos theta`.
///
/// Expanding `cos(2 theta) = 2c^2 - 1` gives `2c^2 + 4c + 2`: degree two, and every
/// coefficient positive.
///
/// ```
/// use maph::region::coefficients;
///
/// assert_eq!(coefficients(), [2, 4, 2]);
/// ```
pub const fn coefficients() -> [i64; 3] {
    // 3 - 1 = 2 constant, 4c linear, 2c^2 from the double angle.
    [2, 4, 2]
}

/// The same polynomial written as `k (c + 1)^2`, as coefficients.
///
/// ```
/// use maph::region::as_a_square;
///
/// assert_eq!(as_a_square(), [2, 4, 2]);
/// ```
pub const fn as_a_square() -> [i64; 3] {
    // k(c + 1)^2 = k c^2 + 2k c + k, with k = 2.
    let k = 2;
    [k, 2 * k, k]
}

/// The claim that the trigonometric polynomial really is a square.
///
/// Coefficients agree one by one, the leading one is positive, and the roots coincide
/// — so the polynomial is non-negative everywhere and zero in exactly one place.
///
/// # What this can and cannot see
///
/// It compares two lists **in `c = cos theta`**, so the step from `cos 2 theta` to `2c^2 - 1` is outside it: that
/// substitution is what the two lists being equal *means*, and it was a comment here until
/// [`the_three_four_one_is_a_square_in_the_real_subfield`](crate::gauss::the_three_four_one_is_a_square_in_the_real_subfield)
/// checked it in `Z[zeta]^+`. That claim is the derivation; this one is the coefficient-level fingerprint of it, kept
/// because it refuses an edit to either list.
///
/// # It cannot refuse
///
/// Every clause is true of the two coefficient lists as written, so nothing makes this
/// fail. Its job is to stop the identity from being *edited*: a change to either list
/// that breaks the square is caught here rather than in an argument three pages later.
///
/// ```
/// use maph::region::IsASquare;
///
/// let _ = IsASquare::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct IsASquare;

impl IsASquare {
    /// Hand over nothing, or refuse.
    pub const fn witness() -> Self {
        let expanded = coefficients();
        let squared = as_a_square();
        assert!(expanded[0] == squared[0], "the quadratic terms differ");
        assert!(expanded[1] == squared[1], "the linear terms differ");
        assert!(expanded[2] == squared[2], "the constant terms differ");
        assert!(squared[0] > 0, "a square needs a positive leading term");
        // k c^2 + 2k c + k has its double root at c = -1: the linear coefficient is
        // twice the constant coefficient divided by the leading one.
        assert!(
            squared[1] == 2 * squared[2],
            "the root is not a double root, so the polynomial changes sign"
        );
        Self
    }
}

/// The claim that, at a given cosine, the polynomial is **strictly** positive.
///
/// The polynomial vanishes exactly at a half turn, where `cos theta = -1`. Everywhere
/// else it is positive, and that "everywhere else" is what makes the argument work: a
/// zero of `zeta` would make the whole product vanish, which the identity forbids.
///
/// ```
/// use maph::region::PositiveAt;
///
/// // a quarter turn has cosine zero, and the polynomial is 2 there
/// let _ = PositiveAt::<0>::witness();
/// // a whole turn has cosine one, and it is 8
/// let _ = PositiveAt::<1>::witness();
/// ```
///
/// ```compile_fail
/// use maph::region::PositiveAt;
/// // at a half turn the polynomial is exactly zero, so it is not positive there
/// const AT_HALF: PositiveAt<-1> = PositiveAt::<-1>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct PositiveAt<const COSINE: i64>;

impl<const COSINE: i64> PositiveAt<COSINE> {
    /// The polynomial at this cosine, in integers.
    pub const fn value() -> i64 {
        let [quadratic, linear, constant] = as_a_square();
        quadratic * COSINE * COSINE + linear * COSINE + constant
    }

    /// Hand over the cosine, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::value() > 0, "the polynomial is not positive here");
        Self
    }
}

/// A region with no zeros in it, above a given height.
///
/// The region is `Re(s) > 1 - MARGIN_N/MARGIN_D` at heights of at least `HEIGHT`, and
/// the claim that it holds is only accepted when the margin is small enough for the
/// height — that is the one place a wrong input is refused.
///
/// # The constraint, and why `log` is a bit length
///
/// The classical bound allows a margin of `1 / (6 log t)`. Multiplying through:
///
/// ```text
/// 6 * margin * log t  <=  1
/// ```
///
/// `log t` is a symbol with rules and no value, so it is replaced by `bit_length(t)`,
/// which counts base two. Since `6 log t = 6 * 0.693 * log2 t = 4.16 * log2 t`, the
/// integer form used here is
///
/// ```text
/// 5 * margin * bit_length(t)  <=  1
/// ```
///
/// and the five is `4.16` rounded **up**, so this gate is the conservative one: a
/// region that passes here also satisfies the classical statement. Rounding the other
/// way would accept margins the argument does not reach, which is the failure mode that
/// matters.
///
/// ```
/// use maph::region::ZeroFree;
///
/// // a margin of one in two hundred, from a height of a million
/// let _region = ZeroFree::<1, 200, 1_000_000>::witness();
/// assert_eq!(ZeroFree::<1, 200, 1_000_000>::boundary(), (199, 200));
/// // and the constraint it had to satisfy, in integers
/// assert!(ZeroFree::<1, 200, 1_000_000>::constraint().0 <= 200);
/// ```
///
/// ```compile_fail
/// use maph::region::ZeroFree;
/// // a margin of one in ten is far too generous for a height of a hundred
/// const TOO_WIDE: ZeroFree<1, 10, 100> = ZeroFree::<1, 10, 100>::witness();
/// ```
///
/// ```compile_fail
/// use maph::region::ZeroFree;
/// // and GRH's half is not reachable by this argument at any height
/// const ON_THE_LINE: ZeroFree<1, 2, 1_000_000> = ZeroFree::<1, 2, 1_000_000>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct ZeroFree<const MARGIN_N: usize, const MARGIN_D: usize, const HEIGHT: usize>;

impl<const MARGIN_N: usize, const MARGIN_D: usize, const HEIGHT: usize>
    ZeroFree<MARGIN_N, MARGIN_D, HEIGHT>
{
    /// The real part the region starts above, as a fraction: `1 - margin`.
    pub const fn boundary() -> (usize, usize) {
        (MARGIN_D - MARGIN_N, MARGIN_D)
    }

    /// The left side of the constraint, `5 * margin * bit_length(height)`, in integers.
    pub const fn constraint() -> (usize, usize) {
        (5 * MARGIN_N * bit_length(HEIGHT), MARGIN_D)
    }

    /// Hand over the margin and the height, or refuse.
    pub const fn witness() -> Self {
        assert!(MARGIN_D != 0, "a margin needs a denominator");
        assert!(
            MARGIN_N < MARGIN_D,
            "the margin must leave something above zero"
        );
        assert!(HEIGHT >= 2, "a height of one is below the first zero");
        assert!(
            MARGIN_N * bit_length(HEIGHT) * 5 <= MARGIN_D,
            "the margin is too generous for this height"
        );
        Self
    }

    /// What the region rests on.
    pub const fn premise() -> Rule {
        Rule {
            says: "a positive trigonometric sum forces the Euler product to be large, so zeta cannot vanish",
            status: "Hadamard and de la Vallee Poussin (1896); the square is in this module, the product is cited",
            claim: "",
        }
    }

    /// How the region reads as a sentence.
    pub const fn reading() -> &'static str {
        "there are no zeros with real part above one minus the margin, at heights of at least the bound"
    }
}

/// The widest margin this argument reaches at a given height: `1 / (5 bit_length(t))`.
///
/// This is the generator. [`ZeroFree`] gates a margin someone wrote down; this hands
/// back the margin that is *allowed* at a height, so a region can be made rather than
/// guessed at.
///
/// The margin shrinks as the height grows, and that is not a defect of the encoding:
/// it is the classical statement. A million needs twenty bits, so the margin is
/// `1/100`; a trillion needs forty, so it is `1/200`. The rate is logarithmic, which is
/// why no height makes it a constant, and GRH is the claim that one constant works
/// everywhere at a half -- which is why [`ZeroFree`] refuses it.
///
/// ```
/// use maph::region::margin_at;
///
/// // a million needs twenty bits, so five times twenty is a hundredth-odd
/// assert_eq!(margin_at(1_000_000), (1, 100));
/// // and a thousand is one in fifty
/// assert_eq!(margin_at(1000), (1, 50));
/// ```
pub const fn margin_at(height: usize) -> (usize, usize) {
    // One over five bit lengths. It sits exactly on the boundary of the constraint,
    // which is where a generator should sit: any wider and the gate would refuse it.
    (1, 5 * bit_length(height))
}
