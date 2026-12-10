//! The 2026 argument as virtual nodes.
//!
//! Every step is a `#[maph] fn`; a call is an edge, and the compiler refuses a missing one. Nothing here proves the
//! analytic content: the leaves are claims (checked, cited, or blank), and the bound nodes are the arithmetic.
//! The top is a **wiring** claim, not a proof of the hypothesis.
//!
//! The checkable bodies are equations, not windows: the rate identity, the cancellation inequality, the Hadamard
//! determinant, the Markov count, the Hurwitz divisibility, the Gauss product, the finite-field explicit formula,
//! Re log, and the winding count. The analytic inputs are cited by the claim they call.

use crate::binary::{AtMost, Shape, bit_length, count};
use crate::bound::ThreeImpossibilitiesOneLaw;
use crate::contour::{Complex, roots_inside, winding_image};
use crate::error::{root_bits, wobble_if_hypothesis, wobble_known, wobble_typical};
use crate::euler::collected_once;
use crate::explicit::{power, prime_side};
use crate::gauss::{Gauss, Gmod};
use crate::gram::{det_squared, hadamard_bound};
use crate::lemniscate::Frac;
use crate::lemniscate::derivative_at_zero;
use crate::limit::Nest;
use crate::linear::ASystemHasOneSolutionExactlyWhenTheObstructionVanishes;
use crate::moment::{count_at_least, second_moment};
use crate::period::{Period, cancels};
use crate::poisson::DecimationAliasesTheSpectrum;
use crate::rate::QuadraticCostMeetsBudget;
use crate::ratio::{Rate, RateType};
use crate::region::{ZeroFree, margin_at};
use crate::relog::{product_modulus, sum_of_moduli};
use crate::seesaw::has_a_single_constant;
use maph_macros::{maph, number};

/// The rate bound: `r + e = 1`, `r <= 1/2`, `e <= 1/2` leave only `r = 1/2`.
///
/// The rates are the crate's `Rate` types, not four loose integers.
///
/// ```
/// use maph::analysis::rh_map::rate_bound;
/// use maph::ratio::Rate;
///
/// // the two bounds meet at one half
/// const _: () = rate_bound::<Rate<1, 2>, Rate<1, 2>>();
/// ```
///
/// A third is not a half:
///
/// ```compile_fail
/// use maph::analysis::rh_map::rate_bound;
/// use maph::ratio::Rate;
///
/// // 1/3 + 2/3 = 1, but 1 - 1/3 is not at most 1/2
/// const _: () = rate_bound::<Rate<1, 3>, Rate<2, 3>>();
/// ```
pub const fn rate_bound<R: RateType, E: RateType>() {
    assert!(
        R::DENOMINATOR > 0 && E::DENOMINATOR > 0,
        "a rate needs a positive denominator"
    );
    assert!(
        R::NUMERATOR * E::DENOMINATOR + E::NUMERATOR * R::DENOMINATOR
            == R::DENOMINATOR * E::DENOMINATOR,
        "the rates do not sum to one"
    );
    assert!(
        2 * R::NUMERATOR <= R::DENOMINATOR,
        "r is not at most one half"
    );
    assert!(
        2 * E::NUMERATOR <= E::DENOMINATOR,
        "1 - r is not at most one half"
    );
    assert!(
        2 * R::NUMERATOR == R::DENOMINATOR,
        "the two bounds did not meet on the line"
    );
}

/// The h-cancellation bound: if `n <= d` and `h >= 0`, then `(n - d) h <= 0`.
///
/// `N: AtMost<D>` is the premise, not an assertion: the tower's structural comparison is the bound. `H` is
/// nonnegative by construction, so the product's sign is the difference's.
///
/// ```
/// use maph::analysis::rh_map::h_cancellation;
/// use maph_macros::number;
///
/// const _: () = h_cancellation::<number!(8), number!(10), number!(3)>();
/// ```
///
/// Above the diagonal the bound does not exist:
///
/// ```compile_fail
/// use maph::analysis::rh_map::h_cancellation;
/// use maph_macros::number;
///
/// // 12 is not at most 10, so `number!(12): AtMost<number!(10)>` has no impl
/// const _: () = h_cancellation::<number!(12), number!(10), number!(3)>();
/// ```
pub const fn h_cancellation<N, D, H>()
where
    N: Shape + AtMost<D>,
    D: Shape,
    H: Shape,
{
    let n = count::<N>();
    let d = count::<D>();
    let h = count::<H>();
    assert!(
        (n as i128 - d as i128) * h as i128 <= 0,
        "the h term is not nonpositive"
    );
}

/// The prime-counting error bound: the root has half the bits of the range.
pub const fn bits_bound<const X: usize>() {
    assert!(
        2 * root_bits(X) <= bit_length(X) + 1,
        "the root did not have half the bits"
    );
}

/// The wobble ladder: typical <= if the hypothesis holds <= what is known, at a height.
pub const fn wobble_bound<const LEVELS: usize>() {
    assert!(
        wobble_typical(LEVELS) <= wobble_if_hypothesis(LEVELS),
        "the typical size outgrew the hypothesised bound"
    );
    assert!(
        wobble_if_hypothesis(LEVELS) <= wobble_known(LEVELS),
        "the hypothesised bound outgrew what is known"
    );
}

/// Hadamard above and the integer floor below, for a 2x2 Gram matrix.
pub const fn gram_bound<const A: i64, const B: i64, const C: i64, const D: i64>() {
    let matrix = [[A, B], [C, D]];
    assert!(
        det_squared(matrix) <= hadamard_bound(matrix),
        "the determinant escaped Hadamard's bound"
    );
    if det_squared(matrix) != 0 {
        assert!(
            det_squared(matrix) >= 1,
            "a nonzero integer volume was below one"
        );
    }
}

/// Markov: the count above a threshold is bounded by the second moment over the threshold squared.
pub const fn markov_bound<const SIZE: usize, const THRESHOLD: i64>(family: [i64; SIZE]) {
    assert!(
        count_at_least(family, THRESHOLD) * THRESHOLD * THRESHOLD <= second_moment(family),
        "the count escaped the second moment"
    );
}

/// A nested family intersects, and the intersection contains the limit.
pub const fn limit_bound<const STEPS: usize>() {
    let nest = Nest::<STEPS>::around_one();
    assert!(nest.is_nested(), "the family was not nested");
    assert!(
        nest.contains(Frac::new(1, 1)),
        "the intersection did not contain the limit"
    );
}

/// An inert prime divides the derivative it is old enough to divide.
///
/// ```
/// use maph::analysis::rh_map::cm_bound;
///
/// const _: () = cm_bound::<9, 7>();
/// const _: () = cm_bound::<9, 3>();
/// ```
///
/// A split prime need not divide, and the bound refuses the claim:
///
/// ```compile_fail
/// use maph::analysis::rh_map::cm_bound;
///
/// // 5 is 1 mod 4, and 5 does not divide sl^(5)(0) = -12
/// const _: () = cm_bound::<5, 5>();
/// ```
pub const fn cm_bound<const ORDER: usize, const P: i64>() {
    assert!(
        derivative_at_zero(ORDER) % P as i128 == 0,
        "the inert prime did not divide the derivative"
    );
}

/// The finite-field explicit formula: the prime side is the main term.
pub const fn euler_bound<const Q: i64, const N: usize>() {
    assert!(
        prime_side(Q, N) == power(Q, N),
        "the prime side was not the main term"
    );
}

/// The index bound of the short forms: `|T| * dim S * 2 * fa(log b)^3`.
pub const fn index_bound<const TRANSLATES: usize, const DIMENSION: usize, const FACTOR: usize>()
-> usize {
    2 * TRANSLATES * DIMENSION * FACTOR
}

/// The target is filled when `filled >= (1 - 4/b^2) D`; cross-multiplied, so no fraction is ever built.
pub const fn fills_target<const B: i64, const D: i64, const FILLED: i64>() -> bool {
    (B * B - 4) * D <= B * B * FILLED
}

/// Integral forms are long: `D (h - 3E) <= c + 2 delta`.
pub const fn integral_forms_are_long<
    const D: i64,
    const H: i64,
    const E: i64,
    const C: i64,
    const DELTA: i64,
>() -> bool {
    D * (H - 3 * E) <= C + 2 * DELTA
}

/// The conclusion node of the 2026 argument, **wired, not proved**.
///
/// The analytic leaves are cited or checked. The compiler checks the bounds, the index product, the second-moment
/// fill, and the integral-form inequality — the wiring, not the entailment.
#[maph(subject = crate::subject::Analysis)]
pub fn the_exponent_is_one_half() {
    rate_bound::<Rate<1, 2>, Rate<1, 2>>();
    the_h_cancels();
    the_landau_step();
}

/// The short forms, the filled target, and the long forms meet; the common main term cancels.
///
/// The cancellation is a **bound**, not a node: if `n <= d` and `h >= 0`, then `(n - d) h <= 0`. The body checks it
/// at the diagonal and above it, then hands over the three bound nodes.
#[maph(subject = crate::subject::Analysis)]
fn the_h_cancels() {
    h_cancellation::<number!(8), number!(10), number!(3)>();
    h_cancellation::<number!(10), number!(10), number!(5)>();
    let _ = ThreeImpossibilitiesOneLaw::witness();
    the_index_bound();
    the_second_moment_fills_the_target();
    the_integral_forms_are_long();
}

/// Landau one-sidedness: an upper bound at every `epsilon` already implies the line.
///
/// The region's boundary and margin are arithmetic; the step from the region to non-vanishing is cited.
#[maph(subject = crate::subject::Analysis)]
fn the_landau_step() {
    let (n, d) = ZeroFree::<1, 100, 1_000_000>::boundary();
    assert!(n < d, "the region has no width");
    let (margin_n, margin_d) = margin_at(1_000_000);
    assert!(
        margin_n == 1 && margin_d == 100,
        "the margin is not the one the region uses"
    );
    let _ = ZeroFree::<1, 100, 1_000_000>::witness();
    the_l_series_step();
    the_uniform_conductor_step();
}

/// The short forms have an index at most `|T| dim S 2 fa(log b)^3`.
///
/// The index is a model instance; the product is the short-form bound.
#[maph(subject = crate::subject::Analysis)]
fn the_index_bound() {
    let bound = index_bound::<5, 7, 2>();
    assert!(bound == 140, "the index bound was not the product");
    assert!(137usize <= bound, "the index escaped the short-form bound");
    the_seesaw_identity();
    the_lift_budget_step();
}

/// The second moment fills `(1 - 4/b^2)` of the target.
#[maph(subject = crate::subject::Analysis)]
fn the_second_moment_fills_the_target() {
    assert!(
        fills_target::<5, 25, 21>(),
        "the second moment did not fill the target"
    );
    the_second_moment_step();
    the_twisted_zero_density();
}

/// Integral forms are long: the denominator bound keeps them from being short.
#[maph(subject = crate::subject::Analysis)]
fn the_integral_forms_are_long() {
    assert!(
        integral_forms_are_long::<10, 6, 1, 25, 3>(),
        "the integral forms escaped the denominator bound"
    );
    the_lift_budget_step();
    the_hecke_and_euler_systems();
}

/// The `L`-series as the 2026 argument uses it: the Euler product and the character layer.
#[maph(subject = crate::subject::Analysis)]
fn the_l_series_step() {
    the_euler_product_step();
    the_kronecker_and_gauss_step();
}

/// Uniformity in the conductor: `q` disappears from the answer, which is what `bound` checks.
#[maph(subject = crate::subject::Analysis)]
fn the_uniform_conductor_step() {
    the_l_series_step();
}

/// The seesaw: the indefinite lift is a fixed constant times the definite lift. The chain of theta lifts is a premise,
/// not an orphan.
#[maph(subject = crate::subject::Analysis)]
fn the_seesaw_identity() {
    // for a fixed constant, every step uses the same ratio; the per-step form is the vacuous one
    let indefinite = [6i64, 12, 18, 24, 30];
    let definite = [2i64, 4, 6, 8, 10];
    let fixed = has_a_single_constant(indefinite, definite);
    assert!(fixed.is_some(), "the lifts did not share one constant");
    let one_step = [2i64, 4, 6];
    let other_step = [1i64, 2, 4];
    assert!(
        has_a_single_constant(one_step, other_step).is_none(),
        "a per-step constant was mistaken for the fixed one"
    );
    the_theta_lifts();
    the_gram_determinant_step();
}

/// Theta lifts: the indefinite chain `Y_0 -> ... -> Y_m` and the definite chain `X_0 -> ... -> X_m`.
#[maph(subject = crate::subject::Analysis)]
fn the_theta_lifts() {
    the_theta_modularity_step();
}

/// Theta modularity, from Poisson duality and the limit machinery.
#[maph(subject = crate::subject::Analysis)]
fn the_theta_modularity_step() {
    the_poisson_step();
    the_limit_step();
}

/// The Gram sandwich: Hadamard above, the product formula below, and a nonzero integer at least one.
#[maph(subject = crate::subject::Analysis)]
fn the_gram_determinant_step() {
    gram_bound::<3, 4, 0, 5>();
    the_cm_divisibility_step();
    the_chowla_selberg_period_step();
    the_linear_algebra_step();
}

/// Hecke values and Euler systems: the denominator bound.
#[maph(subject = crate::subject::Analysis)]
fn the_hecke_and_euler_systems() {
    the_l_series_step();
}

// --- the classical zero-count branch, now wired in ------------------------------------------------

/// The 2026 twisted zero density: for almost every prime `d`, no twist zero in the box.
#[maph(subject = crate::subject::Analysis)]
fn the_twisted_zero_density() {
    the_zero_density();
    the_kronecker_and_gauss_step();
    the_second_moment_step();
}

/// A zero-density estimate: the explicit formula summed over zeros.
#[maph(subject = crate::subject::Analysis)]
fn the_zero_density() {
    the_zero_count_step();
    the_explicit_formula_step();
}

/// `N(T)`: the argument principle and the real part of the log.
#[maph(subject = crate::subject::Analysis)]
fn the_zero_count_step() {
    the_re_log_step();
    the_argument_principle_step();
}

/// `Re log z = log |z|`: a size, not an argument.
#[maph(subject = crate::subject::Analysis)]
fn the_re_log_step() {
    let pair = [Complex::new(3, 4), Complex::new(4, 3)];
    assert!(
        product_modulus(&pair) == sum_of_moduli(&pair),
        "the modulus of the product was not the product of the moduli"
    );
}

/// The argument principle: winding number = root count, for a polynomial.
#[maph(subject = crate::subject::Analysis)]
fn the_argument_principle_step() {
    the_contour_integral_step();
}

/// The contour: a square walked exactly, with the polygon-not-the-curve caveat.
#[maph(subject = crate::subject::Analysis)]
fn the_contour_integral_step() {
    let roots = [Complex::new(1, 1), Complex::new(-1, 0)];
    assert!(roots_inside(&roots, 8) == 1, "the root count moved");
    assert!(
        winding_image::<17>(&roots, 8, 2) == 1,
        "the winding number did not equal the root count"
    );
}

/// Littlewood's weight: the area under the count is the sum of the deficits.
///
/// `b - beta` is what one zero owes the window, and the staircase sum of `N` over unit steps is what the window
/// collects. The two agree exactly, which is why Littlewood can integrate a flux: the weighted count *is* the area,
/// so a bound on the boundary bounds every count inside it. No real number appears.
#[maph(subject = crate::subject::Analysis)]
fn the_littlewood_weight_is_the_area_under_the_count() {
    // three zeros, real parts 1, 1 and 4, over the window 0..5
    const ZEROS: [usize; 3] = [1, 1, 4];
    const TOP: usize = 5;
    let mut owed = 0usize;
    let mut index = 0usize;
    while index < ZEROS.len() {
        owed += TOP - ZEROS[index];
        index += 1;
    }
    let mut collected = 0usize;
    let mut height = 0usize;
    while height < TOP {
        let mut counted = 0usize;
        let mut which = 0usize;
        while which < ZEROS.len() {
            if ZEROS[which] <= height {
                counted += 1;
            }
            which += 1;
        }
        collected += counted;
        height += 1;
    }
    assert!(
        owed == collected,
        "the weight a zero owes is not the area it stands on"
    );
}

/// The area caps the count: Littlewood's inequality, as one comparison.
///
/// Every zero above `height` is owed less than `TOP - height`, so `N * (TOP - height)` is at most the area. That is
/// the step that turns a bound on the flux into a bound on a count, which is the only thing the lemma is for.
#[maph(subject = crate::subject::Analysis)]
fn the_area_caps_the_count() {
    const ZEROS: [usize; 3] = [1, 1, 4];
    const TOP: usize = 5;
    const HEIGHT: usize = 1;
    let mut area = 0usize;
    let mut index = 0usize;
    while index < ZEROS.len() {
        area += TOP - ZEROS[index];
        index += 1;
    }
    let mut count = 0usize;
    let mut which = 0usize;
    while which < ZEROS.len() {
        if ZEROS[which] <= HEIGHT {
            count += 1;
        }
        which += 1;
    }
    assert!(
        count * (TOP - HEIGHT) <= area,
        "the count at a height outran the area that pays for it"
    );
}

/// The step, known at compile time, as a node.
impl crate::defined::Defined for TheLittlewoodLemmaAt {}

/// Littlewood's lemma, as the equation the flux form states.
///
/// The weighted zero count is the flux of `log|f|` up the two vertical sides plus the circulation of `arg f` along
/// the two horizontal ones. One equation carries both halves of the module header's sentence: the sizes are the
/// sides, and the turns are the top and the bottom.
///
/// The premise is the argument principle's: `f` is non-zero on the boundary, so every edge has a continuous
/// argument and the branch of `log f` is anchored at one corner. Drop it and the right-hand side is not defined.
#[maph(
    subject = crate::subject::Analysis,
    definition = r"2\pi\sum_{\rho\in R}(b-\beta_\rho) = \int_0^T \log|f(b+it)|\,dt - \int_0^T \log|f(a+it)|\,dt + \int_a^b \arg f(\sigma)\,d\sigma - \int_a^b \arg f(\sigma+iT)\,d\sigma",
    definition_typst = "2 pi sum_(rho in R) (b - beta_rho) = integral_0^T log abs(f(b + i t)) dif t - integral_0^T log abs(f(a + i t)) dif t + integral_a^b arg f(sigma) dif sigma - integral_a^b arg f(sigma + i T) dif sigma",
    rule(
        "the weight is the area under the count",
        "b - beta is what a zero owes the window, and the staircase sum of N is what the window collects",
        "the_littlewood_weight_is_the_area_under_the_count"
    ),
    rule(
        "the area caps the count",
        "N at a height, times the height above it, is at most the area, so a flux bound is a count bound",
        "the_area_caps_the_count"
    ),
    rule(
        "the sources inside are the flux through the boundary",
        "the discrete divergence theorem on the graph: the interior Laplacian sums to the crossing flux, which is Gauss's law",
        "the_interior_sources_are_the_flux_through_the_boundary"
    ),
    rule(
        "the weight is a moment of the flux",
        "Green's identity on a graph: weighting by position makes the weighted count the first moment of the same field",
        "the_weight_is_a_moment_of_the_flux"
    )
)]
pub const fn the_littlewood_lemma() -> TheLittlewoodLemmaAt {
    the_littlewood_weight_is_the_area_under_the_count();
    the_area_caps_the_count();
    // the flux side, through the graph Laplacian: the sources inside are the boundary flux, and the weight is that
    // flux's first moment
    crate::analysis::laplacian_claims::the_interior_sources_are_the_flux_through_the_boundary();
    crate::analysis::laplacian_claims::the_weight_is_a_moment_of_the_flux();
    TheLittlewoodLemmaAt(core::marker::PhantomData)
}

/// The step: the flux form of the argument principle, whose arithmetic is the weight and the cap.
#[maph(subject = crate::subject::Analysis)]
fn the_littlewood_step() {
    the_littlewood_lemma();
}

/// The explicit formula: the prime side and the zero side, joined by the dual index set.
#[maph(subject = crate::subject::Analysis)]
fn the_explicit_formula_step() {
    euler_bound::<2, 2>();
    assert!(
        crate::explicit::irreducibles(2, 2) == crate::explicit::irreducibles_by_division(2),
        "the two irreducible counts disagreed"
    );
    the_prime_counting_error_step();
    the_wobble_step();
    the_limit_step();
}

/// `psi(x) - x`: the root has half the bits of the range, checked as exact bit arithmetic.
#[maph(subject = crate::subject::Analysis)]
fn the_prime_counting_error_step() {
    bits_bound::<16>();
}

/// The wobble `S(T)`: the three rungs, with the analytic sizes cited and the order checked.
///
/// The rungs come down the **theta-lift chain**, not out of the argument principle: the 2026 outline buys the
/// sizes with divisibility that grows linearly in the number `m` of lifts against a cost quadratic in `m`, which
/// is [`the_theta_lifts`] and [`the_lift_budget_step`]. The zero count stays because the ladder is a ladder of
/// *counting* -- `N(T)` is what the wobble is the error of -- so both edges are real and neither replaces the
/// other. Before this edge the ladder hung off [`the_zero_count_step`] alone, which is the classical route.
#[maph(subject = crate::subject::Analysis)]
fn the_wobble_step() {
    wobble_bound::<20>();
    the_theta_lifts();
    the_lift_budget_step();
    the_zero_count_step();
}

// --- leaves: each is a real equation or a cited claim ---------------------------------------------

/// The Euler product's counting fact: every whole number has one vector of prime exponents.
#[maph(subject = crate::subject::Analysis)]
fn the_euler_product_step() {
    collected_once::<number!(2), number!(1), number!(0), number!(0)>();
}

/// `|tau|^2 = q` and `tau^2 = chi(-1) q`, at the character the four tables agree on.
#[maph(subject = crate::subject::Analysis)]
fn the_kronecker_and_gauss_step() {
    let gauss = Gauss::<Gmod<4>>::show();
    match gauss.squared_modulus() {
        Some(value) => assert!(value == 4, "|tau|^2 was not the modulus"),
        None => panic!("|tau|^2 was not a whole number"),
    }
    match gauss.squared() {
        Some(value) => assert!(value == -4, "tau^2 was not the parity times the modulus"),
        None => panic!("tau^2 was not a whole number"),
    }
}

/// Linear gain against quadratic cost: the budget sets the largest chain.
#[maph(subject = crate::subject::Analysis)]
fn the_lift_budget_step() {
    assert!(
        QuadraticCostMeetsBudget::<100>::fits(10),
        "ten steps did not fit"
    );
    assert!(
        !QuadraticCostMeetsBudget::<100>::fits(11),
        "eleven steps did fit"
    );
}

/// The second moment as the bridge from an average to a count; Parseval is the same fact twice.
#[maph(subject = crate::subject::Analysis)]
fn the_second_moment_step() {
    markov_bound::<4, 3>([3i64, 0, 0, 0]);
}

/// CM divisibility in the lemniscate model: inert primes divide the derivatives they are old enough to divide.
#[maph(subject = crate::subject::Analysis)]
fn the_cm_divisibility_step() {
    cm_bound::<9, 7>();
    cm_bound::<9, 3>();
    assert!(
        derivative_at_zero(5) % 5 != 0,
        "the split 5 divided the fifth derivative"
    );
}

/// The Chowla–Selberg period as a symbol with rules: positive, and it cancels from both sides.
#[maph(subject = crate::subject::Analysis)]
fn the_chowla_selberg_period_step() {
    let omega = Period::of(-4);
    assert!(omega.discriminant() == -4, "the symbol lost its field");
    assert!(
        cancels(-2, 3),
        "a positive symbol did not preserve the inequality"
    );
    assert!(!cancels(3, -2), "the symbol was not positive");
}

/// Linear algebra: a system has one solution exactly when the obstruction vanishes.
#[maph(subject = crate::subject::Analysis)]
fn the_linear_algebra_step() {
    let _ = ASystemHasOneSolutionExactlyWhenTheObstructionVanishes::witness();
}

/// Finite Poisson duality: periodising samples the spectrum; decimating aliases it.
#[maph(subject = crate::subject::Analysis)]
fn the_poisson_step() {
    let _ = DecimationAliasesTheSpectrum::witness();
}

/// Limits as nested brackets: a limit exists and is where the intersection is.
#[maph(subject = crate::subject::Analysis)]
fn the_limit_step() {
    limit_bound::<8>();
}
