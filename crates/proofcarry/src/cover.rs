//! The double cover of the circle, and what it is worth here.
//!
//! `SO(3)` is doubly covered by `SU(2)`, and on a fixed axis that covering restricts to
//! `U(1) -> SO(2)`, which is angle doubling: `theta` and `theta + pi` are different
//! rotations of the *circle* and the same point of the *line*. The fibre over every
//! point has exactly two members, and the kernel is `{+1, -1}`.
//!
//! # What that buys, and what it does not
//!
//! **Buys** the two places a factor of two hides in this subject, and nothing else:
//!
//! - the functional equation is written with `Gamma(s/2)` and `pi^(-s/2)`, so the
//!   completed zeta lives on the covering and its symmetry `s -> 1 - s` is a statement
//!   about the *line*, not the circle;
//! - `sin(pi s / 2)` vanishes when `s/2` is an integer, which is why the trivial zeros
//!   sit at even integers and not at every integer. [`trivial_zeros_are_the_cover`]
//!   is that sentence as arithmetic.
//!
//! A third place it is load bearing, found later: the frame around a cone of order `m`
//! turns by `2 pi m`, which is the identity on the surface for every `m`, but under this
//! same 2:1 map it is `m` **half turns**, which closes only when `m` is even. So the
//! double cover is exactly what decides whether a cone "retains the normal", and an odd
//! order is a flip — [`crate::cone::TheNormalIsRetainedOnlyOnEvenCones`].
//!
//! **Does not buy** quaternions, `SO(3)`, or anything rotational. Nothing in zeta or in
//! a Dirichlet L-function rotates in three dimensions. The usable content of the
//! double cover is the 2:1 angle map and its kernel, and both are already here — so
//! this module states the cover in the vocabulary that exists rather than importing
//! an algebra nothing needs.
//!
//! # The kernel is the sign, which we already had
//!
//! `{+1, -1}` is [`crate::character::SameValue`]'s two cases, and the half turn is
//! `RootOfUnity<2, 1>`. The non-identity element of the kernel is the same minus one
//! as `EulerIdentity`'s — a fourth spelling of one number, which is precisely why the
//! equivalence is worth pinning in a gate.

use crate::ratio::gcd;

/// One angle, doubled: the covering map `U(1) -> SO(2)`.
///
/// ```
/// use proofcarry::cover::double_turn;
///
/// // a quarter turn covers a half turn
/// assert_eq!(double_turn(1, 4), (1, 2));
/// // a half turn covers a whole one, which is no turn at all
/// assert_eq!(double_turn(1, 2), (0, 1));
/// ```
pub const fn double_turn(numerator: usize, denominator: usize) -> (usize, usize) {
    let numerator = (2 * numerator) % denominator;
    reduce(numerator, denominator)
}

/// The two angles that double onto a given one: `theta/2` and `theta/2` plus a half turn.
///
/// Two, never one, never three — that is what "double cover" means.
///
/// ```
/// use proofcarry::cover::fibre;
///
/// // the half turn is covered by the quarter and the three-quarter
/// assert_eq!(fibre(1, 2), [(1, 4), (3, 4)]);
/// ```
pub const fn fibre(numerator: usize, denominator: usize) -> [(usize, usize); 2] {
    let low = reduce(numerator, 2 * denominator);
    let high = reduce(numerator + denominator, 2 * denominator);
    [low, high]
}

/// The kernel of the cover: the two points that cover the identity.
///
/// `+1` and `-1`, in the angle spelling — no turn, and half a turn.
///
/// ```
/// use proofcarry::cover::kernel;
///
/// assert_eq!(kernel(), [(0, 1), (1, 2)]);
/// ```
pub const fn kernel() -> [(usize, usize); 2] {
    [(0, 1), (1, 2)]
}

/// Do two angles name the same point? Cross-multiplied, so no floats and no `PartialEq`.
const fn same_angle(left: (usize, usize), right: (usize, usize)) -> bool {
    left.0 * right.1 == right.0 * left.1
}

const fn reduce(numerator: usize, denominator: usize) -> (usize, usize) {
    let numerator = numerator % denominator;
    let divisor = gcd(numerator, denominator);
    if divisor == 0 {
        (0, 1)
    } else {
        (numerator / divisor, denominator / divisor)
    }
}

/// The claim that this angle is genuinely covered by two.
///
/// Both preimages must double onto it, the second must be the first plus a half turn,
/// and the two must be different points — a cover with one preimage is not a cover.
///
/// # It cannot refuse
///
/// The map is two-to-one everywhere, so no angle breaks it. What it guards is the
/// *arithmetic*: an off-by-one in the halving, or a reduction that collapses the two
/// preimages into one, is caught here.
///
/// ```
/// use proofcarry::cover::DoubleCover;
///
/// // the angle is K/N, the same order as RootOfUnity
/// let _ = DoubleCover::<2, 1>::witness();  // the half turn, covered by quarters
/// let _ = DoubleCover::<4, 1>::witness();  // a quarter, covered by eighths
/// ```
pub struct DoubleCover<const N: usize, const K: usize>;

impl<const N: usize, const K: usize> DoubleCover<N, K> {
    /// Hand over the angle, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 1, "a turn needs at least one division");
        let [low, high] = fibre(K, N);
        // The target is the angle itself, not its double: doubling a preimage has to
        // land on `K/N`. (Comparing against `double_turn(K, N)` was the bug this
        // module was written around, and the sweep below caught it.)
        let target = (K, N);
        let from_low = double_turn(low.0, low.1);
        let from_high = double_turn(high.0, high.1);
        assert!(same_angle(from_low, target), "the low preimage missed");
        assert!(same_angle(from_high, target), "the high preimage missed");
        // The two differ by exactly a half turn, compared as fractions:
        //   high = low + 1/2   <=>   2 * high = 2 * low + 1   (cross-multiplied)
        assert!(
            2 * high.0 * low.1 == 2 * low.0 * high.1 + high.1 * low.1,
            "the second preimage is not the first plus a half turn"
        );
        assert!(!same_angle(low, high), "the fibre collapsed to one point");
        Self
    }
}

impl<const N: usize, const K: usize> Copy for DoubleCover<N, K> {}
impl<const N: usize, const K: usize> Clone for DoubleCover<N, K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const N: usize, const K: usize> crate::claims::sealed::Sealed for DoubleCover<N, K> {}
impl<const N: usize, const K: usize> crate::claims::Claim for DoubleCover<N, K> {}

/// The trivial zeros are the integers, seen through the cover.
///
/// The functional equation carries `sin(pi s / 2)`, and that vanishes when `s/2` is a
/// whole number — so the trivial zeros lie at `s = -2k`, which is [`double_turn`]
/// applied to `-k`. The factor of two in their spacing *is* the covering.
///
/// `K = 0` is refused for the same reason [`crate::symbol::TrivialZero`] refuses it:
/// `-2 * 0` is zero, and `zeta(0)` is not a trivial zero.
///
/// ```
/// use proofcarry::cover::trivial_zeros_are_the_cover;
///
/// assert_eq!(trivial_zeros_are_the_cover(1), 2);   // -2k for k = 1
/// assert_eq!(trivial_zeros_are_the_cover(7), 14);
/// ```
///
/// ```compile_fail
/// use proofcarry::cover::trivial_zeros_are_the_cover;
/// // zero is not a trivial zero, so there is no k to double
/// const NONE: usize = trivial_zeros_are_the_cover(0);
/// ```
pub const fn trivial_zeros_are_the_cover(k: usize) -> usize {
    assert!(k >= 1, "the trivial zeros start at -2, so k starts at one");
    2 * k
}
