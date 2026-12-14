//! The lemniscate sine: Gauss's function, and the smallest place where complex multiplication
//! forces divisibility.
//!
//! # The curve: two foci whose distances *multiply*
//!
//! Bernoulli's lemniscate is the figure eight `(x^2 + y^2)^2 = x^2 - y^2`, and the shape has a
//! one-line description that is not an equation: put two foci at `(+/-1/sqrt 2, 0)` and the
//! **product** of a point's distances to them is a half.
//!
//! ```text
//!   distances added        an ellipse        two pins and a string
//!   distances multiplied   a Cassini oval    two foci, no string
//! ```
//!
//! The ellipse is the string kept taut; the lemniscate is the same two pins with the distances
//! multiplied instead. Of all the Cassini ovals, this is the one that passes through the midpoint
//! between the foci -- which is exactly why it is a figure eight rather than a pair of ovals: the
//! two lobes meet at the origin.
//!
//! # The function
//!
//! Its arc length is the integral of `1 / sqrt(1 - t^4)`, and **`sl`** is that integral inverted:
//!
//! ```text
//!   x  =  integral from 0 to sl(x) of  dt / sqrt(1 - t^4)
//!   (sl')^2  =  1 - sl^4                        the analogue of (sin')^2 = 1 - sin^2
//! ```
//!
//! It is `sin` with two changed numbers: the exponent `2` becomes `4`, and the period becomes
//!
//! ```text
//!   the lemniscate constant   w  =  2 * integral from 0 to 1 of dt / sqrt(1 - t^4)
//!                                =  Gamma(1/4)^2 / (2 sqrt(2 pi))  ~  2.62205755...
//! ```
//!
//! so `sl` has period `2w`, and `sl(w/2) = 1`.
//!
//! # Why it matters here: complex multiplication
//!
//! `sl` is not an analogue for its own sake. It is the elliptic function of a curve with
//! **complex multiplication by the Gaussian integers**: the period lattice is `Z[i]` scaled by `w`,
//! and that is why the curve is the `j = 1728` one. Everything follows from that single fact:
//!
//! - the period is computable in closed form, and the formula above is the **Chowla-Selberg**
//!   period: a Gamma value times a Dirichlet `L`-value at `1`;
//! - the Taylor coefficients are rational, so "divisible by `p`" makes sense;
//! - and **half the primes divide them**. Hurwitz, 1899: for every prime `p ≡ 3 (mod 4)` and every
//!   order `n >= p`, the `n`-th derivative of `sl` at zero is divisible by `p`. Primes `1 mod 4`
//!   need not divide: the sweep here finds a split prime that fails at a young enough order, which
//!   is the asymmetry in one observation. The universal "no split prime ever divides" is Hurwitz's
//!   to state, and is not checked here.
//!
//! That is the phenomenon the 2026 argument uses at scale: at a prime inert in the CM field,
//! Frobenius *is* conjugation, the reduction is supersingular, and the derivatives are forced
//! divisible. The lemniscate is the model case -- small enough to compute, and the only reason the
//! sentence "CM forces divisibility" is not an assertion.
//!
//! ```
//! use maph::lemniscate::{derivative_at_zero, InertPrimesDivideTheDerivatives};
//!
//! let _ = InertPrimesDivideTheDerivatives::<21>::witness();
//!
//! // sl(x) = x - x^5/10 + x^9/120 - ...
//! assert_eq!(derivative_at_zero(1), 1);
//! assert_eq!(derivative_at_zero(5), -12);
//! assert_eq!(derivative_at_zero(9), 3024);
//! // and the ninth derivative is divisible by 7, an inert prime
//! assert_eq!(derivative_at_zero(9) % 7, 0);
//! ```

pub use crate::frac::Frac;
use maph_macros::maph;

/// The fractions distribute, through the methods.
///
/// Written as a statement, so the macro generates both halves from the one body: `const _: () = the_fractions_distribute();`
/// evaluates it while the crate builds, and the `#[test]` beside it runs the same arithmetic live.
///
/// The body calls `add` and `mul`, not `+` and `*`, and that is forced rather than preferred: the operator impls are
/// trait methods, const trait impls are unstable, so `E0015` refuses `a + b` inside a `const fn`. The operators exist
/// for call sites and `tests/lemniscate.rs` checks they delegate; the *arithmetic* is here, where the compiler
/// evaluates it.
#[maph(subject = crate::subject::Numbers)]
fn the_fractions_distribute() {
    let mut a = -6i128;
    while a <= 6 {
        let mut b = -6i128;
        while b <= 6 {
            let mut c = -6i128;
            while c <= 6 {
                let left = Frac::new(a, 3).add(&Frac::new(b, 5)).mul(&Frac::new(c, 7));
                let right = Frac::new(a, 3)
                    .mul(&Frac::new(c, 7))
                    .add(&Frac::new(b, 5).mul(&Frac::new(c, 7)));
                // compared with the inherent twin: `==` is `PartialEq`, a trait method, and const trait impls are
                // unstable
                assert!(left.same(&right), "the fractions did not distribute");
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
}

/// The number of coefficients computed: `sl` has terms only at orders `4k + 1`.
pub const TERMS: usize = 6;

/// The coefficient of `x^(4k+1)` in the Taylor series of `sl`, computed from `(sl')^2 = 1 - sl^4`.
///
/// Nothing is tabulated: the coefficient is *solved for* out of the differential equation, one
/// order at a time, in exact fractions.
///
/// ```
/// use maph::lemniscate::coefficient;
///
/// assert_eq!((coefficient(0).numerator(), coefficient(0).denominator()), (1, 1));
/// assert_eq!((coefficient(1).numerator(), coefficient(1).denominator()), (-1, 10));
/// assert_eq!((coefficient(2).numerator(), coefficient(2).denominator()), (1, 120));
/// ```
pub const fn coefficient(k: usize) -> Frac {
    assert!(
        k < TERMS,
        "ask for a coefficient the recursion does not reach"
    );
    let mut known = [Frac::zero(); TERMS];
    known[0] = Frac::one();
    let mut index = 1usize;
    while index <= k {
        // (sl')^2 at x^(4*index): sum over i+j = index of (4i+1)(4j+1) c_i c_j,
        // excluding the two terms that carry c_index
        let mut total = Frac::zero();
        let mut i = 0usize;
        while i <= index {
            let j = index - i;
            if i != index && j != index {
                let left = Frac::new((4 * i + 1) as i128, 1).mul(&known[i]);
                let right = Frac::new((4 * j + 1) as i128, 1).mul(&known[j]);
                total = total.add(&left.mul(&right));
            }
            i += 1;
        }
        // sl^4 = x^4 * (sum c_j y^j)^4, so the coefficient at x^(4*index) is the
        // four-fold product at y^(index-1), over known coefficients only
        if index >= 1 {
            let mut a = 0usize;
            while a < index {
                let mut b = 0usize;
                while b < index {
                    let mut c = 0usize;
                    while c < index {
                        // the index of the fourth factor, and only when it is not negative
                        if a + b + c <= index - 1 {
                            let d = index - 1 - a - b - c;
                            let product = known[a].mul(&known[b]).mul(&known[c]).mul(&known[d]);
                            total = total.add(&product);
                        }
                        c += 1;
                    }
                    b += 1;
                }
                a += 1;
            }
        }
        // 2 (4 index + 1) c_index + total = 0
        let scale = 2 * (4 * index as i128 + 1);
        known[index] = total.neg().over(scale);
        index += 1;
    }
    known[k]
}

/// The `n`-th derivative of `sl` at zero: `n!` times the coefficient, or zero.
///
/// ```
/// use maph::lemniscate::derivative_at_zero;
///
/// assert_eq!(derivative_at_zero(1), 1);
/// assert_eq!(derivative_at_zero(3), 0);   // sl has no cubic term
/// assert_eq!(derivative_at_zero(5), -12);
/// assert_eq!(derivative_at_zero(9), 3024);
/// ```
pub const fn derivative_at_zero(order: usize) -> i128 {
    if order % 4 != 1 {
        return 0;
    }
    let k = (order - 1) / 4;
    let value = coefficient(k);
    let mut factorial = 1i128;
    let mut step = 2usize;
    while step <= order {
        factorial *= step as i128;
        step += 1;
    }
    value.numerator() * factorial / value.denominator()
}

/// The claim that **every prime `3 mod 4` divides the derivatives it is old enough to divide**, and
/// that primes `1 mod 4` need not.
///
/// Hurwitz, 1899, and checked here from the coefficients the differential equation gives -- nothing
/// is asserted from a table.
///
/// ```
/// use maph::lemniscate::InertPrimesDivideTheDerivatives;
///
/// let _ = InertPrimesDivideTheDerivatives::<21>::witness();
/// // the ninth derivative is divisible by 3 and 7, and the split prime 5 fails to divide it
/// assert!(InertPrimesDivideTheDerivatives::<21>::inert_primes_divide(9));
/// assert!(InertPrimesDivideTheDerivatives::<21>::split_primes_may_fail(9));
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct InertPrimesDivideTheDerivatives<const MAX_ORDER: usize>;

impl<const MAX_ORDER: usize> InertPrimesDivideTheDerivatives<MAX_ORDER> {
    /// The primes to test, from the rule and not from a list: **inert** means `3 mod 4`.
    const fn inert_primes() -> [usize; 4] {
        let mut found = [0usize; 4];
        let mut count = 0usize;
        let mut candidate = 3usize;
        while count < 4 && candidate < 24 {
            if Self::is_prime(candidate) && candidate % 4 == 3 {
                found[count] = candidate;
                count += 1;
            }
            candidate += 1;
        }
        found
    }

    /// And the split ones are `1 mod 4`, found the same way.
    const fn split_primes() -> [usize; 3] {
        let mut found = [0usize; 3];
        let mut count = 0usize;
        let mut candidate = 5usize;
        while count < 3 && candidate < 24 {
            if Self::is_prime(candidate) && candidate % 4 == 1 {
                found[count] = candidate;
                count += 1;
            }
            candidate += 1;
        }
        found
    }

    /// Is this a prime? Trial division, which is all these lists need.
    const fn is_prime(n: usize) -> bool {
        if n < 2 {
            return false;
        }
        let mut divisor = 2usize;
        while divisor * divisor <= n {
            if n % divisor == 0 {
                return false;
            }
            divisor += 1;
        }
        true
    }

    /// Do all the inert primes up to each order divide the derivative there?
    pub const fn inert_primes_divide(order: usize) -> bool {
        if order % 4 != 1 {
            return true;
        }
        let value = derivative_at_zero(order);
        let inert = Self::inert_primes();
        let mut index = 0usize;
        while index < inert.len() {
            let prime = inert[index];
            if prime <= order {
                let p = prime as i128;
                // remainder without a `%` on a possibly negative value
                let mut magnitude = if value < 0 { -value } else { value };
                while magnitude >= p {
                    magnitude -= p * (magnitude / p);
                }
                if magnitude != 0 {
                    return false;
                }
            }
            index += 1;
        }
        true
    }

    /// Is there a split prime (one that is `1 mod 4`) that fails to divide at this order? The
    /// asymmetry is the claim, so the answer should be yes wherever a split prime is old enough.
    pub const fn split_primes_may_fail(order: usize) -> bool {
        if order % 4 != 1 {
            return true;
        }
        let value = derivative_at_zero(order);
        let split = Self::split_primes();
        let mut index = 0usize;
        while index < split.len() {
            let prime = split[index];
            if prime <= order {
                let p = prime as i128;
                let mut magnitude = if value < 0 { -value } else { value };
                while magnitude >= p {
                    magnitude -= p * (magnitude / p);
                }
                if magnitude != 0 {
                    return true;
                }
            }
            index += 1;
        }
        false
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(MAX_ORDER >= 5, "the first interesting order is five");
        assert!(
            MAX_ORDER <= 4 * (TERMS - 1) + 1,
            "the recursion does not reach that order"
        );
        let mut order = 1usize;
        while order <= MAX_ORDER {
            assert!(
                Self::inert_primes_divide(order),
                "an inert prime failed to divide a derivative it should have"
            );
            order += 1;
        }
        // and the honest other half: a prime that is 1 mod 4 need not divide
        assert!(
            Self::split_primes_may_fail(5),
            "the split prime five divided the fifth derivative, so the asymmetry is untested"
        );
        Self
    }

    /// Does the claim hold at every order it covers? A short name for tests.
    pub const fn says_primes_divide() -> bool {
        let mut order = 1usize;
        while order <= MAX_ORDER {
            if !Self::inert_primes_divide(order) {
                return false;
            }
            order += 1;
        }
        true
    }
}

/// A point on the lemniscate, from the rational parameter `v`.
///
/// The curve is rational, so it has a rational parametrisation and a table of rational points:
///
/// ```text
///   x = v (1 + v^2) / (1 + v^4)        y = v (1 - v^2) / (1 + v^4)
/// ```
///
/// ```
/// use maph::lemniscate::{point_at, Frac};
///
/// // v = 1 gives the tip at (1, 0)
/// let (x, y) = point_at(Frac::new(1, 1));
/// assert_eq!((x.numerator(), x.denominator()), (1, 1));
/// assert_eq!((y.numerator(), y.denominator()), (0, 1));
/// // v = 1/2 gives (10/17, 6/17), a point with no square roots in it at all
/// let (x, y) = point_at(Frac::new(1, 2));
/// assert_eq!((x.numerator(), x.denominator()), (10, 17));
/// assert_eq!((y.numerator(), y.denominator()), (6, 17));
/// ```
pub const fn point_at(v: Frac) -> (Frac, Frac) {
    let square = v.mul(&v);
    let fourth = square.mul(&square);
    let one = Frac::one();
    let denominator = one.add(&fourth);
    let x = v.mul(&one.add(&square)).div(&denominator);
    let y = v.mul(&one.sub(&square)).div(&denominator);
    (x, y)
}

/// Is this point on `(x^2 + y^2)^2 = x^2 - y^2`, exactly?
pub const fn on_the_curve(x: Frac, y: Frac) -> bool {
    let square_sum = x.mul(&x).add(&y.mul(&y));
    let left = square_sum.mul(&square_sum);
    let right = x.mul(&x).sub(&y.mul(&y));
    left.numerator() * right.denominator() == right.numerator() * left.denominator()
}

/// Is this point on `y^2 = 1 - x^4`, exactly?
///
/// This is the curve `sl` lives on, not the lemniscate: `(x, y)` here is `(sl u, sl'(u))`, and the
/// lemniscate is the image of that curve under a rational map. The two have different rational
/// points, so a check on one says nothing about the other.
pub const fn on_the_sl_curve(x: Frac, y: Frac) -> bool {
    let fourth = x.mul(&x).mul(&x).mul(&x);
    y.mul(&y).same(&Frac::one().sub(&fourth))
}

/// The **doubling**: `(sl(2u), sl'(2u))` as a rational map of `(sl u, sl' u)`.
///
/// ```text
///   x'  =  2 x y / (1 + x^4)
///   y'  =  (1 - 6 x^4 + x^8) / (1 + x^4)^2
/// ```
///
/// The first line is the addition theorem at `v = u`. The second is its derivative with
/// `(sl')^2 = 1 - x^4` substituted, and every `x^4` cancels out of the numerator's odd powers.
///
/// **This is the `Twice` rung.** It is a polynomial in `x^4` over one denominator, so it is exact
/// even though `sl` is transcendental: the *value* of `sl` is cited, the *operation* is arithmetic.
///
/// The map is defined at every rational point, because `1 + x^4` has no rational root.
///
/// ```
/// use maph::lemniscate::{Frac, double_point};
///
/// // the tip (1, 0) doubles to (0, -1): sl(w/2) = 1, and sl(w) = 0 with sl'(w) = -1
/// let (x, y) = double_point(Frac::new(1, 1), Frac::new(0, 1));
/// assert!(x.is_zero());
/// assert_eq!((y.numerator(), y.denominator()), (-1, 1));
/// // and (0, 1) is fixed, because sl(0) = 0 and sl'(0) = 1
/// let (x, y) = double_point(Frac::zero(), Frac::one());
/// assert!(x.is_zero() && y.numerator() == 1 && y.denominator() == 1);
/// ```
pub const fn double_point(x: Frac, y: Frac) -> (Frac, Frac) {
    let square = x.mul(&x);
    let fourth = square.mul(&square);
    let one = Frac::one();
    let denominator = one.add(&fourth);
    let top_x = Frac::new(2, 1).mul(&x).mul(&y);
    // 1 - 6x^4 + x^8 = 1 - 6t + t^2 with t = x^4
    let top_y = one
        .sub(&Frac::new(6, 1).mul(&fourth))
        .add(&fourth.mul(&fourth));
    (
        top_x.div(&denominator),
        top_y.div(&denominator.mul(&denominator)),
    )
}

/// The doubling lands on the curve again, and the proof is an identity, not a sweep of points.
///
/// `y'^2 = 1 - x'^4`, with `y^2 = 1 - x^4` substituted, reduces to
///
/// ```text
///   (1 - 6t + t^2)^2  =  (1 + t)^4 - 16 t (1 - t)^2        with  t = x^4
/// ```
///
/// which is a polynomial identity in one variable. So it is checked by evaluation at rational `t`,
/// and it holds at every point of the curve at once.
///
/// That route is forced rather than chosen: `y^2 = 1 - x^4` has **genus one**, so it has no rational
/// parametrisation. A sweep over points would only ever find the few with small denominators, and
/// would prove nothing about the rest.
#[maph(subject = crate::subject::Numbers)]
fn the_doubling_preserves_the_curve() {
    let mut top = -20i128;
    while top <= 20 {
        let mut bottom = 1i128;
        while bottom <= 7 {
            let t = Frac::new(top, bottom);
            let one = Frac::one();
            let six = Frac::new(6, 1);
            let sixteen = Frac::new(16, 1);
            let n = one.sub(&six.mul(&t)).add(&t.mul(&t));
            let d = one.add(&t);
            let d2 = d.mul(&d);
            let gap = one.sub(&t);
            let left = n.mul(&n);
            let right = d2.mul(&d2).sub(&sixteen.mul(&t).mul(&gap.mul(&gap)));
            assert!(
                left.same(&right),
                "the doubling formula left the curve at some rational t"
            );
            bottom += 1;
        }
        top += 1;
    }
}

/// The small points of `y^2 = 1 - x^4` double exactly, and the doubling is **2-to-1** on them.
///
/// The sweep finds the four with coordinates in `{-1, 0, 1}`. `(0, 1)` and `(0, -1)` both double to
/// `(0, 1)`; `(1, 0)` and `(-1, 0)` both double to `(0, -1)`.
///
/// That is the double cover, in arithmetic: `(0, 1)` is `u = 0`, `(0, -1)` is `u = w`, and `2w` is a
/// period, so both double to `0`. The kernel of doubling is `{0, w}`, and it is the same pair `sl`
/// identifies, since `sl(0) = sl(w) = 0`.
#[maph(subject = crate::subject::Numbers)]
fn the_small_points_double_exactly() {
    let one = Frac::one();
    let zero = Frac::zero();
    let minus_one = one.neg();
    let (x, y) = double_point(zero, one);
    assert!(x.is_zero(), "(0, 1) left the axis");
    assert!(y.same(&one), "(0, 1) did not double to (0, 1)");
    // u = w, and 2w is a period
    let (x, y) = double_point(zero, minus_one);
    assert!(x.is_zero(), "(0, -1) left the axis");
    assert!(y.same(&one), "(0, -1) did not double to (0, 1)");
    let (x, y) = double_point(one, zero);
    assert!(x.is_zero(), "(1, 0) did not land on the axis");
    assert!(y.same(&minus_one), "(1, 0) did not double to (0, -1)");
    // u = -w/2, and sl is odd while sl' is even
    let (x, y) = double_point(minus_one, zero);
    assert!(x.is_zero(), "(-1, 0) did not land on the axis");
    assert!(y.same(&minus_one), "(-1, 0) did not double to (0, -1)");
}

/// The **product of the squared distances** to the two foci at `(±1/sqrt 2, 0)`.
///
/// Written so that no square root ever appears:
///
/// ```text
///   d_minus^2 * d_plus^2  =  (x^2 + y^2 + 1/2)^2 - 2 x^2
/// ```
///
/// because `(r^2 + c^2)^2 - (2 c x)^2` with `c = 1/sqrt 2`.
pub const fn distance_product_squared(x: Frac, y: Frac) -> Frac {
    let square_sum = x.mul(&x).add(&y.mul(&y));
    let half = Frac::new(1, 2);
    let ring = square_sum.add(&half);
    ring.mul(&ring).sub(&Frac::new(2, 1).mul(&x).mul(&x))
}

/// **The product of the squared distances is a quarter at every rational point of the curve — and the predicate
/// checks it on a family of them, not on four.**
///
/// The point is read from the curve's rational parametrisation, so the implication is not circular: `point_at` and
/// `on_the_curve` are different expressions, and the predicate checks that the parametrisation lands on
/// `(x^2 + y^2)^2 = x^2 - y^2` **and** that there `(x^2 + y^2 + 1/2)^2 - 2 x^2 = 1/4`. The first is an exercise in
/// expanding `v(1 + v^2)/(1 + v^4)`; the second is the Cassini law, with the square roots never taken.
///
/// The generated fuzz spec hands the predicate one word per argument, so the two words name every rational
/// parameter `p/q` with `0 <= p < 256` and `1 <= q <= 256`; the type-level witness runs the named parameters and a
/// window around them through the same predicate.
///
/// ```
/// use maph::lemniscate::{the_squared_distance_product_is_a_quarter, TheProductOfDistancesIsAHalf};
///
/// let _ = TheProductOfDistancesIsAHalf::<4>::witness();
/// // the tip, v = 1, and a point with no square roots in it, v = 1/2
/// assert!(the_squared_distance_product_is_a_quarter(1, 1));
/// assert!(the_squared_distance_product_is_a_quarter(1, 2));
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    fault(
        "the foci read against y instead of x",
        the_foci_on_the_wrong_axis
    )
)]
pub const fn the_squared_distance_product_is_a_quarter(
    numerator: usize,
    denominator: usize,
) -> bool {
    // the two words name a parameter in the window the corpus draws: `p/q` with `p < 256` and `q <= 256`
    let parameter = Frac::new((numerator % 256) as i128, (denominator % 256) as i128 + 1);
    let (x, y) = point_at(parameter);
    // the parametrisation lands on the curve ...
    on_the_curve(x, y)
        // ... and there the squared distances multiply to a quarter, so the distances to a half
        && distance_product_squared(x, y).same(&Frac::new(1, 4))
}

/// The damaged sibling: the same product with the foci read against `y` instead of `x` -- a slip that survives only
/// at the midpoint, `v = 0`, where both entries vanish.
pub const fn the_foci_on_the_wrong_axis(numerator: usize, denominator: usize) -> bool {
    let parameter = Frac::new((numerator % 256) as i128, (denominator % 256) as i128 + 1);
    let (x, y) = point_at(parameter);
    let square_sum = x.mul(&x).add(&y.mul(&y));
    let ring = square_sum.add(&Frac::new(1, 2));
    let wrong = ring.mul(&ring).sub(&Frac::new(2, 1).mul(&y).mul(&y));
    on_the_curve(x, y) && wrong.same(&Frac::new(1, 4))
}

/// The claim that the lemniscate is a **Cassini oval**: the *product* of the distances to its two
/// foci is a half, checked through the rational parametrisation at every parameter in the predicate's window
/// (`p/q` with `p < 256` and `q <= 256`) and on a `17 * 16` window of the same family by the witness. The rational
/// parametrisation covers every rational point of the curve; the *window* is what is run, not every parameter.
///
/// This is the answer to "is it just two circles?". It is two distances, but combined by
/// **multiplication**, not by addition:
///
/// ```text
///   distances added          an ellipse       two pins and a string
///   distances multiplied     a Cassini oval   two foci, no string
/// ```
///
/// With foci at `(+/-1/sqrt 2, 0)` the product is `1/2` exactly, and the curve passes through the
/// midpoint between them -- which is what makes it a figure eight rather than a pair of ovals. Every
/// check here is exact integer arithmetic: the points are rational, and the squares of the distances
/// multiply to `1/4`, so the square roots never have to exist.
///
/// The mathematics lives in [`the_squared_distance_product_is_a_quarter`], which takes any rational parameter rather
/// than four points of it; this type is its face at the named parameters, and its witness adds a `17 * 16` window of
/// the same family.
///
/// ```
/// use maph::lemniscate::{point_at, Frac, TheProductOfDistancesIsAHalf};
///
/// let _ = TheProductOfDistancesIsAHalf::<4>::witness();
/// // at (10/17, 6/17) the squared distances multiply to exactly a quarter
/// let (x, y) = point_at(Frac::new(1, 2));
/// assert_eq!(TheProductOfDistancesIsAHalf::<4>::product_at(x, y), (1, 4));
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TheProductOfDistancesIsAHalf<const POINTS: usize>;

impl<const POINTS: usize> TheProductOfDistancesIsAHalf<POINTS> {
    /// The parameters used: halves and whole numbers, so every point is rational.
    const PARAMETERS: [(i128, i128); 4] = [(1, 2), (1, 1), (2, 1), (3, 1)];

    /// The squared product of the distances at a point, as `(numerator, denominator)`.
    pub const fn product_at(x: Frac, y: Frac) -> (i128, i128) {
        let product = distance_product_squared(x, y);
        (product.numerator(), product.denominator())
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(POINTS >= 1, "one point is the least");
        assert!(
            POINTS <= Self::PARAMETERS.len(),
            "not that many rational points"
        );
        let mut index = 0usize;
        while index < POINTS {
            let (numerator, denominator) = Self::PARAMETERS[index];
            let (x, y) = point_at(Frac::new(numerator, denominator));
            assert!(on_the_curve(x, y), "the parametrisation left the curve");
            assert!(
                the_squared_distance_product_is_a_quarter(numerator as usize, denominator as usize),
                "the squared distances did not multiply to a quarter"
            );
            let (product_numerator, product_denominator) = Self::product_at(x, y);
            assert!(
                product_numerator * 4 == product_denominator,
                "the squared distances did not multiply to a quarter"
            );
            index += 1;
        }
        // and the window: every rational parameter `p/q` with `p <= 16` and `q <= 16`, which is 272 points
        let mut denominator = 1i128;
        while denominator <= 16 {
            let mut numerator = 0i128;
            while numerator <= 16 {
                assert!(
                    the_squared_distance_product_is_a_quarter(
                        numerator as usize,
                        denominator as usize
                    ),
                    "the squared distances did not multiply to a quarter in the window"
                );
                numerator += 1;
            }
            denominator += 1;
        }
        Self
    }
}

// ---------------------------------------------------------------------------
// The lemniscate sine is a double cover, and the torus is what makes it one
// ---------------------------------------------------------------------------

/// **The branch accounting for `sl`'s four declared half periods balances, and the count is forced.**
///
/// The mathematical statement -- `sl` is a 2:1 branched cover of the sphere by a torus, with four branch points at
/// the half periods -- is cited. What is **declared** here is the branch locus itself: `BRANCH_INDICES` is four
/// indices of 2, one per half period. `sl`'s construction in this module is its Taylor series, which does not reach
/// `w/2`, so the half periods are a declaration the arithmetic is consistent with and not a computed branch locus.
///
/// What is checked, from that declaration and from the topology alone:
///
/// ```text
///   torus over sphere at degree two   chi = 2*2 - defect   forces the defect to be four
///   an all-double locus               three points leave it short, five overshoot
///   the power map on the sphere       two points, a different Euler characteristic
/// ```
///
/// so four is the only all-double locus that balances, and it is not the power map's two. This is the third double
/// cover in the crate, and the three are told apart by their branch locus:
///
/// ```text
///   cover                          domain      branch points     Riemann-Hurwitz
///   cover::DoubleCover             circle      none (unramified) 0 = 2*0 - 0
///   cone: z -> z^2 on the sphere   sphere      2  (0 and inf)     2 = 2*2 - 2
///   sl: the lemniscate sine        torus       4  (declared)      0 = 2*2 - 4
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TheBranchAccountingForSLBalances;

impl TheBranchAccountingForSLBalances {
    /// The branch points of `sl`: four half periods, each meeting the second sheet once.
    pub const BRANCH_INDICES: [usize; 4] = [2, 2, 2, 2];

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the domain is a torus and the target a sphere
        let chi_torus: isize = 0;
        let chi_sphere: isize = 2;
        let degree: isize = 2;

        // the defect the Euler characteristic forces: `chi(torus) = degree * chi(sphere) - defect`
        let required = degree * chi_sphere - chi_torus;

        let over_sl = crate::ramification::defect(&Self::BRANCH_INDICES);
        assert_eq_iz(
            chi_torus,
            degree * chi_sphere - over_sl as isize,
            "the lemniscate sine does not satisfy Riemann-Hurwitz",
        );

        // and the count is forced: a three-point and a five-point all-double locus both miss the accounting, so the
        // declaration's four is the only number of double points that balances
        let over_three = crate::ramification::defect(&[2usize, 2, 2]);
        let over_five = crate::ramification::defect(&[2usize, 2, 2, 2, 2]);
        assert!(
            over_three as isize != required,
            "three double points would balance the torus, so the count is not forced"
        );
        assert!(
            over_five as isize != required,
            "five double points would balance the torus, so the count is not forced"
        );

        // and it is not the power map: two branch points, sphere domain, different Euler characteristic
        let over_power_map =
            crate::ramification::defect(&crate::ramification::ramification_of_power_map(2));
        assert!(
            over_sl != over_power_map,
            "the lemniscate's four branch points collapsed onto the power map's two"
        );
        assert!(
            over_sl == 2 * over_power_map,
            "four half periods are not twice the power map's two branch points"
        );
        // and the power map lives on the sphere, where the arithmetic gives a different Euler characteristic
        assert!(
            chi_sphere * degree - over_power_map as isize != chi_torus,
            "the sphere's power map satisfied the torus's accounting, so one of them is wrong"
        );
        Self
    }
}

/// `usize`-flavoured equality, because `assert_eq!` is not `const`.
const fn assert_eq_iz(left: isize, right: isize, message: &'static str) {
    if left != right {
        panic!("{}", message);
    }
}

// The branch points of `sl` are the **half periods**, and there are four of them because the lattice is square.
//
// `sl` vanishes at `0`, reaches `1` at `w/2`, reaches `i` at `(1+i)w/2`, and is infinite at `w` — the four corners of
// the fundamental square, whose opposite sides are identified. Four corners of one square is why the branch count is
// four and not two, and the square is why the curve has complex multiplication by the Gaussian integers.
#[maph]
fn the_four_branch_points_are_the_corners_of_the_square() {
    let corners = TheBranchAccountingForSLBalances::BRANCH_INDICES;
    // a square has four corners, and each is a point where the two sheets meet once
    assert!(corners.len() == 4, "the fundamental domain is not a square");
    let mut index = 0usize;
    while index < corners.len() {
        assert!(
            corners[index] == 2,
            "a corner of the square is not a double point"
        );
        index += 1;
    }
    // the four corners of a square, taken in pairs, are its two diagonals
    assert!(
        corners.len() % 2 == 0,
        "the corners do not pair into diagonals"
    );
}

/// The exact rational, as a node.
impl crate::defined::Defined for TheFractionAt {}

/// The step known at **run time**, as a node: the same pair of integers as [`crate::ratio::the_ratio`],
/// carried in a value instead of in the type.
///
/// One rung, two spellings -- `Ratio<N, D>` is the pair in the type, `Frac` is the pair in a value --
/// so this node rests on the ratio rather than sitting beside it.
#[maph(
    subject = crate::subject::Numbers,
    definition = r"\frac{a}{b},\quad b > 0,\quad \gcd(a, b) = 1",
    definition_typst = "a / b, b > 0, gcd(a, b) = 1"
)]
pub const fn the_fraction() -> TheFractionAt {
    crate::ratio::the_ratio();
    TheFractionAt(core::marker::PhantomData)
}

/// Is `(x, y)` a point of order **two** that is not the identity?
///
/// Order two means doubling lands on the identity, `(0, 1)`. The point `(0, 1)` itself doubles to itself, so it
/// satisfies the first test and must be excluded — an order-two point that is the identity is the trivial one, and
/// counting it would make every group's torsion at least one instead of at least zero.
pub const fn is_nontrivial_two_torsion(x: Frac, y: Frac) -> bool {
    let one = Frac::one();
    let zero = Frac::zero();
    let (doubled_x, doubled_y) = double_point(x, y);
    let doubles_to_identity = doubled_x.same(&zero) && doubled_y.same(&one);
    let is_identity = x.same(&zero) && y.same(&one);
    doubles_to_identity && !is_identity
}

/// How many of the four points with coordinates in `{-1, 0, 1}` are nontrivial points of order two?
///
/// These are the points the **rational** parametrisation can reach. The answer is not the size of the two-torsion:
/// it is how much of it the rational model sees.
pub const fn rational_two_torsion_points() -> usize {
    let one = Frac::one();
    let zero = Frac::zero();
    let minus_one = one.neg();
    let mut count = 0usize;
    if is_nontrivial_two_torsion(zero, one) {
        count += 1;
    }
    if is_nontrivial_two_torsion(zero, minus_one) {
        count += 1;
    }
    if is_nontrivial_two_torsion(one, zero) {
        count += 1;
    }
    if is_nontrivial_two_torsion(minus_one, zero) {
        count += 1;
    }
    count
}

/// The claim that **the lemniscate's two-torsion is a square** — four points, three of them not the identity.
///
/// The period lattice is `Z[i]` scaled, so the points killed by doubling are `L / 2L`, and the size of that quotient
/// is the **norm of the Gaussian integer two**, which is four. Subtracting the identity leaves three points of order
/// two.
///
/// This is the one place the lemniscate and the circle disagree in kind rather than in size, and it is the answer to
/// what squaring does to a unit:
///
/// | group | nontrivial points of order two | so squaring has |
/// |---|---|---|
/// | `Z/N`, the circle ([`crate::symbol::TwoTorsion`]) | exactly **one**, for every `N` | at most two preimages of a point |
/// | `Z[i] / 2Z[i]`, the lemniscate | **three** | four |
///
/// Three nontrivial square roots of one, on a curve whose periods are the Gaussian integers.
///
/// # Why two of the three are invisible here
///
/// The rational parametrisation reaches one of the three: `(0, -1)` doubles to the identity, while `(1, 0)` and
/// `(-1, 0)` double to `(0, -1)` and are therefore points of order **four**. The other two are the half periods
/// along `i w` and `(1 + i) w`, and they need `i` and `sqrt 2` — which is exactly what `Z[zeta_8]` already carries in
/// [`crate::eighth`], where `(zeta_8 + zeta_8^-1)^2 = 2`. The field for them is here; nothing yet spends it on this.
///
/// ```
/// use maph::lemniscate::TheTwoTorsionIsASquare;
///
/// let _ = TheTwoTorsionIsASquare::witness();
/// // four points killed by doubling: the norm of the Gaussian integer two
/// assert_eq!(TheTwoTorsionIsASquare::count(), 4);
/// assert_eq!(TheTwoTorsionIsASquare::non_identity(), 3);
/// // and the rational model reaches one of the three
/// assert_eq!(TheTwoTorsionIsASquare::reached_by_rationals(), 1);
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TheTwoTorsionIsASquare;

impl TheTwoTorsionIsASquare {
    /// The size of the two-torsion: the index of `2 Z[i]` in `Z[i]`, which is the norm of the Gaussian integer two.
    pub const fn count() -> i64 {
        let two = crate::gauss::Elem::<crate::gauss::Root<4>>::one().scale(2);
        match two.norm().as_rational() {
            Some(value) => value,
            None => panic!("the norm of the Gaussian integer two left the rationals"),
        }
    }

    /// The points of order two that are not the identity.
    pub const fn non_identity() -> i64 {
        Self::count() - 1
    }

    /// What a **cyclic** group has: one nontrivial point of order two, for every order.
    pub const fn cyclic_non_identity() -> i64 {
        1
    }

    /// How many of the three the rational parametrisation can see.
    pub const fn reached_by_rationals() -> usize {
        rational_two_torsion_points()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the lattice quotient has four points
        assert!(
            Self::count() == 4,
            "the two-torsion of the Gaussian lattice is not four points"
        );
        // three of them are not the identity
        assert!(
            Self::non_identity() == 3,
            "the non-identity part of the two-torsion is not three"
        );
        // and that is strictly more than a cyclic group ever has: the contrast, stated
        assert!(
            Self::non_identity() > Self::cyclic_non_identity(),
            "the lemniscate's two-torsion is no bigger than the circle's, so there is nothing here to say"
        );
        // two is a square in Z[zeta_8], which is why the points the rationals miss are nameable there
        let doubled_cosine = crate::eighth::twice_cosine();
        assert!(
            crate::eighth::whole_square(doubled_cosine) == 2,
            "2 is not a square in Z[zeta_8], so the missing half periods would have no field"
        );
        // and the rational model reaches exactly one of the three
        assert!(
            Self::reached_by_rationals() == 1,
            "the rational model does not reach exactly one nontrivial two-torsion point"
        );
        Self
    }
}
