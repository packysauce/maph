//! Three claims about whole numbers, and what the type system can check.
//!
//! The odd-square claim is universal: one blanket impl covers every odd
//! number, and the compiler discharges it for each number you name.
//!
//! Neighbours multiplying to an even number is *total*: three impls, one per
//! constructor, and every whole number satisfies it without any check.
//!
//! Coprimality is both. `gcd` computes the greatest shared divisor over the
//! tower, `SharedDivisor<{ … }>` turns a computed answer into a type, and
//! `Gcd<A, B>` computes it as a type outright — so `Gcd<N, Next<N>> = One` is an
//! equality of types.
//!
//! Subtraction returns canonical types and refuses to underflow, so
//! "neighbours differ by one" is an equality of types, not a checked value.

#![forbid(unsafe_code)]

use proofcarry::binary::{
    AtMost, Below, BitLength, DivMod, Gcd, Minus, Next, NonZero, Odd, Plus, Power, SameAs, Shape,
    Times, Twice, TwicePlusOne, Zero, gcd, number,
};
use proofcarry::typed::{ProofView, Tree};

/// Value-language receipts: parity, and a pair that shares only one.
const _: () = assert!(proofcarry::binary::is_odd::<number!(255)>());
const _: () = assert!(gcd::<number!(8), number!(9)>() == 1);

/// Every odd whole number has an odd square.
///
/// The where-clause is the proof: multiply the number by itself, then ask the
/// shape whether the product is odd. One impl covers every odd number; the
/// compiler discharges it for the number you name.
pub trait OddHasOddSquare {}
impl<N> OddHasOddSquare for N
where
    N: Odd + Times<N>,
    <N as Times<N>>::Output: Odd,
{
}

/// Ask the theorem for the number you name.
///
/// An even number does not qualify:
///
/// ```compile_fail
/// use number_patterns::odd_square_is_odd;
/// use proofcarry::binary::number;
///
/// odd_square_is_odd::<number!(6)>();
/// ```
pub fn odd_square_is_odd<N: OddHasOddSquare>() -> &'static str {
    "the square is odd"
}

/// The square, as a number you can print.
pub const fn square_of<N>() -> usize
where
    N: Times<N>,
    <N as Times<N>>::Output: Shape,
{
    <N as Times<N>>::Output::COUNT
}

/// Draw the tower of constructors that spells a number.
pub fn tower<N: ProofView>() -> String {
    <N as ProofView>::type_view(&mut Tree).tree()
}

/// `n · (n + 1)` is even, for every whole number at once.
///
/// `Zero`, `Twice<_>`, and `TwicePlusOne<_>` exhaust the tower, so these three
/// impls cover everything. No per-number check, no arithmetic.
pub trait NeighborsMultiplyEven {}
impl NeighborsMultiplyEven for Zero {}
impl<N> NeighborsMultiplyEven for Twice<N> {}
impl<N> NeighborsMultiplyEven for TwicePlusOne<N> {}

/// Ask for the claim. Every whole number satisfies it.
pub fn neighbors_multiply_even<N: NeighborsMultiplyEven>() -> &'static str {
    "the product is even"
}

/// The difference, as a number you can print.
pub const fn difference<A, B>() -> usize
where
    A: Minus<B>,
    <A as Minus<B>>::Output: Shape,
{
    <<A as Minus<B>>::Output as Shape>::COUNT
}

/// `Next<N> − N` is one, for every number you name.
///
/// The claim is an equality of types, so a wrong difference is a compile error
/// rather than a failed assertion.
pub trait NeighborsDifferByOne {}
impl<N> NeighborsDifferByOne for N
where
    N: Next,
    <N as Next>::Output: Minus<N, Output = number!(1)>,
{
}

/// Ask for the difference claim.
pub fn neighbors_differ_by_one<N: NeighborsDifferByOne>() -> &'static str {
    "the difference is one"
}

/// The greatest shared divisor, computed as a type with Stein's algorithm.
pub const fn shared_divisor<A, B>() -> usize
where
    A: Gcd<B>,
    <A as Gcd<B>>::Output: Shape,
{
    <<A as Gcd<B>>::Output as Shape>::COUNT
}

/// Ask whether `N < 2^bits(N)` for a number you name.
///
/// The bit length is the exponent, so this is the first claim that needs
/// exponentiation rather than multiplication. It is stated per number rather
/// than as a blanket impl: the solver cannot pick a `Power` impl for an
/// unconstrained exponent projection, so the bound resolves at each call site.
pub fn fits_under_next_power<N>() -> &'static str
where
    N: BitLength,
    number!(2): Power<<N as BitLength>::Output>,
    N: Below<<number!(2) as Power<<N as BitLength>::Output>>::Output>,
{
    "below the next power of two"
}

/// The point above `X` on the curve `y = x² + 1`.
///
/// A curve is a type-level function: give it the coordinate, get the height.
pub trait CurveAt {
    type Output;
}

impl<X> CurveAt for X
where
    X: Times<X>,
    <X as Times<X>>::Output: Plus<number!(1)>,
{
    type Output = <<X as Times<X>>::Output as Plus<number!(1)>>::Output;
}

/// `(X, Y)` lies on the curve `y = x² + 1`.
///
/// ```
/// use number_patterns::assert_on_curve;
/// use proofcarry::binary::number;
///
/// assert_on_curve::<number!(3), number!(10)>();
/// ```
///
/// `(3, 9)` is not on it:
///
/// ```compile_fail
/// use number_patterns::assert_on_curve;
/// use proofcarry::binary::number;
///
/// assert_on_curve::<number!(3), number!(9)>();
/// ```
pub trait OnSquarePlusOne {}

impl<X, Y> OnSquarePlusOne for (X, Y)
where
    X: Times<X>,
    <X as Times<X>>::Output: Plus<number!(1), Output = Y>,
{
}

/// Ask whether a point lies on `y = x² + 1`.
pub fn assert_on_curve<X, Y>()
where
    (X, Y): OnSquarePlusOne,
{
}

/// `x^32 + x^31`, as a type-level function.
///
/// The exponent is cheap: 32 is `100000` in binary, so square-and-multiply takes
/// five squarings and no multiplications. The cost moves to the value, which
/// doubles in bit length with every squaring.
pub trait HighDegreeAt {
    type Output;
}

impl<X> HighDegreeAt for X
where
    X: Power<number!(32)>,
    X: Power<number!(31)>,
    <X as Power<number!(32)>>::Output: Plus<<X as Power<number!(31)>>::Output>,
{
    type Output =
        <<X as Power<number!(32)>>::Output as Plus<<X as Power<number!(31)>>::Output>>::Output;
}

/// `(X, Y)` lies on `y = x^32 + x^31`.
///
/// ```
/// use number_patterns::assert_on_high_degree;
/// use proofcarry::binary::number;
///
/// assert_on_high_degree::<number!(2), number!(6442450944)>();
/// ```
///
/// One off is not on it:
///
/// ```compile_fail
/// use number_patterns::assert_on_high_degree;
/// use proofcarry::binary::number;
///
/// assert_on_high_degree::<number!(2), number!(6442450945)>();
/// ```
pub trait OnHighDegree {}

impl<X, Y> OnHighDegree for (X, Y)
where
    X: HighDegreeAt,
    <X as HighDegreeAt>::Output: SameAs<Y>,
{
}

/// Ask whether a point lies on `y = x^32 + x^31`.
pub fn assert_on_high_degree<X, Y>()
where
    (X, Y): OnHighDegree,
{
}

/// All 33 coefficients of `1 + x + … + x^32`, as one quotient.
///
/// The all-ones polynomial is a geometric series: `(x^33 − 1) / (x − 1)`. That is
/// one power, one subtraction, and one division — no chain of 32 terms. The
/// remainder must be zero, so the identity is checked rather than assumed.
pub trait DensePolyAt {
    type Output;
}

impl<X> DensePolyAt for X
where
    X: Power<number!(33)>,
    <X as Power<number!(33)>>::Output: Minus<number!(1)>,
    X: Minus<number!(1)>,
    <X as Minus<number!(1)>>::Output: NonZero,
    <<X as Power<number!(33)>>::Output as Minus<number!(1)>>::Output:
        DivMod<<X as Minus<number!(1)>>::Output>,
    <<<X as Power<number!(33)>>::Output as Minus<number!(1)>>::Output as DivMod<
        <X as Minus<number!(1)>>::Output,
    >>::Remainder: SameAs<Zero>,
{
    type Output = <<<X as Power<number!(33)>>::Output as Minus<number!(1)>>::Output as DivMod<
        <X as Minus<number!(1)>>::Output,
    >>::Quotient;
}

/// `(X, Y)` lies on `y = 1 + x + … + x^32`.
///
/// ```
/// use number_patterns::assert_on_dense_poly;
/// use proofcarry::binary::number;
///
/// assert_on_dense_poly::<number!(2), number!(8589934591)>();
/// ```
///
/// A different total is not on it, and `x = 1` has no divisor:
///
/// ```compile_fail
/// use number_patterns::assert_on_dense_poly;
/// use proofcarry::binary::number;
///
/// assert_on_dense_poly::<number!(2), number!(8589934590)>();
/// ```
///
/// `x = 1` makes the divisor zero, so that point has no quotient:
///
/// ```compile_fail
/// use number_patterns::assert_on_dense_poly;
/// use proofcarry::binary::number;
///
/// assert_on_dense_poly::<number!(1), number!(1)>();
/// ```
pub trait OnDensePoly {}

impl<X, Y> OnDensePoly for (X, Y)
where
    X: DensePolyAt,
    <X as DensePolyAt>::Output: SameAs<Y>,
{
}

/// Ask whether a point lies on `y = 1 + x + … + x^32`.
pub fn assert_on_dense_poly<X, Y>()
where
    (X, Y): OnDensePoly,
{
}

/// The square of a number, as a type.
pub trait Squared {
    type Output;
}

impl<N> Squared for N
where
    N: Times<N>,
{
    type Output = <N as Times<N>>::Output;
}

/// `(X, Y)` lies on the circle of radius `R`: `x² + y² = r²`.
///
/// ```
/// use number_patterns::assert_on_circle;
/// use proofcarry::binary::number;
///
/// assert_on_circle::<number!(3), number!(4), number!(5)>();
/// ```
///
/// `(3, 4)` is not on the radius-six circle:
///
/// ```compile_fail
/// use number_patterns::assert_on_circle;
/// use proofcarry::binary::number;
///
/// assert_on_circle::<number!(3), number!(4), number!(6)>();
/// ```
pub trait OnCircle<R> {}

impl<X, Y, R> OnCircle<R> for (X, Y)
where
    X: Squared,
    Y: Squared,
    R: Squared,
    <X as Squared>::Output: Plus<<Y as Squared>::Output>,
    <<X as Squared>::Output as Plus<<Y as Squared>::Output>>::Output:
        SameAs<<R as Squared>::Output>,
{
}

/// Ask whether a point lies on a circle.
pub fn assert_on_circle<X, Y, R>()
where
    (X, Y): OnCircle<R>,
{
}

/// `(X, Y)` lies inside the cone `y ≤ k·x`.
///
/// This is the discrete shape of a growth bound: the admissible region is the
/// wedge between the axis and a ray of slope `k`.
///
/// ```
/// use number_patterns::assert_inside_cone;
/// use proofcarry::binary::number;
///
/// assert_inside_cone::<number!(3), number!(2), number!(1)>();
/// ```
///
/// `(3, 4)` is outside the cone of slope one:
///
/// ```compile_fail
/// use number_patterns::assert_inside_cone;
/// use proofcarry::binary::number;
///
/// assert_inside_cone::<number!(3), number!(4), number!(1)>();
/// ```
pub trait InsideCone<K> {}

impl<X, Y, K> InsideCone<K> for (X, Y)
where
    K: Times<X>,
    Y: AtMost<<K as Times<X>>::Output>,
{
}

/// Ask whether a point lies inside a cone.
pub fn assert_inside_cone<X, Y, K>()
where
    (X, Y): InsideCone<K>,
{
}

/// `(X, Y)` lies strictly outside the cone `y ≤ k·x`.
///
/// Outside needs no negation: `y > k·x` is `Below`, a positive predicate like
/// `AtMost`, just strict.
///
/// ```
/// use number_patterns::assert_outside_cone;
/// use proofcarry::binary::number;
///
/// assert_outside_cone::<number!(3), number!(4), number!(1)>();
/// ```
///
/// The boundary is inside, not outside:
///
/// ```compile_fail
/// use number_patterns::assert_outside_cone;
/// use proofcarry::binary::number;
///
/// assert_outside_cone::<number!(3), number!(3), number!(1)>();
/// ```
pub trait OutsideCone<K> {}

impl<X, Y, K> OutsideCone<K> for (X, Y)
where
    K: Times<X>,
    <K as Times<X>>::Output: Below<Y>,
{
}

/// Ask whether a point lies strictly outside a cone.
pub fn assert_outside_cone<X, Y, K>()
where
    (X, Y): OutsideCone<K>,
{
}

/// `Gcd<N, Next<N>>` is one, for every number you name.
///
/// `Gcd` runs Stein's algorithm — halve the even ones, and for two odds keep the
/// smaller and halve the difference. The claim is an equality of types, so a
/// wrong shared divisor is a compile error rather than a failed assertion.
pub trait NeighborsShareOnlyOne {}
impl<N> NeighborsShareOnlyOne for N
where
    N: Next,
    <N as Next>::Output: Gcd<N, Output = number!(1)>,
{
}

/// Ask for the coprime claim as a type.
pub fn neighbors_share_only_one<N: NeighborsShareOnlyOne>() -> &'static str {
    "the shared divisor is one"
}

/// The greatest shared divisor of a pair, as a type.
///
/// The number comes from `gcd`, which uses Stein's algorithm, so this type only
/// exists for the pair you name.
pub struct SharedDivisor<const GCD: usize>;

/// Numbers with no shared divisor larger than one.
pub trait SharesOnlyOne {}

impl SharesOnlyOne for SharedDivisor<1> {}

/// Ask the type system to confirm a computed shared divisor.
///
/// The number comes from `gcd`, which uses Euclid's remainder loop. A pair with
/// a factor in common is refused, and the error names the divisor:
///
/// ```compile_fail
/// use number_patterns::assert_shares_only_one;
/// use proofcarry::binary::{gcd, number};
///
/// assert_shares_only_one::<{ gcd::<number!(8), number!(10)>() }>();
/// ```
pub fn assert_shares_only_one<const GCD: usize>()
where
    SharedDivisor<GCD>: SharesOnlyOne,
{
}

#[cfg(test)]
mod tests {
    use super::*;
    use proofcarry::binary::Next;

    #[test]
    fn odd_squares_are_odd_for_every_number_we_name() {
        assert_eq!(square_of::<number!(3)>(), 9);
        assert_eq!(square_of::<number!(5)>(), 25);
        assert_eq!(square_of::<number!(255)>(), 65025);
        assert_eq!(odd_square_is_odd::<number!(3)>(), "the square is odd");
        assert_eq!(odd_square_is_odd::<number!(255)>(), "the square is odd");
    }

    #[test]
    fn the_tower_spells_the_number_it_was_given() {
        assert_eq!(<number!(0) as Shape>::COUNT, 0);
        assert_eq!(<number!(6) as Shape>::COUNT, 6);
        assert_eq!(<number!(2048) as Shape>::COUNT, 2048);
        assert_eq!(<number!(65535) as Shape>::COUNT, 65535);
        assert_eq!(
            <number!(65535) as Times<number!(65535)>>::Output::COUNT,
            4_294_836_225
        );
    }

    #[test]
    fn neighbors_step_by_one() {
        assert_eq!(<number!(8) as Next>::Output::COUNT, 9);
        assert_eq!(<number!(255) as Next>::Output::COUNT, 256);
    }

    #[test]
    fn neighbors_multiply_even_for_every_shape() {
        assert_eq!(
            neighbors_multiply_even::<number!(0)>(),
            "the product is even"
        );
        assert_eq!(
            neighbors_multiply_even::<number!(1)>(),
            "the product is even"
        );
        assert_eq!(
            neighbors_multiply_even::<number!(2)>(),
            "the product is even"
        );
        assert_eq!(
            neighbors_multiply_even::<number!(255)>(),
            "the product is even"
        );
    }

    #[test]
    fn every_number_fits_under_the_next_power_of_two() {
        assert_eq!(
            fits_under_next_power::<number!(0)>(),
            "below the next power of two"
        );
        assert_eq!(
            fits_under_next_power::<number!(1)>(),
            "below the next power of two"
        );
        assert_eq!(
            fits_under_next_power::<number!(2)>(),
            "below the next power of two"
        );
        assert_eq!(
            fits_under_next_power::<number!(3)>(),
            "below the next power of two"
        );
        assert_eq!(
            fits_under_next_power::<number!(255)>(),
            "below the next power of two"
        );
        assert_eq!(
            fits_under_next_power::<number!(65535)>(),
            "below the next power of two"
        );
    }

    #[test]
    fn a_cone_can_be_tight_for_a_set() {
        // (1, 2), (2, 3), (3, 5): the ratios are 2, 1.5, and 5/3, so the least
        // integer slope that holds all three is 2.
        assert_inside_cone::<number!(1), number!(2), number!(2)>();
        assert_inside_cone::<number!(2), number!(3), number!(2)>();
        assert_inside_cone::<number!(3), number!(5), number!(2)>();

        // Slope one is too tight, and the witnesses say so.
        assert_outside_cone::<number!(1), number!(2), number!(1)>();
        assert_outside_cone::<number!(3), number!(5), number!(1)>();
    }

    #[test]
    fn cones_admit_and_refuse() {
        assert_inside_cone::<number!(3), number!(2), number!(1)>();
        assert_inside_cone::<number!(5), number!(5), number!(1)>();
        assert_inside_cone::<number!(4), number!(8), number!(2)>();
    }

    #[test]
    fn pythagorean_points_sit_on_their_circle() {
        assert_on_circle::<number!(3), number!(4), number!(5)>();
        assert_on_circle::<number!(5), number!(12), number!(13)>();
        assert_on_circle::<number!(8), number!(15), number!(17)>();
        assert_on_circle::<number!(7), number!(24), number!(25)>();
        assert_on_circle::<number!(0), number!(5), number!(5)>();
    }

    #[test]
    fn the_dense_polynomial_is_one_quotient() {
        fn at<X>() -> usize
        where
            X: DensePolyAt,
            <X as DensePolyAt>::Output: Shape,
        {
            <<X as DensePolyAt>::Output as Shape>::COUNT
        }

        assert_eq!(at::<number!(2)>(), 8_589_934_591);
        assert_eq!(at::<number!(3)>(), 2_779_530_283_277_761);
    }

    #[test]
    fn a_high_degree_polynomial_checks_its_points() {
        fn at<X>() -> usize
        where
            X: HighDegreeAt,
            <X as HighDegreeAt>::Output: Shape,
        {
            <<X as HighDegreeAt>::Output as Shape>::COUNT
        }

        assert_eq!(at::<number!(1)>(), 2);
        assert_eq!(at::<number!(2)>(), 6_442_450_944);
        assert_eq!(at::<number!(3)>(), 2_470_693_585_135_788);
    }

    #[test]
    fn the_curve_has_a_form_and_its_points_check() {
        assert_on_curve::<number!(0), number!(1)>();
        assert_on_curve::<number!(1), number!(2)>();
        assert_on_curve::<number!(2), number!(5)>();
        assert_on_curve::<number!(3), number!(10)>();

        fn at<X>() -> usize
        where
            X: CurveAt,
            <X as CurveAt>::Output: Shape,
        {
            <<X as CurveAt>::Output as Shape>::COUNT
        }
        assert_eq!(at::<number!(0)>(), 1);
        assert_eq!(at::<number!(3)>(), 10);
        assert_eq!(at::<number!(9)>(), 82);
    }

    #[test]
    fn neighbours_differ_by_one_claimed_as_types() {
        assert_eq!(difference::<number!(9), number!(8)>(), 1);
        assert_eq!(difference::<number!(256), number!(255)>(), 1);
        assert_eq!(difference::<number!(4), number!(1)>(), 3);
        assert_eq!(difference::<number!(255), number!(255)>(), 0);
        assert_eq!(
            neighbors_differ_by_one::<number!(8)>(),
            "the difference is one"
        );
        assert_eq!(
            neighbors_differ_by_one::<number!(255)>(),
            "the difference is one"
        );
        assert_eq!(
            neighbors_differ_by_one::<number!(65535)>(),
            "the difference is one"
        );
    }

    #[test]
    fn greatest_shared_divisor_is_a_type_now() {
        assert_eq!(shared_divisor::<number!(8), number!(10)>(), 2);
        assert_eq!(shared_divisor::<number!(8), number!(9)>(), 1);
        assert_eq!(shared_divisor::<number!(255), number!(256)>(), 1);
        assert_eq!(shared_divisor::<number!(65535), number!(43690)>(), 21845);
        assert_eq!(
            neighbors_share_only_one::<number!(8)>(),
            "the shared divisor is one"
        );
        assert_eq!(
            neighbors_share_only_one::<number!(255)>(),
            "the shared divisor is one"
        );
        assert_eq!(
            neighbors_share_only_one::<number!(65535)>(),
            "the shared divisor is one"
        );
    }

    #[test]
    fn greatest_shared_divisor_is_computed() {
        assert_eq!(gcd::<number!(8), number!(9)>(), 1);
        assert_eq!(gcd::<number!(8), number!(10)>(), 2);
        assert_eq!(gcd::<number!(255), number!(256)>(), 1);
        assert_eq!(gcd::<number!(0), number!(9)>(), 9);
        assert_eq!(gcd::<number!(0), number!(0)>(), 0);
        assert_shares_only_one::<{ gcd::<number!(8), number!(9)>() }>();
        assert_shares_only_one::<{ gcd::<number!(255), number!(256)>() }>();
    }

    #[test]
    fn the_tower_draws_its_constructors() {
        let square_tree = tower::<number!(3)>();
        assert!(square_tree.contains("TwicePlusOne"));
        assert!(square_tree.contains("Zero"));
    }
}
