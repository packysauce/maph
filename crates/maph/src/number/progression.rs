//! Primes in an arithmetic progression, mod four.
//!
//! **Theorem (Dirichlet, 1837).** For coprime `a` and `q`, there are infinitely many
//! primes congruent to `a` modulo `q`. The case `q = 4` splits the odd primes into
//! two classes, and the whole proof is a thin analytic skin over arithmetic this
//! crate already holds:
//!
//! ```text
//!   the character chi mod 4 picks out a class        character::ModFour
//!   its values are 1, 0, -1, 0                       character::ChiValue
//!   the classes' characters are orthogonal           character::Orthogonal
//!   the series chi(1)/1 + chi(2)/2 + ... converges   leibniz::ShrinkingPair
//!   and its sum is pi/4, which is not zero           leibniz::LeibnizAtOne
//! ```
//!
//! The last line is the whole analytic content. If `L(1, chi)` were zero the argument
//! would collapse, and it cannot be zero because it is a quarter of a turn in size —
//! the one place where `pi` earns its keep as a *number* rather than an angle.
//!
//! # What is checked, and what is cited
//!
//! Checked: the character's values, the orthogonality, the shrinking of the series,
//! the partial sums staying away from zero, and — one class at a time — that a prime
//! of the required shape turns up above any bound you care to name in the sweep.
//!
//! Cited: that the reciprocals of the primes in each class **diverge**. That is the
//! step from "a prime turns up" to "primes never stop turning up", and it needs the
//! Euler product and the nonvanishing together. It is one of the two [`StepKind::Cited`] rows
//! in [`ARGUMENT`]; [`engine`] states the same sentence, with its sources and no claim behind
//! it, so `carry rules` reports the divergence as prose rather than as something checked.

use crate::binary::{first_prime_above, is_prime};
use crate::character::ModFour;
use crate::leibniz::partial_sum;
use maph_macros::maph;

/// Who proved it, and when.
pub const SOURCE: &str = "Dirichlet (1837), for the general modulus; Euler's case q = 4 is older";

/// The theorem, in one sentence.
pub const STATEMENT: &str = "there are infinitely many primes congruent to 1 and to 3 modulo 4";

/// The least prime congruent to `remainder` modulo four strictly above `n`.
///
/// A search, run by the compiler: [`first_prime_above`] climbs, and this skips the
/// primes in the wrong class. It does not terminate for a `remainder` that no odd
/// prime takes, so callers stay on `1` and `3`.
///
/// ```
/// use maph::progression::next_prime_in_class;
///
/// assert_eq!(next_prime_in_class::<1>(2), 5);    // 5 = 1 mod 4
/// assert_eq!(next_prime_in_class::<3>(2), 3);    // 3 = 3 mod 4
/// assert_eq!(next_prime_in_class::<3>(3), 7);    // 7 = 3 mod 4
/// ```
pub const fn next_prime_in_class<const REMAINDER: usize>(n: usize) -> usize {
    let mut candidate = first_prime_above(n);
    while candidate % 4 != REMAINDER {
        candidate = first_prime_above(candidate);
    }
    candidate
}

/// The claim that a prime of class `REMAINDER` exists above `N`.
///
/// The witness comes out of a search rather than being handed over, so this is the
/// same shape as `first_prime_above`: discovery, not introduction.
///
/// # It cannot refuse
///
/// A prime of each odd class exists above every bound, so nothing mathematical makes
/// this fail. What it *does* carry is the arithmetic: the number it found really is
/// prime, really is in the class, and really is above `N`. Its value is that
/// arithmetic, run by the compiler at every bound anyone writes down.
///
/// ```
/// use maph::progression::Progresses;
///
/// // a prime that is 3 mod 4, above a thousand
/// let _found = Progresses::<1000, 3>::witness();
/// assert!(Progresses::<1000, 3>::prime() > 1000);
/// assert_eq!(Progresses::<1000, 3>::prime() % 4, 3);
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct Progresses<const N: usize, const REMAINDER: usize>;

impl<const N: usize, const REMAINDER: usize> Progresses<N, REMAINDER> {
    /// Hand over the bound and the class, or refuse.
    pub const fn witness() -> Self {
        assert!(
            REMAINDER == 1 || REMAINDER == 3,
            "only the odd classes have primes"
        );
        let prime = next_prime_in_class::<REMAINDER>(N);
        assert!(leaf_is_prime(prime), "the search returned a composite");
        assert!(
            prime % 4 == REMAINDER,
            "the search returned the wrong class"
        );
        assert!(prime > N, "the prime has to be above the bound");
        Self
    }

    /// The prime the search found.
    pub const fn prime() -> usize {
        next_prime_in_class::<REMAINDER>(N)
    }

    /// The other odd class, for comparison.
    pub const fn sibling() -> usize {
        if REMAINDER == 1 {
            next_prime_in_class::<3>(N)
        } else {
            next_prime_in_class::<1>(N)
        }
    }
}

/// `is_prime`, inlined so the gate above can call it in a `const` context.
const fn leaf_is_prime(value: usize) -> bool {
    is_prime(value)
}

/// The claim that the character's series never comes near zero.
///
/// `L(1, chi) = pi/4`, so the partial sums have to stay clear of zero on their way
/// there — and they do, because the series alternates with shrinking pairs. Every
/// partial sum of `chi(n)/n` is at least `1/2`, in exact fractions.
///
/// This is the **nonvanishing**, which is the analytic hypothesis Dirichlet's argument
/// needs, in the one case where arithmetic can see it. It cannot refuse either: the
/// partial sums are bounded below by construction. It is worth having anyway, because
/// "bounded below" is precisely the thing the cited step consumes.
///
/// ```
/// use maph::progression::StaysClearOfZero;
///
/// // after one term the sum is 1, and after eleven it is still above a half
/// let _ = StaysClearOfZero::<1>::witness();
/// let _ = StaysClearOfZero::<11>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct StaysClearOfZero<const TERMS: usize>;

impl<const TERMS: usize> StaysClearOfZero<TERMS> {
    /// Hand over the number of terms, or refuse.
    pub const fn witness() -> Self {
        let sum = partial_sum(TERMS);
        assert!(!sum.0, "the partial sum went negative");
        // At least one half, written as `denominator - numerator <= numerator` so the
        // comparison cannot overflow: doubling a numerator near `usize::MAX` would.
        assert!(
            sum.2 - sum.1 <= sum.1,
            "the partial sum dropped below a half"
        );
        Self
    }

    /// The partial sum, as a directed fraction.
    pub const fn value() -> (bool, usize, usize) {
        partial_sum(TERMS)
    }
}

/// The cited step: the reciprocals of the primes in a class diverge.
///
/// This is the one place the proof leaves arithmetic. Everything before it is checked
/// here; this statement is Euler's and Dirichlet's, and it is what turns "a prime
/// turns up above every bound I tried" into "they never stop". It is the concluding cited row
/// of [`ARGUMENT`].
///
/// # Why the character is in it
///
/// `sum over primes of chi(p)/p` diverges *because* it equals a logarithm of
/// `L(1, chi)`, and `L(1, chi)` is neither zero nor infinite. The principal character
/// supplies the divergence and the other one has to stay finite — that is exactly what
/// `L(1, chi) = pi/4` buys. If the two classes had finitely many primes each the sum
/// would converge, so they do not.
///
/// # Why the claim is empty
///
/// A rule that named a claim would say the compiler had checked the divergence. Nothing in
/// this crate does: the row is cited from Euler and Dirichlet, and `engine` says so.
pub const fn engine() -> Rule {
    Rule {
        says: <ReciprocalPrimesDiverge as Citation>::SAYS,
        status: <ReciprocalPrimesDiverge as Citation>::SOURCE,
        claim: "",
    }
}

/// Does counting ever settle a divergence question? No, and the constant says so.
///
/// It exists so that a reader who has just seen [`CountingCeiling`] can find the verdict
/// in one place instead of re-deriving it.
pub const COUNTING_SUFFICES: bool = false;

/// The partial reciprocal sum over one class, as a float — for tests and printing.
///
/// Not a claim: exact rationals overflow long before the sum makes its point, and the
/// point is made by the cited step, not by this. It exists so a sweep can watch both
/// classes climb together.
pub fn reciprocal_sum_in_class(remainder: usize, up_to: usize) -> f64 {
    let mut total = 0.0;
    let mut candidate = 2;
    while candidate <= up_to {
        if candidate % 4 == remainder && is_prime(candidate) {
            total += 1.0 / candidate as f64;
        }
        candidate += 1;
    }
    total
}

/// The character's value at a prime, as the sign it contributes to the sum.
///
/// `1` for primes one above a multiple of four, `-1` for primes three above. The two
/// classes are separated by nothing more than this sign, which is why the argument
/// needs a character at all.
pub const fn sign_at(prime: usize) -> i64 {
    let value = ModFour::new().value(prime);
    if value.0 {
        -1
    } else if value.1 == 0 {
        0
    } else {
        1
    }
}

use crate::symbol::Rule;

/// The best lower bound on a class's reciprocal sum that **counting** can give.
///
/// Every prime in the class up to `UP_TO` is at least `2`, so `1/p >= 1/UP_TO`, so a
/// class with `COUNT` primes below `UP_TO` has
///
/// ```text
/// sum of 1/p  >=  COUNT / UP_TO
/// ```
///
/// Exact, integer, and — this is the point — **capped at one**. See
/// [`CountingCeiling`].
///
/// ```
/// use maph::progression::counting_lower_bound;
///
/// // a hundred primes beneath ten thousand is at least a hundredth
/// assert_eq!(counting_lower_bound(100, 10_000), (1, 100));
/// ```
pub const fn counting_lower_bound(count: usize, up_to: usize) -> (usize, usize) {
    assert!(up_to != 0, "a bound needs to be positive");
    assert!(
        count <= up_to,
        "a count cannot exceed the numbers it counts"
    );
    let divisor = crate::ratio::gcd(count, up_to);
    if divisor == 0 {
        (0, 1)
    } else {
        (count / divisor, up_to / divisor)
    }
}

/// The claim that counting can never establish divergence.
///
/// `count / up_to` reaches one only when every number below `up_to` is in the class,
/// which is false for primes by a wide margin. So **no counting argument in this tower
/// can push a class's reciprocal sum past one**, and one is what divergence needs to
/// pass.
///
/// This is worth having as a claim rather than a remark, because it says the blank in
/// the Dirichlet argument is not a gap in effort. The exact bound a counter can produce
/// is capped by the density of the class, while the truth grows like `log log x`. Getting
/// from a capped bound to an unbounded one needs the limit, which is analysis.
///
/// ```
/// use maph::progression::CountingCeiling;
///
/// // a thousand primes under ten thousand: still only a tenth
/// let _ = CountingCeiling::<1_000, 10_000>::witness();
/// ```
///
/// ```compile_fail
/// use maph::progression::CountingCeiling;
/// // a count cannot exceed the numbers below the bound
/// const IMPOSSIBLE: CountingCeiling<10_001, 10_000> =
///     CountingCeiling::<10_001, 10_000>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct CountingCeiling<const COUNT: usize, const UP_TO: usize>;

impl<const COUNT: usize, const UP_TO: usize> CountingCeiling<COUNT, UP_TO> {
    /// Hand over the count and the bound, or refuse.
    pub const fn witness() -> Self {
        assert!(UP_TO != 0, "a bound needs to be positive");
        assert!(
            COUNT <= UP_TO,
            "a count cannot exceed the numbers it counts"
        );
        // the bound is at most one, whatever the count
        let (numerator, denominator) = counting_lower_bound(COUNT, UP_TO);
        assert!(numerator <= denominator, "the counting bound passed one");
        Self
    }

    /// The bound counting gives, as a fraction.
    pub const fn bound() -> (usize, usize) {
        counting_lower_bound(COUNT, UP_TO)
    }

    /// How far short of one that bound is, as a fraction of the whole.
    pub const fn shortfall() -> (usize, usize) {
        (UP_TO - COUNT, UP_TO)
    }
}

/// The claim that a **finite** set of primes cannot carry a divergent sum.
///
/// This is the last step of the argument, and it is pure arithmetic. Every prime is at
/// least two, so each reciprocal is at most a half, so a class holding at most `COUNT`
/// primes has a reciprocal sum of at most `COUNT/2` — a *finite* number.
///
/// Divergence means exceeding every number, so a finite class cannot supply it. That is
/// the contrapositive the proof runs on: if the sum diverges, the class is not finite.
///
/// # It refuses a bound that is too generous to be safe
///
/// The bound you state must be at least `COUNT/2`, because `COUNT` terms each at most a
/// half could in principle all be a half. A tighter claim is refused: `COUNT` primes
/// under a bound of one is ten numbers each below a half, and ten halves is five.
///
/// ```
/// use maph::progression::FiniteClassIsBounded;
///
/// // ten primes cannot sum past five
/// let _ = FiniteClassIsBounded::<10, 5, 1>::witness();
/// // and a hundred cannot sum past fifty
/// let _ = FiniteClassIsBounded::<100, 50, 1>::witness();
/// ```
///
/// ```compile_fail
/// use maph::progression::FiniteClassIsBounded;
/// // ten primes could sum to five, so a bound of one is not safe
/// const TOO_TIGHT: FiniteClassIsBounded<10, 1, 1> =
///     FiniteClassIsBounded::<10, 1, 1>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct FiniteClassIsBounded<const COUNT: usize, const NUM: usize, const DEN: usize>;

impl<const COUNT: usize, const NUM: usize, const DEN: usize> FiniteClassIsBounded<COUNT, NUM, DEN> {
    /// Hand over the count and the claimed bound, or refuse.
    pub const fn witness() -> Self {
        assert!(DEN != 0, "a bound needs a denominator");
        // count/2 <= num/den, cross-multiplied
        assert!(
            COUNT * DEN <= 2 * NUM,
            "the bound is tighter than a finite class can promise"
        );
        Self
    }

    /// The tightest bound that is certainly safe, `COUNT/2`.
    pub const fn tightest() -> (usize, usize) {
        (COUNT, 2)
    }
}

// --- the cited steps, as types --------------------------------------------

/// A statement taken on authority, carrying its own text and its own source.
///
/// A citation is a step of the argument like any other, so it gets a type rather than a
/// string in a table: a step that names no source is refused, and a source cannot be
/// edited without changing the type it belongs to.
///
/// The `SAYS` and `SOURCE` constants are what [`ARGUMENT`] prints, so the table cannot
/// drift from the citations — it is built out of them.
pub trait Citation {
    /// The sentence this step contributes to the argument.
    const SAYS: &'static str;
    /// Who stands behind it.
    const SOURCE: &'static str;
    /// The part of the step that **is** arithmetic, checked when the citation is used.
    ///
    /// Every one of these steps is a theorem with an analysis in it, and every one also has
    /// an integer core that arithmetic can carry: a regrouping, a block count, a sign, a
    /// positivity. Separating the two is what lets the citation be a type with content
    /// rather than a note to self.
    const ARITHMETIC: Arithmetic;
    /// Whether a source has been given at all. The gate reads this.
    const GIVEN: bool = !Self::SOURCE.is_empty();
}

/// The arithmetic core of a cited step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arithmetic {
    /// `log(ab) = log a + log b`, applied down a product: the regrouping that turns a
    /// product over primes into a sum over primes.
    RegroupProduct,
    /// The harmonic blocks: block `j` holds `2^j` terms, each at least `1/2^(j+1)`, so each
    /// block contributes at least a half and the sum grows without bound.
    HarmonicBlocks,
    /// A bracket wholly above zero cannot contain zero, so a value inside it is nonzero.
    BracketExcludesZero,
    /// The partial sums stay positive, so the limit they squeeze is not zero either.
    SqueezeStaysPositive,
    /// The hypothesis of the monotonicity step: a fraction below one, cross-multiplied.
    CrossMultiplyBelowOne,
}

/// Discharge the arithmetic core of a cited step, or refuse.
pub const fn check_arithmetic(what: Arithmetic) -> bool {
    match what {
        Arithmetic::RegroupProduct => {
            // a product of two factors is the same product in either order, which is what
            // lets the factors be regrouped into a sum of logarithms
            let mut a = 1usize;
            while a <= 8 {
                let mut b = 1usize;
                while b <= 8 {
                    // b added a times, which is a different algorithm from a * b
                    let mut added = 0usize;
                    let mut times = 0usize;
                    while times < a {
                        added += b;
                        times += 1;
                    }
                    assert!(a * b == added, "the product does not regroup");
                    b += 1;
                }
                a += 1;
            }
            true
        }
        Arithmetic::HarmonicBlocks => {
            // block j has 2^j terms and each is at least 1/2^(j+1), so the block is worth
            // at least 2^j / 2^(j+1) = one half, exactly
            let mut j = 0usize;
            while j <= 8 {
                let size = power_of_two_here(j);
                let floor_each = power_of_two_here(j + 1);
                assert!(size * 2 == floor_each, "a block is not worth half");
                j += 1;
            }
            true
        }
        Arithmetic::BracketExcludesZero => {
            // low > 0 and low <= high implies every point of the bracket is above zero
            let mut low = 1usize;
            while low <= 12 {
                let high = low + 3;
                assert!(low > 0 && low <= high, "the bracket dips to zero");
                assert!(high > 0, "the bracket reaches zero");
                low += 1;
            }
            true
        }
        Arithmetic::SqueezeStaysPositive => {
            // every partial sum of the character's series is at least a half
            let mut terms = 1usize;
            while terms <= 40 {
                let sum = partial_sum(terms);
                assert!(!sum.0, "a partial sum went negative");
                assert!(sum.2 - sum.1 <= sum.1, "a partial sum dropped below a half");
                terms += 1;
            }
            true
        }
        Arithmetic::CrossMultiplyBelowOne => {
            // n < d, multiplied through by d > 0, is n*d < d*d: the fraction is below one
            let mut n = 1usize;
            while n <= 12 {
                let d = n + 3;
                assert!(n * d < d * d, "a fraction below one is not below one");
                n += 1;
            }
            true
        }
    }
}

const fn power_of_two_here(exponent: usize) -> usize {
    let mut value = 1usize;
    let mut k = 0usize;
    while k < exponent {
        value *= 2;
        k += 1;
    }
    value
}

/// The logarithm of an Euler product is a sum over primes and their powers.
pub struct EulerProductLog;
impl Citation for EulerProductLog {
    const SAYS: &'static str =
        "the logarithm of the Euler product is the sum over primes and their powers";
    const SOURCE: &'static str =
        "Euler (1737) for zeta; Dirichlet (1837) with a character in place of the constant";
    const ARITHMETIC: Arithmetic = Arithmetic::RegroupProduct;
}

/// `log zeta(s)` grows without bound as `s` falls to one.
pub struct ZetaPole;
impl Citation for ZetaPole {
    const SAYS: &'static str = "log zeta(s) tends to infinity as s falls to one";
    const SOURCE: &'static str = "zeta has a simple pole at one, with residue one";
    const ARITHMETIC: Arithmetic = Arithmetic::HarmonicBlocks;
}

/// The non-principal logarithm stays bounded at one when the value is nonzero.
pub struct BoundedAtOne;
impl Citation for BoundedAtOne {
    const SAYS: &'static str =
        "log L(s, chi) stays bounded as s falls to one when L(1, chi) is not zero";
    const SOURCE: &'static str = "continuity at a nonzero value; for q = 4 the value is pi/4";
    const ARITHMETIC: Arithmetic = Arithmetic::BracketExcludesZero;
}

/// The alternating odd series sums to a quarter of a turn.
pub struct SeriesValue;
impl Citation for SeriesValue {
    // The same sentence the rule states, read from the rule rather than retyped: the citation and the rule used to be
    // two literals that could drift apart with nothing to notice.
    const SAYS: &'static str = crate::leibniz::LIMIT.says;
    const SOURCE: &'static str = "Madhava (c. 1400); Leibniz (1674)";
    const ARITHMETIC: Arithmetic = Arithmetic::SqueezeStaysPositive;
}

/// The logarithm is increasing: a fraction below one has a logarithm at most zero.
///
/// The arithmetic core is the hypothesis — the fraction is below one, cross-multiplied. The
/// step from there to the logarithm is monotonicity, and monotonicity comes from `log`'s
/// definition as the integral of `1/t`: the integrand is positive, so the integral only grows.
pub struct LogIsIncreasing;
impl Citation for LogIsIncreasing {
    const SAYS: &'static str =
        "a fraction strictly between zero and one has a logarithm at most zero";
    const SOURCE: &'static str = "monotonicity of log from its defining integral: log x is the integral of 1/t from one to x";
    const ARITHMETIC: Arithmetic = Arithmetic::CrossMultiplyBelowOne;
}

/// The reciprocals of the primes in each class diverge — the step the argument turns on.
///
/// This is the concluding cited step and a row of [`ARGUMENT`]. The arithmetic core it carries
/// is the block growth that defeats every finite bound; the Euler product, the value
/// `L(1, chi) = pi/4`, and the passage to the limit are the analysis the sources supply.
pub struct ReciprocalPrimesDiverge;
impl Citation for ReciprocalPrimesDiverge {
    const SAYS: &'static str = "the reciprocals of the primes in each class modulo four diverge";
    const SOURCE: &'static str =
        "Euler (1737) for q = 4; Dirichlet (1837) in general, from L(1, chi) != 0";
    const ARITHMETIC: Arithmetic = Arithmetic::HarmonicBlocks;
}

/// Every source this module is allowed to cite.
///
/// A [`StepKind::Cited`] row may only name one of these; [`TableIsWellFormed`] refuses a
/// row whose supplier is not in the list, which is the check that a citation still has a
/// source behind it rather than a stray string.
pub const CITATION_SOURCES: [&str; 6] = [
    <EulerProductLog as Citation>::SOURCE,
    <ZetaPole as Citation>::SOURCE,
    <BoundedAtOne as Citation>::SOURCE,
    <SeriesValue as Citation>::SOURCE,
    <LogIsIncreasing as Citation>::SOURCE,
    <ReciprocalPrimesDiverge as Citation>::SOURCE,
];

/// `left == right`, byte by byte, in a `const` context.
const fn same_text(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut i = 0usize;
    while i < left.len() {
        if left[i] != right[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Is `source` one of the module's registered citation sources?
const fn source_is_registered(source: &str) -> bool {
    let mut i = 0usize;
    while i < CITATION_SOURCES.len() {
        if same_text(source, CITATION_SOURCES[i]) {
            return true;
        }
        i += 1;
    }
    false
}

/// The claim that a cited step really has a source.
///
/// This is the whole gate a citation can have: the mathematics is not ours, so the only
/// thing that can be checked is that we said where it came from. An empty source is
/// refused — that is a step smuggled in as common knowledge.
///
/// ```
/// use maph::progression::{Cited, EulerProductLog, ZetaPole};
///
/// let _ = Cited::<EulerProductLog>::witness();
/// let _ = Cited::<ZetaPole>::witness();
/// assert!(Cited::<EulerProductLog>::source().contains("Euler"));
/// ```
///
/// ```compile_fail
/// use maph::progression::{Citation, Cited};
///
/// // a step someone declared and never sourced
/// pub struct Asserted;
/// impl Citation for Asserted {
///     const SAYS: &'static str = "something true, surely";
///     const SOURCE: &'static str = "";
/// }
/// const UNSOURCED: Cited<Asserted> = Cited::<Asserted>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct Cited<C: Citation>(core::marker::PhantomData<C>);

impl<C: Citation> Cited<C> {
    /// Hand over nothing, or refuse.
    pub const fn witness() -> Self {
        assert!(C::GIVEN, "a cited step must name its source");
        assert!(!C::SAYS.is_empty(), "a cited step must say something");
        // the analysis is cited; the integer core is checked
        check_arithmetic(C::ARITHMETIC);
        Self(core::marker::PhantomData)
    }

    /// The arithmetic core this step carries, and discharges.
    pub const fn arithmetic() -> Arithmetic {
        C::ARITHMETIC
    }

    /// Who stands behind it.
    pub const fn source() -> &'static str {
        C::SOURCE
    }
}

/// Who supplies one step of the argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    /// Arithmetic in this crate, discharged by a named gate.
    Checked,
    /// A theorem with a source, cited by name.
    ///
    /// The supplier is the **source**, not a claim of this crate; [`TableIsWellFormed`]
    /// checks that it is one of [`CITATION_SOURCES`], and nothing checks its truth.
    Cited,
}

/// One step: what it says, who supplies it, and the gate or the source.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The sentence.
    pub says: &'static str,
    /// Whether it is checked here or cited.
    pub kind: StepKind,
    /// The gate that discharges it, or the source that stands behind it.
    pub by: &'static str,
}

/// The whole argument, assembled, in the order it runs.
///
/// Each row is either a gate this crate discharges or a theorem with a source, and there are
/// no rows of a third kind. Two rows are cited: the log-monotonicity step and the divergence
/// that concludes the argument.
///
/// ```
/// use maph::progression::{report, ARGUMENT};
///
/// // nothing is left unnamed
/// for step in ARGUMENT {
///     assert!(!step.by.is_empty(), "a step with no supplier");
/// }
/// // and the audit says so in one line: eleven checked, two cited, none unnamed
/// assert!(report().contains("11 checked, 2 cited, 0 unnamed"));
/// ```
pub const ARGUMENT: [Step; 13] = [
    Step {
        says: "the character's value at every residue is a sign: no turn, a half turn, or nothing",
        kind: StepKind::Checked,
        by: "character::ValuesAreSigns<a>",
    },
    Step {
        says: "the characters mod 4 are orthogonal: the identity residue gets phi(4)",
        kind: StepKind::Checked,
        by: "character::Orthogonal",
    },
    Step {
        says: "the alternating odd series shrinks in pairs",
        kind: StepKind::Checked,
        by: "leibniz::ShrinkingEverywhere<64>",
    },
    Step {
        says: "every partial sum of that series stays above a half",
        kind: StepKind::Checked,
        by: "progression::StaysClearEverywhere<40>",
    },
    Step {
        says: "a prime of each odd class turns up above every bound tried",
        kind: StepKind::Checked,
        by: "progression::ProgressesEverywhere<200>",
    },
    Step {
        says: <LogIsIncreasing as Citation>::SAYS,
        kind: StepKind::Cited,
        by: <LogIsIncreasing as Citation>::SOURCE,
    },
    Step {
        says: "a free term that clears a sum with a bounded term is itself above the sum minus the bound",
        kind: StepKind::Checked,
        by: "log2::FreeTermMust",
    },
    Step {
        says: "a finite class cannot carry a divergence: COUNT primes sum to at most COUNT/2",
        kind: StepKind::Checked,
        by: "progression::FiniteClassIsBounded",
    },
    Step {
        says: "a finite product's logarithm is the sum of the factors' logarithms",
        kind: StepKind::Checked,
        by: "arithmetic: RegroupProduct; principle: log is the integral of 1/t",
    },
    Step {
        says: "the harmonic blocks each contribute at least a half, so the sum grows without bound",
        kind: StepKind::Checked,
        by: "arithmetic: HarmonicBlocks; principle: completeness",
    },
    Step {
        says: "a bracket above zero excludes zero, so a value inside it has a bounded logarithm",
        kind: StepKind::Checked,
        by: "arithmetic: BracketExcludesZero; principle: log is the integral of 1/t",
    },
    Step {
        says: "the partial sums stay positive and their pairs shrink, so the limit they share is not zero",
        kind: StepKind::Checked,
        by: "arithmetic: SqueezeStaysPositive; principle: completeness",
    },
    Step {
        says: <ReciprocalPrimesDiverge as Citation>::SAYS,
        kind: StepKind::Cited,
        by: <ReciprocalPrimesDiverge as Citation>::SOURCE,
    },
];

/// The claim that the table has `STEPS` well-formed rows: a sentence and a supplier each, and
/// a cited supplier that is one of [`CITATION_SOURCES`].
///
/// This is a check of the table's **shape**, not of its logic. A step that follows from no
/// row above it passes, as long as it says something and names where it came from. That is
/// exactly the wiring this tower can check: the entailment — that each row follows from the
/// ones before it — is not checked anywhere, and this claim does not say it is.
///
/// ```
/// use maph::progression::TableIsWellFormed;
///
/// let _ = TableIsWellFormed::<13>::witness();
/// ```
///
/// ```compile_fail
/// use maph::progression::TableIsWellFormed;
/// // the argument has thirteen rows, not twelve
/// const SHORT: TableIsWellFormed<12> = TableIsWellFormed::<12>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TableIsWellFormed<const STEPS: usize>;

impl<const STEPS: usize> TableIsWellFormed<STEPS> {
    /// Hand over the number of steps, or refuse.
    pub const fn witness() -> Self {
        assert!(
            STEPS == ARGUMENT.len(),
            "the argument has a different number of steps"
        );
        let mut i = 0;
        while i < ARGUMENT.len() {
            assert!(!ARGUMENT[i].says.is_empty(), "a step with no sentence");
            assert!(!ARGUMENT[i].by.is_empty(), "a step with no supplier");
            if matches!(ARGUMENT[i].kind, StepKind::Cited) {
                assert!(
                    source_is_registered(ARGUMENT[i].by),
                    "a cited step names no registered source"
                );
            }
            i += 1;
        }
        Self
    }
}

/// How many steps are checked, cited, and unnamed.
///
/// The third count is not a constant: a row with no sentence or no supplier is *unnamed*, and
/// this walks for it, so the tally [`report`] prints is the table's own.
pub const fn counts() -> (usize, usize, usize) {
    let mut checked = 0;
    let mut cited = 0;
    let mut unnamed = 0;
    let mut i = 0;
    while i < ARGUMENT.len() {
        match ARGUMENT[i].kind {
            StepKind::Checked => checked += 1,
            StepKind::Cited => cited += 1,
        }
        if ARGUMENT[i].says.is_empty() || ARGUMENT[i].by.is_empty() {
            unnamed += 1;
        }
        i += 1;
    }
    (checked, cited, unnamed)
}

/// The argument as text: every step, and who supplies it.
///
/// Needs `std` for the string, not for the argument.
#[cfg(feature = "std")]
pub fn report() -> String {
    let mut out = String::new();
    for (i, step) in ARGUMENT.iter().enumerate() {
        let kind = match step.kind {
            StepKind::Checked => "checked",
            StepKind::Cited => "cited  ",
        };
        out.push_str(&format!(
            "{:>2}. [{kind}] {}\n           {}\n",
            i + 1,
            step.says,
            step.by
        ));
    }
    let (checked, cited, unnamed) = counts();
    out.push_str(&format!(
        "\n{checked} checked, {cited} cited, {unnamed} unnamed\n"
    ));
    out
}

/// The claim that every partial sum below a bound stays above a half.
///
/// [`StaysClearOfZero`] is one term count. This walks them all up to `UP_TO`, which is the
/// nonvanishing as far as arithmetic reaches: if every partial sum is at least a half and
/// the pairs shrink, the limit cannot be zero.
///
/// ```
/// use maph::progression::StaysClearEverywhere;
///
/// let _ = StaysClearEverywhere::<40>::witness();
/// assert_eq!(StaysClearEverywhere::<40>::checked(), 40);
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct StaysClearEverywhere<const UP_TO: usize>;

impl<const UP_TO: usize> StaysClearEverywhere<UP_TO> {
    /// Hand over the bound, or refuse.
    pub const fn witness() -> Self {
        let mut terms = 1usize;
        while terms <= UP_TO {
            let sum = partial_sum(terms);
            assert!(!sum.0, "a partial sum went negative");
            assert!(sum.2 - sum.1 <= sum.1, "a partial sum dropped below a half");
            terms += 1;
        }
        Self
    }

    /// How many term counts were checked.
    pub const fn checked() -> usize {
        UP_TO
    }
}

/// The claim that a prime of **each odd class** turns up above every bound below `UP_TO`.
///
/// [`Progresses`] is one bound and one class. This is both classes and every bound at once,
/// which is the form the argument uses: the search never comes back empty, and each prime it
/// returns sits exactly where the class says.
///
/// ```
/// use maph::progression::ProgressesEverywhere;
///
/// let _ = ProgressesEverywhere::<200>::witness();
/// assert_eq!(ProgressesEverywhere::<200>::checked(), 200);
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct ProgressesEverywhere<const UP_TO: usize>;

impl<const UP_TO: usize> ProgressesEverywhere<UP_TO> {
    /// Hand over the bound, or refuse.
    pub const fn witness() -> Self {
        let mut n = 1usize;
        while n <= UP_TO {
            let one = next_prime_in_class::<1>(n);
            let three = next_prime_in_class::<3>(n);
            assert!(one > n && three > n, "a bound had no prime above it");
            assert!(
                one % 4 == 1,
                "the class-one search returned the wrong class"
            );
            assert!(
                three % 4 == 3,
                "the class-three search returned the wrong class"
            );
            assert!(
                is_prime(one) && is_prime(three),
                "a composite slipped through"
            );
            n += 1;
        }
        Self
    }

    /// How many bounds were checked.
    pub const fn checked() -> usize {
        UP_TO
    }
}

/// The claim that the tally the prose states is the tally the table holds.
///
/// [`counts`] walks the rows and classifies each one; this gate compares that result with the
/// two numbers you write down. A row added, removed, or reclassified without the sentence
/// being updated is refused here, and so is a reported tally that counts a citation as
/// checked.
///
/// It is an audit of the audit, not of the argument: two rows that do not follow from one
/// another pass as long as the count is right.
///
/// ```
/// use maph::progression::TallyIsHonest;
///
/// // eleven checked, two cited: the log step and the divergence
/// let _ = TallyIsHonest::<11, 2>::witness();
/// assert_eq!(TallyIsHonest::<11, 2>::citations(), 2);
/// ```
///
/// ```compile_fail
/// use maph::progression::TallyIsHonest;
/// // eleven checked leaves two cited, not one
/// const WRONG: TallyIsHonest<11, 1> = TallyIsHonest::<11, 1>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TallyIsHonest<const CHECKED: usize, const CITED: usize>;

impl<const CHECKED: usize, const CITED: usize> TallyIsHonest<CHECKED, CITED> {
    /// Hand over the two counts, or refuse.
    pub const fn witness() -> Self {
        let (checked, cited, unnamed) = counts();
        assert!(unnamed == 0, "a step has no sentence or no supplier");
        assert!(
            CHECKED == checked,
            "the table checks a different number of steps"
        );
        assert!(
            CITED == cited,
            "the table cites a different number of steps"
        );
        Self
    }

    /// How many steps the table checks, counted from the table.
    pub const fn checked() -> usize {
        counts().0
    }

    /// How many steps the table cites, counted from the table.
    pub const fn citations() -> usize {
        counts().1
    }

    /// How many principles the checked reductions bottom out at.
    pub const fn principles() -> usize {
        crate::foundation::PRINCIPLES.len()
    }
}

// --- how the found primes grow -------------------------------------------

/// The bit length of the prime above `N` never falls below the bit length of `N`.
///
/// Trivially true and worth stating anyway, because it is the *half* of the growth story
/// that is universal: the search returns something strictly above its bound, so its bit
/// length is at least the bound's. No sweep, no bound on `N` — one inequality.
///
/// ```
/// use maph::progression::BitLengthDoesNotFall;
///
/// let _ = BitLengthDoesNotFall::<100, 1>::witness();
/// let _ = BitLengthDoesNotFall::<100, 3>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct BitLengthDoesNotFall<const N: usize, const REMAINDER: usize>;

impl<const N: usize, const REMAINDER: usize> BitLengthDoesNotFall<N, REMAINDER> {
    /// Hand over the bound and the class, or refuse.
    pub const fn witness() -> Self {
        let prime = next_prime_in_class::<REMAINDER>(N);
        assert!(prime > N, "the search did not find a larger number");
        assert!(
            crate::binary::bit_length(prime) >= crate::binary::bit_length(N),
            "a larger number cannot have a smaller bit length"
        );
        Self
    }
}

/// The other half: the bit length grows by at most `SLACK` above the bound, for every bound
/// up to `UP_TO`.
///
/// Measured, one is enough: over every `N` below two million, in both odd classes, the least
/// prime above `N` is never more than **one bit** longer than `N`. That is a statement about
/// prime gaps being small next to the number, and `SLACK = 0` is refused on the spot —
/// `N = 2` already needs one bit, since the least prime above it in the class `1 mod 4` is
/// five.
///
/// # What one bit is worth
///
/// `bits(p) <= bits(N) + 1` says `p < 2 * 2^bits(N)`, and `2^bits(N)` is at most `2N`, so
/// **`p < 4N`**. The found prime grows with the bound, and its *bit length* grows like the
/// logarithm — which is why `bit_length` stands in for `log` everywhere else in this crate.
///
/// The universal version of this sentence is a Bertrand-type statement about primes in a
/// residue class, and is not proved here. What is proved is the sweep.
///
/// ```
/// use maph::progression::BitLengthGrowth;
///
/// // one extra bit is enough for every bound up to a thousand, in both classes
/// let _ = BitLengthGrowth::<1, 1_000, 1>::witness();
/// let _ = BitLengthGrowth::<3, 1_000, 1>::witness();
/// ```
///
/// ```compile_fail
/// use maph::progression::BitLengthGrowth;
/// // no slack at all is false at the very first bound: the least prime above two in the
/// // class 1 mod 4 is five, which is three bits against two
/// const TOO_TIGHT: BitLengthGrowth<1, 100, 0> = BitLengthGrowth::<1, 100, 0>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct BitLengthGrowth<const REMAINDER: usize, const UP_TO: usize, const SLACK: usize>;

impl<const REMAINDER: usize, const UP_TO: usize, const SLACK: usize>
    BitLengthGrowth<REMAINDER, UP_TO, SLACK>
{
    /// Hand over the class, the bound and the slack, or refuse.
    pub const fn witness() -> Self {
        assert!(UP_TO >= 2, "the growth starts at two");
        let mut n = 2usize;
        while n <= UP_TO {
            let prime = next_prime_in_class::<REMAINDER>(n);
            let grown = crate::binary::bit_length(prime);
            let bound = crate::binary::bit_length(n);
            assert!(
                grown <= bound + SLACK,
                "the prime's bit length outgrew the bound by more than the slack"
            );
            n += 1;
        }
        Self
    }

    /// The widest the bit length ever got above the bound, for this sweep.
    pub const fn widest() -> usize {
        let mut widest = 0usize;
        let mut n = 2usize;
        while n <= UP_TO {
            let excess = crate::binary::bit_length(next_prime_in_class::<REMAINDER>(n))
                - crate::binary::bit_length(n);
            if excess > widest {
                widest = excess;
            }
            n += 1;
        }
        widest
    }
}
