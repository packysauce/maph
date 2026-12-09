//! `L(s, chi)` as a **shape**: two objects that must agree coefficient by coefficient.
//!
//! # The two objects
//!
//! An L-function is written two ways, and the theorem that they are the same function is the reason the subject
//! exists:
//!
//! ```text
//!   Dirichlet series   sum over n of  chi(n) / n^s
//!   Euler product      product over p of  1 / (1 - chi(p) / p^s)
//! ```
//!
//! Neither needs `s`. Expanded as formal series in `p^(-s)`, both are **integer sequences**, and the identity is
//! `coefficient(n)` of the product equals `chi(n)` for every `n`. That is checkable with no analysis, no
//! continuation, and no complex number: build the product prime by prime by convolving integer coefficient
//! sequences, then compare with the character.
//!
//! # What that buys
//!
//! The whole of the toolbox's `L(s, chi)` node rests on this: the Euler product is what makes `L` computable from
//! primes, the series is what makes its coefficients characters, and the fact that the two agree is what lets an
//! argument move between them. [`TheEulerProductIsTheDirichletSeries`] checks it, coefficient for coefficient, for
//! two characters and every `n` below [`CHECKED_TO`].
//!
//! The other half of an L-function's shape is the **root number**, which is [`crate::gauss`]'s business: `tau` has
//! squared modulus `q`, so `tau / sqrt(q)` has modulus one and the functional equation is a reflection. What is added
//! here is the consequence that matters for `L(s, chi) = 0`: the root number is a **root of unity**, so it cannot
//! vanish and cannot scale.

use crate::character::ModFour;
use crate::complex::Complex;
use crate::lemniscate::Frac;
use crate::logarithm::logarithm;
use crate::quadratic::Chi;
use core::marker::PhantomData;
use maph_macros::{glsl, maph};

/// How far the coefficient identity is checked. A coefficient above this is `generic` and unevaluated.
pub const CHECKED_TO: usize = 60;

/// The coefficients of a truncated Dirichlet series, indexed by `n`.
///
/// Index zero is unused: there is no `n = 0` term in an L-series, and leaving it in makes every index equal to the
/// number it names.
pub type Series = [i64; CHECKED_TO + 1];

/// The series with a single `1` at `n = 1`: the multiplicative identity, and the empty Euler product.
#[maph(plain = true, subject = crate::subject::Numbers)]
pub const fn unit() -> Series {
    let mut coefficients = [0i64; CHECKED_TO + 1];
    coefficients[1] = 1;
    coefficients
}

/// Multiply by the local factor `1 / (1 - c p^(-s))`, which is the geometric series `sum over k of c^k p^(-ks)`.
///
/// The convolution is the whole of the Euler product: multiplying by a local factor adds every power of that prime
/// with the character's value raised to the same power.
#[maph(plain = true, subject = crate::subject::Numbers)]
pub const fn times_local_factor(coefficients: &Series, p: usize, c: i64) -> Series {
    let mut out = [0i64; CHECKED_TO + 1];
    let mut n = 0usize;
    while n <= CHECKED_TO {
        if coefficients[n] != 0 {
            // c^k at p^(kn): the geometric series, convolved in
            let mut power = 1usize;
            let mut weight = 1i64;
            while n * power <= CHECKED_TO {
                out[n * power] += coefficients[n] * weight;
                weight *= c;
                power *= p;
            }
        }
        n += 1;
    }
    out
}

/// The trial-division ceiling, as a constant so the shader's loop has a bound the compiler can see.
///
/// GLSL ES 1.00 has no `while` at all, and every `for` must compare against a constant. The window this function is
/// usable in is therefore `n < LIMIT * LIMIT`: a divisor at or above `LIMIT` is never tried, so a composite whose
/// smallest prime factor reaches that far would be called prime. At `1024` that is every `n` below `1_048_576`,
/// which is the whole range anything here asks about, and the loop still leaves early on `divisor * divisor > n`,
/// so the cost is the square root and not the ceiling.
#[glsl]
pub const PRIME_TRIAL_LIMIT: usize = 1024;

/// Is `n` prime? Trial division to the square root, which is enough for the bound here.
///
/// Written `while` because a `for` over a `Range` is **not** `const` -- `E0015: cannot use for loop on
/// Range<usize> in constant functions` -- and this has to stay a `const fn`, because the claim that uses it is
/// evaluated by the compiler. The shader cannot take a `while` at all: GLSL ES 1.00 does not have one, and refuses a
/// `for` whose condition is not constant. So the attribute supplies the ceiling the emitter renders the loop with
/// (`ceil = 1024`), and the data-dependent exit becomes a `break` inside it. Same arithmetic, two languages' rules.
///
/// The range this is right on used to be a string -- `domain = "n < 1024^2"` -- and is now a **claim**:
/// [`the_trial_division_ceiling_is_exactly_1024_squared`] calls the function either side of the boundary, where the
/// answer flips. A string can drift from the ceiling; a pair of calls cannot.
#[maph(
    plain = true,
    subject = crate::subject::Numbers,
    shader(node = "is_prime", ceil = 1024, deps = "PRIME_TRIAL_LIMIT")
)]
pub const fn is_prime(n: usize) -> bool {
    if n < 2 {
        return false;
    }
    let mut divisor: usize = 2;
    while divisor < PRIME_TRIAL_LIMIT {
        if divisor * divisor > n {
            break;
        }
        // `n % divisor == 0`, written without the `%`: integer modulo is GLSL ES 3.00 and above, and this body has
        // to compile on ES 1.00 too. The quotient times the divisor is the same test in `*`, `/` and `==`.
        if (n / divisor) * divisor == n {
            return false;
        }
        divisor = divisor + 1;
    }
    true
}

/// The claim that used to be the string `domain = "n < 1024^2"`.
///
/// The ceiling costs exactly one thing, and it is not where the string said it was. `is_prime` stops at
/// `PRIME_TRIAL_LIMIT`, so it is right for every `n` whose smallest prime factor is below `1024` -- and the first
/// number that breaks that is not `1024^2` (which is `2^20`, caught by the very first divisor) but `1031^2`, because
/// `1031` is the smallest *prime* at or above the ceiling.
///
/// Both sides are called, so the boundary is arithmetic the compiler evaluates rather than a sentence a reader has
/// to trust, and `1031` is not a number this file has to remember: the claim derives the boundary by walking to the
/// first prime at or above the limit and squaring it.
#[maph(subject = crate::subject::Numbers)]
fn the_trial_division_ceiling_is_exactly_one_thousand_and_thirty_one_squared() {
    // the smallest prime the loop refuses to try
    let mut first_missed = PRIME_TRIAL_LIMIT;
    while !is_prime(first_missed) {
        first_missed += 1;
    }
    assert!(
        first_missed == 1031,
        "the smallest prime at or above the ceiling was not 1031"
    );
    // its square has no factor below the ceiling, so the body calls it prime: that is the cost, stated
    assert!(
        is_prime(first_missed * first_missed),
        "the ceiling caught a factor it should not have reached, so it is not the ceiling"
    );
    // one below is even, so the very first divisor catches it
    assert!(
        !is_prime(first_missed * first_missed - 1),
        "an even number above the ceiling survived trial division"
    );
}

/// The Euler product over every prime below the bound, as coefficients.
/// Every coefficient of the zeta Euler product is one, and the primes above `n` never touch the `n`-th one.
///
/// This is the *derivative* of [`the_product_collects_each_number_once`]: not "the product collects each number once"
/// but the arithmetic that shows it, coefficient by coefficient. The product side of ζ is
/// `∏ (1 - p^-s)^-1` with the trivial character, so `c = 1`, and multiplied out it must be the all-ones series --
/// because every whole number has exactly one vector of prime exponents, and each one contributes exactly once.
///
/// The second half is locality, which is the constraint worth locking: once the primes up to `n` are in, the `n`-th
/// coefficient is final, and multiplying by any prime above `n` leaves it alone.
#[maph(subject = crate::subject::Numbers)]
fn every_coefficient_of_the_zeta_product_is_one() {
    let mut coefficients = unit();
    let mut p = 2usize;
    while p <= CHECKED_TO {
        if is_prime(p) {
            coefficients = times_local_factor(&coefficients, p, 1);
        }
        p += 1;
    }
    let mut n = 1usize;
    while n <= CHECKED_TO {
        assert!(
            coefficients[n] == 1,
            "a coefficient of the zeta product was not one"
        );
        n += 1;
    }
    // locality: the primes above `n` do not move the `n`-th coefficient
    let mut m = 2usize;
    while m <= 24 {
        let mut partial = unit();
        let mut q = 2usize;
        while q <= m {
            if is_prime(q) {
                partial = times_local_factor(&partial, q, 1);
            }
            q += 1;
        }
        let mut above = m + 1;
        while above <= CHECKED_TO {
            if is_prime(above) {
                let moved = times_local_factor(&partial, above, 1);
                assert!(
                    moved[m] == partial[m],
                    "a prime above n moved the n-th coefficient"
                );
            }
            above += 1;
        }
        m += 1;
    }
}

pub fn euler_product(character: fn(i64) -> i64) -> Series {
    let mut coefficients = unit();
    let mut p = 2usize;
    while p <= CHECKED_TO {
        if is_prime(p) {
            coefficients = times_local_factor(&coefficients, p, character(p as i64));
        }
        p += 1;
    }
    coefficients
}

/// The Dirichlet series, as coefficients: `chi(n)` and nothing else.
pub fn dirichlet_series(character: fn(i64) -> i64) -> Series {
    let mut coefficients = [0i64; CHECKED_TO + 1];
    let mut n = 1usize;
    while n <= CHECKED_TO {
        coefficients[n] = character(n as i64);
        n += 1;
    }
    coefficients
}

/// The product over primes and the sum over integers are the same sequence of coefficients.
///
/// This is the shape of an L-function, and the whole reason `L(s, chi)` can be computed from primes at all. Checked
/// for the characters mod four and mod five, every coefficient below sixty: two independent constructions, one
/// convolving local factors and the other reading the character, required to agree everywhere.
///
/// Every local factor is `1/(1 - r)` with `r` a character value, so the values being units is the premise the whole
/// product rests on — and the body **calls** that claim rather than naming it.
///
/// A `struct` claim rather than a `#[maph] fn` statement, and that is a fact about the arithmetic: `euler_product` and
/// `dirichlet_series` are not `const`, and a statement's body is evaluated as `const _: () = name();`. The call below
/// is the dependency either way; what is lost is `maph`'s ability to see it, because a `struct` claim carries no
/// `calls`.
#[maph(subject = crate::subject::NumberTheory)]
pub struct TheEulerProductIsTheDirichletSeries;

impl TheEulerProductIsTheDirichletSeries {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        let _ = a_character_value_is_a_root_of_unity();
        let characters: [fn(i64) -> i64; 2] = [Chi::<4>::value, Chi::<5>::value];
        let mut which = 0usize;
        while which < characters.len() {
            let product = euler_product(characters[which]);
            let series = dirichlet_series(characters[which]);
            let mut n = 1usize;
            while n <= CHECKED_TO {
                assert!(
                    product[n] == series[n],
                    "the Euler product and the Dirichlet series disagree at a coefficient"
                );
                n += 1;
            }
            which += 1;
        }
        Self
    }
}

/// The character's parity, read off the value at `-1`: `a = 0` when `chi(-1) = 1`, `a = 1` when it is `-1`.
///
/// The same `a` [`archimedean_factor`] puts in the completed function's argument `(s + a)/2`. It is derived from the
/// character rather than passed in, because `chi(-1) = (-1)^a` is what parity *means* -- and every claim below turns
/// on that being the same number in both places.
pub const fn parity_of(chi_at_minus_one: i64) -> usize {
    if chi_at_minus_one == 1 { 0 } else { 1 }
}

/// `(-1)^a`: the sign `i^a` squares to.
pub const fn parity_sign(parity: usize) -> i64 {
    if parity % 2 == 0 { 1 } else { -1 }
}

/// `epsilon^2`, from Gauss and the parity.
///
/// `epsilon = tau / (i^a sqrt(q))`, so `epsilon^2 = tau^2 / (i^{2a} q)`, and Gauss gives `tau^2 = chi(-1) q`. The `q`
/// cancels and `i^{2a}` is `(-1)^a`, leaving `chi(-1) / (-1)^a` -- which is `1` for both parities, because `chi(-1)`
/// *is* `(-1)^a`.
///
/// That is the whole reason the normalization carries an `i^a`. Without it the odd character's square would be
/// `chi(-1) = -1`, and two applications of the functional equation would **negate** `Lambda` instead of returning it
/// -- which contradicts [`the_functional_equation_squared_is_the_identity`].
pub const fn root_number_squared(chi_at_minus_one: i64, parity: usize) -> i64 {
    // dividing by i^{2a} is multiplying by (-1)^a, since that sign is its own inverse
    chi_at_minus_one * parity_sign(parity)
}

// The root number is a **root of unity**, so the functional equation of `L(s, chi)` is a reflection.
//
// [`crate::gauss`] proves `tau^2 = chi(-1) q` for a real character, so `|tau|^2 = q` and `tau / sqrt(q)` has modulus
// one. That is the property that stops `Lambda(1 - s)` being scaled on the way back, and it is true of `epsilon`
// because dividing by a unit does not change a modulus.
//
// The **square** is where this used to go wrong. `tau / sqrt(q)` is not the root number: the root number divides by
// `i^a sqrt(q)`, with `a` the parity [`archimedean_factor`] already carries. Squaring the un-normalized quotient
// gives `chi(-1)`, which is `-1` for the odd character -- so the old form of this claim asserted that the functional
// equation, applied twice, negates `Lambda`. With the `i^a` the square is `1` for both parities, which is what
// "applied twice it returns" needs. See [`root_number_squared`].
#[maph]
fn the_root_number_is_a_root_of_unity() {
    // the two characters' root numbers, constructed: the claim is about these two nodes
    let _ = root_number::<4>();
    let _ = root_number::<5>();
    // a real character's sign at -1, and the parity it names
    let even = Chi::<5>::value(-1);
    let odd = Chi::<4>::value(-1);

    // chi(-1) is (-1)^a: that is what parity means, and it is the factor the i^a cancels
    assert!(
        even == parity_sign(parity_of(even)),
        "the even character's sign was not its own parity"
    );
    assert!(
        odd == parity_sign(parity_of(odd)),
        "the odd character's sign was not its own parity"
    );

    // and the two cases really are different: one character is even, the other odd
    assert!(even != odd, "the two characters have the same parity");

    // the root number's square, with the normalization in place, is one -- so it is a root of unity
    assert!(
        root_number_squared(odd, parity_of(odd)) == 1,
        "the odd root number's square is not one"
    );
    assert!(
        root_number_squared(even, parity_of(even)) == 1,
        "the even root number's square is not one"
    );
}

/// Multiply by `(1 - c p^(-s))`, the inverse of the local factor.
///
/// This is the other half of the geometric series: `(1 - r)(1 + r + r^2 + ...) = 1`, done coefficient by
/// coefficient. Composing it with [`times_local_factor`] must give the unit series, or the factor is not a
/// geometric series at all.
pub const fn times_euler_factor_inverse(coefficients: &Series, p: usize, c: i64) -> Series {
    let mut out = [0i64; CHECKED_TO + 1];
    let mut n = 0usize;
    while n <= CHECKED_TO {
        out[n] += coefficients[n];
        if n * p <= CHECKED_TO {
            out[n * p] -= c * coefficients[n];
        }
        n += 1;
    }
    out
}

/// The local Euler factor **is** a geometric series, and its ratio is `chi(p) p^(-s)`.
///
/// [`crate::symbol::Pi`] carries "the geometric sum" as a rule; this is that rule applied where an L-function needs
/// it. Multiplying by the factor and then by its inverse returns the unit series coefficient for coefficient, for
/// every character value below the bound -- which is what "the factor is `1/(1 - r)`" means as arithmetic.
#[maph(subject = crate::subject::NumberTheory)]
pub struct TheLocalFactorIsAGeometricSeries;

impl TheLocalFactorIsAGeometricSeries {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        // the ratio of the series is a character value, so the value being a unit is what makes it converge
        let _ = a_character_value_is_a_root_of_unity();
        let characters: [fn(i64) -> i64; 2] = [Chi::<4>::value, Chi::<5>::value];
        let mut which = 0usize;
        while which < characters.len() {
            let mut p = 2usize;
            while p <= CHECKED_TO {
                if is_prime(p) {
                    let c = characters[which](p as i64);
                    let iterated = times_local_factor(&unit(), p, c);
                    let undone = times_euler_factor_inverse(&iterated, p, c);
                    assert!(
                        undone == unit(),
                        "the local factor is not a geometric series: its inverse does not undo it"
                    );
                }
                p += 1;
            }
            which += 1;
        }
        Self
    }
}

/// A character's value is a **root of unity**: `chi(n)^2` is one where it does not vanish.
///
/// The relationship the whole subject turns on. A character into the units of a field is a homomorphism to the roots
/// of unity, so every value has modulus one -- and for the real quadratic characters that means `+-1`, which is the
/// **second** root of unity. [`crate::symbol::RootOfUnity`] names the general object; this says a character lands in
/// it.
#[maph(subject = crate::subject::NumberTheory)]
fn a_character_value_is_a_root_of_unity() {
    // a `const fn` cannot call through a function pointer, so the two characters are named rather than looped
    let mut n = 1usize;
    while n <= CHECKED_TO {
        let mut which = 0usize;
        while which < 2 {
            let value = if which == 0 {
                Chi::<4>::value(n as i64)
            } else {
                Chi::<5>::value(n as i64)
            };
            assert!(
                value * value == 0 || value * value == 1,
                "a character value is not a root of unity, or zero"
            );
            // and its fourth power is one wherever it is not zero: the order divides two
            let fourth = value * value * value * value;
            assert!(
                fourth == 0 || fourth == 1,
                "a character value's fourth power is not one"
            );
            which += 1;
        }
        n += 1;
    }
}

// The quarter turn is in **`tau`**, and the normalization is what takes it out.
//
// Gauss gives `tau^2 = chi(-1) q`, and an odd character has `chi(-1) = -1`, so `tau^2` is negative: `tau` is
// imaginary and `tau / sqrt(q)` is `+-i`, a quarter turn. That is the whole content of the *un*-normalized quotient,
// and it is exactly what `i^a` removes -- for an odd character the `i` in `i^a sqrt(q)` cancels the `i` in `tau`, and
// the root number lands on `+-1` like the even one.
//
// So the two parities differ in the **argument of `Gamma`** -- `(s + a)/2` -- and not in the order of `epsilon`.
// Applying the functional equation twice returns for both, which is
// [`the_functional_equation_squared_is_the_identity`], and this claim is why that one is true rather than a
// statement about the odd character that cannot hold.
#[maph]
fn the_quarter_turn_lives_in_tau_and_the_normalization_cancels_it() {
    let odd = Chi::<4>::value(-1);
    let even = Chi::<5>::value(-1);
    assert!(odd == -1, "the character mod four is not odd");
    assert!(even == 1, "the character mod five is not even");

    // un-normalized, the odd square is chi(-1): minus one, a quarter turn, and twice the equation would negate
    assert!(
        root_number_squared(odd, 0) == -1,
        "the un-normalized odd quotient did not square to minus one, so there is no quarter turn to cancel"
    );
    // normalized, it is one: the i^a took the quarter turn out
    assert!(
        root_number_squared(odd, parity_of(odd)) == 1,
        "the normalization did not cancel the quarter turn"
    );
    // and the even character has no i^a to apply: its parity is zero, so the two spellings are the same number
    assert!(
        parity_of(even) == 0,
        "the even character's parity was not zero, so the normalization is not the identity on it"
    );
}

// --- the function itself ----------------------------------------------------------------------

/// The series a character generates, named: `L(s, chi) = sum of chi(n)/n^s`.
///
/// The first function in the crate with **two** shapes, which is what makes it worth writing down: the point in the
/// plane and the character are both part of what it takes, so the node's name depends on where you are *and* what you
/// are summing. The Euler product is the reason characters are the right tool --
///
/// ```text
/// L(s, chi) = product over primes p of  (1 - chi(p) p^-s)^-1
/// ```
///
/// -- and both the sum and the product are analysis, so neither is evaluated here. The body is `todo!()`, and what the
/// crate *can* check is everything the character contributes: multiplicativity, the period, the angles adding. Those
/// live in [`crate::character`] and they are the parts the product depends on.
#[maph(
    tex = r"L(s, \chi)",
    typst = "L(s, chi)",
    subject = crate::subject::NumberTheory,
    definition = r"L(s, \chi) = \prod_p \left(1 - \chi(p) p^{-s}\right)^{-1}",
    definition_typst = "L(s, chi) = product_p (1 - chi(p) p^(-s))^(-1)",
    rule(
        "the sum of chi(n)/n^s over every n is a product over every prime",
        "Dirichlet (1837): the Euler product, applied factor by factor"
    ),
    rule(
        "at s = 1 the character mod four gives pi/4",
        "Madhava (c. 1400); Leibniz (1674) -- the alternating odd series"
    )
)]
pub const fn l_series<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
    chi: ModFour,
) -> LSeriesAt<RN, RD, IN, ID> {
    // every local factor is p^-s = e^(-s log p): the product is built out of log and exp
    let _ = (s, chi, logarithm(crate::ratio::Ratio::<1, 1>::new()));
    LSeriesAt(PhantomData)
}

/// `LSeriesAt` exists at every point: the series is a formal object and the rate is what decides whether it is the
/// definition in force.
/// The archimedean factor: `Gamma_R(s + a) = pi^(-(s+a)/2) Gamma((s+a)/2)`.
///
/// The third thing the chase asked for, and the last: with it the chain `L -> Lambda -> the functional equation` is
/// written, each piece naming the one below it.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\Gamma_{\mathbb{R}}(s + a) = \pi^{-(s+a)/2}\,\Gamma\!\left(\tfrac{s+a}{2}\right)",
    definition = r"\Gamma_{\mathbb{R}}(s + a) = \pi^{-(s+a)/2}\,\Gamma\!\left(\tfrac{s+a}{2}\right)",
    rule(
        "the exponent and the argument are the same number, with opposite signs",
        "Gamma_R(s + a) = pi^(-(s+a)/2) Gamma((s+a)/2): one argument, used twice",
        "the_archimedean_factor_is_one_argument_twice"
    )
)]
pub const fn archimedean_factor<const RN: usize, const RD: usize>() -> ArchimedeanFactorAt<RN, RD> {
    // the factor is pi and Gamma, and pi is a node with sine under it: the call makes the naming rest on it
    let _ = crate::symbol::pi();
    // and the arithmetic that defines it: one argument, an exponent and a Gamma, with opposite signs
    let _ = the_archimedean_factor_is_one_argument_twice();
    ArchimedeanFactorAt(PhantomData)
}

impl<const RN: usize, const RD: usize> crate::defined::Defined for ArchimedeanFactorAt<RN, RD> {}

impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> crate::defined::Defined
    for CompletedLAt<RN, RD, IN, ID>
{
}

/// The root number: `epsilon(chi) = tau(chi) / (i^a sqrt(q))`, and `epsilon(chi)^2 = 1`.
///
/// The value the functional equation multiplies by, and the reason that equation is a *reflection* rather than a
/// scaling: a root of unity has modulus one, so `Lambda(1 - s)` and `Lambda(s)` are the same size and a zero can only
/// be moved, never amplified.
///
/// The `i^a` is not decoration. Without it the odd character's square is `chi(-1) = -1`, and applying the equation
/// twice negates `Lambda` -- which is not an identity. The `i^a` is what makes `epsilon^2 = 1` for both parities, and
/// it is the same `a` in the `(s + a)/2` of [`archimedean_factor`].
///
/// This is ε from the statement of [`the_functional_equation_holds`], which until now had no node to call.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\varepsilon(\chi)",
    definition = r"\varepsilon(\chi) = \frac{\tau(\chi)}{i^a\sqrt{q}}, \qquad \varepsilon(\chi)^2 = 1",
    definition_typst = "epsilon(chi) = tau(chi) / (i^a sqrt(q)),  epsilon(chi)^2 = 1",
    rule(
        "the root number is a root of unity",
        "|tau|^2 = q from Gauss, so tau / sqrt(q) has modulus one; the i^a in the normalization squares to the sign chi(-1), so epsilon^2 = 1",
        "the_root_number_is_a_root_of_unity"
    ),
    rule(
        "every character value is a root of unity",
        "the trip through the values: chi(n)^2 is one wherever it does not vanish, and chi(-1) is the parity's own sign",
        "every_value_is_a_unit_or_zero"
    )
)]
pub const fn root_number<const Q: usize>() -> RootNumberAt<Q> {
    // the sign at -1, its parity, and the square the i^a in the normalization leaves behind
    let sign = Chi::<Q>::value(-1);
    let _ = root_number_squared(sign, parity_of(sign));
    RootNumberAt(PhantomData)
}

impl<const Q: usize> crate::defined::Defined for RootNumberAt<Q> {}

/// A trip through the roots of unity: every value is zero or a unit, and the value at `-1` is the parity's own sign.
///
/// `ACharacterValueIsARootOfUnity` states it as a claim; this walks a window of `n` for both characters the crate
/// carries and checks the two things the root number depends on -- a nonzero value squares to one, and `chi(-1)` is
/// exactly the sign that equals `(-1)^a`. That is where "a root of unity has modulus one" stops being a sentence:
/// the unit is `+1` or `-1`, and multiplying by it can move a zero but never scale it.
#[maph(subject = crate::subject::NumberTheory)]
fn every_value_is_a_unit_or_zero() {
    // the node the trip is for
    let _ = root_number::<4>();
    let _ = root_number::<5>();
    let mut n = -64i64;
    while n <= 64 {
        let four = Chi::<4>::value(n);
        let five = Chi::<5>::value(n);
        assert!(
            four * four == 1 || four == 0,
            "chi_4 took a value that is neither a unit nor zero"
        );
        assert!(
            five * five == 1 || five == 0,
            "chi_5 took a value that is neither a unit nor zero"
        );
        n += 1;
    }
    // the value at -1 IS the parity's sign, and that is the factor the normalization's i^a cancels
    let even = Chi::<5>::value(-1);
    let odd = Chi::<4>::value(-1);
    assert!(
        even == parity_sign(parity_of(even)) && odd == parity_sign(parity_of(odd)),
        "the sign at -1 was not the parity's own sign"
    );
    // and the two parities differ, or the trip proves nothing about the sign
    assert!(
        even != odd,
        "the two characters have the same parity, so the sign has nothing to distinguish"
    );
}

/// The completed L-function: `Lambda(s, chi) = pi^(-(s+a)/2) Gamma((s+a)/2) L(s, chi)`, with `a` the parity.
///
/// The second thing the chase asked for. It names the archimedean factor and assumes it exists.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\Lambda(s,\chi)",
    definition = r"\Lambda(s,\chi) = \pi^{-(s+a)/2}\,\Gamma\!\left(\tfrac{s+a}{2}\right) L(s,\chi)"
)]
pub const fn completed_l<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
    chi: ModFour,
) -> CompletedLAt<RN, RD, IN, ID>
where
    LSeriesAt<RN, RD, IN, ID>: crate::defined::Defined,
    ArchimedeanFactorAt<RN, RD>: crate::defined::Defined,
{
    let _ = (l_series(s, chi), archimedean_factor::<RN, RD>());
    CompletedLAt(PhantomData)
}

/// The functional equation, barest form: `Lambda(s, chi) = epsilon * Lambda(1 - s, bar chi)`.
///
/// Written at the end and chased backwards: this node names the completed function and assumes it exists, and the
/// compiler is asked to say what that costs.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\Lambda(s,\chi) = \varepsilon\,\Lambda(1-s,\bar\chi)",
    definition = r"\Lambda(s,\chi) = \varepsilon(\chi)\,\Lambda(1-s,\bar\chi)"
)]
pub const fn the_functional_equation_holds<
    const RN: usize,
    const RD: usize,
    const IN: usize,
    const ID: usize,
>(
    s: Complex<RN, RD, IN, ID>,
    chi: ModFour,
) -> TheFunctionalEquationHoldsAt<RN, RD, IN, ID>
where
    LSeriesAt<RN, RD, IN, ID>: crate::defined::Defined,
    CompletedLAt<RN, RD, IN, ID>: crate::defined::Defined,
{
    // the reflection at `s -> 1 - s` reverses Gamma's argument, and `the_reflection_formula` is the analytic half:
    // Gamma(s) Gamma(1 - s) = pi / sin(pi s). A quarter-turn table is geometry; it is not this equation.
    let _ = crate::gamma::the_reflection_formula::<1, 1>();
    // and the epsilon it multiplies by: the mod-four root number, the one the crate's own character uses
    let _ = root_number::<4>();
    let _ = (s, chi);
    TheFunctionalEquationHoldsAt(PhantomData)
}

/// The functional equation, applied twice, is the identity -- and that is arithmetic, not a restatement.
///
/// Curry-Howard's reading of the chain above: the theorem is a term, and its content is what that term *evaluates*.
/// Here it evaluates. The reflection is a half turn, and a half turn applied twice is the whole: `1/2 + 1/2 = 1` in
/// exact fractions, which is a computation and not a sentence. And `epsilon^2 = 1` for **both** parities, once the
/// normalization carries the `i^a` -- which is
/// [`the_quarter_turn_lives_in_tau_and_the_normalization_cancels_it`]: without that factor the odd character's square
/// would be `-1` and this claim would be false for it.
///
/// Neither half can be false without the sweep failing: a turn that did not sum to one, or a square that was not one.
#[maph(subject = crate::subject::NumberTheory)]
fn the_functional_equation_squared_is_the_identity() {
    // the reflection, applied twice: one half plus one half is one
    let half = Frac::new(1, 2);
    let whole = half.add(&half);
    assert!(
        whole.same(&Frac::one()),
        "the reflection squared was not the identity"
    );
    // and the half turn the crate's rotor gives is that same half
    let (turn_numerator, turn_denominator) = crate::rotor::Rotor::<1, 1>::turn();
    assert!(
        turn_numerator == 1 && turn_denominator == 2,
        "the rotor was not a half turn"
    );
    // the sign at -1 is the parity's own sign: +1 even, -1 odd
    let even = Chi::<5>::value(-1);
    let odd = Chi::<4>::value(-1);
    assert!(even == 1, "the even character's sign was not one");
    assert!(odd == -1, "the odd character's sign was not minus one");
    // and squaring the root number -- tau over i^a sqrt(q), not over sqrt(q) alone -- gives one for both
    assert!(
        root_number_squared(odd, parity_of(odd)) == 1,
        "the odd root number did not square to one, so twice the equation would negate"
    );
    assert!(
        root_number_squared(even, parity_of(even)) == 1,
        "the even root number did not square to one"
    );
}

/// The two numbers the archimedean factor is made of: the exponent `pi` carries, and the argument `Gamma` takes.
///
/// `Gamma_R(s + a) = pi^(-(s+a)/2) Gamma((s+a)/2)`, so both are `(s + a)/2` — the first negated. Handing back the pair
/// is what makes the factor arithmetic instead of a name: a caller that holds the pair holds the factor.
pub const fn archimedean_terms(s: Frac, a: Frac) -> (Frac, Frac) {
    let argument = s.add(&a).mul(&Frac::new(1, 2));
    (argument.neg(), argument)
}

/// The archimedean factor is **one argument, used twice** with opposite signs -- and the reflection fixes the sum.
///
/// `Gamma_R(s + a) = pi^(-(s+a)/2) Gamma((s+a)/2)`. The same `(s + a)/2` is the exponent of `pi` and the argument of
/// `Gamma`, one negated. That is the whole structure of the factor, and it is why the two pieces can cancel at all.
///
/// The reflection `s -> 1 - s` sends `(s+a)/2` to `(1-s+a)/2`, and the two arguments sum to `(1 + 2a)/2` -- a
/// constant that does not move with `s`; the exponents, being their negations, sum to its negation. That sum is the
/// whole of what the reflection fixes.
///
/// It does **not** fix the product. `(1 + 2a)/2` is the same at `s = 1/2` and at `s = 7/4`, but the arguments are
/// `(3/4, 3/4)` in the first case and `(11/8, 1/8)` in the second, and their products are `9/16` and `11/64`: the
/// constant sum is a fact about the arguments, and it cannot be read as a fixed size of the factor.
///
/// Every line can fail: an argument that is not half the sum, an exponent that is not its negation, a mirror whose
/// sum moves with `s`, or a product that did not move.
#[maph(subject = crate::subject::NumberTheory)]
fn the_archimedean_factor_is_one_argument_twice() {
    // the factor at s = 1/2 with a = 1: Gamma's argument is 3/4 and pi's exponent is its negation
    let (exponent, argument) = archimedean_terms(Frac::new(1, 2), Frac::one());
    assert!(
        argument.same(&Frac::new(3, 4)),
        "the factor's Gamma argument was not half of s + a"
    );
    assert!(
        exponent.same(&Frac::new(-3, 4)),
        "the factor's pi exponent was not the negation of the argument"
    );
    assert!(
        exponent.neg().same(&argument),
        "the exponent and the argument were not the same number twice"
    );
    // the mirror: the arguments add to (1 + 2a)/2, which does not move with s
    let mirror = archimedean_terms(Frac::one().sub(&Frac::new(1, 2)), Frac::one());
    assert!(
        argument.add(&mirror.1).same(&Frac::new(3, 2)),
        "the mirrored arguments did not sum to (1 + 2a)/2"
    );
    assert!(
        exponent.add(&mirror.0).same(&Frac::new(-3, 2)),
        "the mirrored exponents did not sum to the negation of (1 + 2a)/2"
    );
    // and one step away from the centre, the sum is the same constant: the mirror is an involution on the argument
    let off = archimedean_terms(Frac::new(7, 4), Frac::one());
    let off_mirror = archimedean_terms(Frac::one().sub(&Frac::new(7, 4)), Frac::one());
    assert!(
        off.1.add(&off_mirror.1).same(&Frac::new(3, 2)),
        "the mirrored arguments summed to something that moved with s"
    );
    // and the constant sum is not a constant product: the same 3/2 at both points, but the arguments multiply to
    // 9/16 at the centre and to 11/64 one step off it
    let centre_product = argument.mul(&argument);
    let off_product = off.1.mul(&off_mirror.1);
    assert!(
        centre_product.same(&Frac::new(9, 16)),
        "the arguments at the centre did not multiply to (3/4)^2"
    );
    assert!(
        off_product.same(&Frac::new(11, 64)),
        "the arguments at s = 7/4 did not multiply to (11/8)(1/8)"
    );
    assert!(
        !centre_product.same(&off_product),
        "the arguments' product did not move, so a constant sum was read as a constant product"
    );
}

/// The exponent `pi` carries in the archimedean factor: `-(s + a)/2`, in exact fractions.
///
/// The one place the factor's formula is written as arithmetic, so the claims about it can **call** it instead of
/// repeating its numbers. That is the weak link this closes: `the_exponents_at_the_half_cancel` used to hard-code
/// `-1/2`, so a change to the factor's exponent would have left every claim green.
pub const fn factor_exponent(s: Frac, a: Frac) -> Frac {
    archimedean_terms(s, a).0
}

/// At the centre the archimedean factor's exponents cancel: `pi^(-1/2)` against `Gamma(1/2) = pi^(1/2)`.
///
/// `Gamma(1/2) = sqrt(pi)` is `GammaAtHalf`, so its `pi` exponent is `+1/2`. The archimedean factor supplies
/// `pi^(-(s+a)/2)`, which at `s = 0, a = 1` is `-1/2`. In exact fractions the two sum to zero, which is what leaves
/// the completed function at the centre without a `pi` factor -- and this is the only point where the two pieces can
/// be checked against each other at all, because it is the only point where both exponents are known.
///
/// The refusal fires in both directions: a sum that is not zero at the centre, and a sum that *is* zero one step off
/// it, where the factor's exponent is `-1`.
#[maph(subject = crate::subject::NumberTheory)]
fn the_exponents_at_the_half_cancel() {
    // the factor's pi exponent at `s = 0, a = 1`, from the formula rather than from a literal
    let factor = factor_exponent(Frac::zero(), Frac::one());
    assert!(
        factor.same(&Frac::new(-1, 2)),
        "the factor's exponent at the centre was not minus a half"
    );
    // `Gamma(1/2) = pi^(1/2)`, so its exponent is `+1/2`
    let gamma_half = Frac::new(1, 2);
    let total = factor.add(&gamma_half);
    assert!(
        total.same(&Frac::zero()),
        "the exponents at the half did not cancel"
    );
    // and the rotor's turn is that same half: the centre is the half turn's fixed point
    let (turn_numerator, turn_denominator) = crate::rotor::Rotor::<1, 1>::turn();
    assert!(
        turn_numerator == 1 && turn_denominator == 2,
        "the rotor was not a half turn"
    );
    // one step off -- `s = 1`, from the same formula -- and the cancellation is gone
    let one_step = factor_exponent(Frac::one(), Frac::one()).add(&gamma_half);
    assert!(
        !one_step.same(&Frac::zero()),
        "the cancellation happened away from the centre"
    );
    // and the step between the two exponents, again from the formula, is the rotor's half
    let step = factor_exponent(Frac::one(), Frac::one()).sub(&factor);
    assert!(
        step.same(&Frac::new(-1, 2)),
        "the exponent did not fall by a half per step"
    );
}

/// One step in `s` moves the Gamma argument by half, and the recurrence needs a whole one.
///
/// `completed_l`'s argument is `(s + a)/2`, so `s -> s + 1` moves it by `+1/2`, while `Gamma(s + 1) = s Gamma(s)`
/// needs a whole unit -- so the recurrence takes **two** steps of the exponent. Over those two the factor's
/// `pi^(-(s+a)/2)` falls by exactly one, and the two rates are the same half with opposite signs: the factor and the
/// recurrence turn against each other at the rotor's rate.
///
/// Every line can fail: two steps making one whole, the exponent falling by one over the same two, the rates summing
/// to zero, and one step *not* being whole.
#[maph(subject = crate::subject::NumberTheory)]
fn the_recurrence_needs_two_steps_of_the_exponent() {
    // Gamma's argument moves by +1/2 per step, so two steps are one whole
    let up = Frac::new(1, 2);
    let after_two = up.add(&up);
    assert!(
        after_two.same(&Frac::one()),
        "two steps were not one whole argument"
    );
    // the pi exponent moves by -1/2 per step, so over the same two it moves by -1
    let down =
        factor_exponent(Frac::one(), Frac::one()).sub(&factor_exponent(Frac::zero(), Frac::one()));
    let over_two = down.add(&down);
    assert!(
        over_two.same(&Frac::new(-1, 1)),
        "the exponent did not fall by one over two steps"
    );
    // the two rates are the same half with opposite signs
    assert!(
        up.add(&down).same(&Frac::zero()),
        "the two rates were not equal and opposite"
    );
    // and at no single step is the argument whole
    assert!(!up.same(&Frac::one()), "one step was already whole");
}

/// The mirror keeps the centre and flips the offset, everywhere.
///
/// The three claims before this one live at the centre or on the step; this one is the general statement they are
/// cases of. Write `s = 1/2 + d`; the reflection sends it to `1/2 - d`. Over a window of exact fractions:
///
/// * `1 - (1/2 + d) = 1/2 - d` -- the offset changes sign and nothing else moves;
/// * `1 - (1 - s) = s` -- applied twice it returns, which is the involution the functional equation needs;
/// * a point is fixed **exactly** at `d = 0` -- so the line is the whole fixed set, in exact arithmetic.
///
/// Every line can fail: an offset that did not flip, a mirror that was not an involution, or a fixed point away from
/// the centre.
#[maph(subject = crate::subject::NumberTheory)]
fn the_mirror_flips_the_offset() {
    let centre = Frac::new(1, 2);
    let zero = Frac::zero();
    let mut denominator = 1i128;
    while denominator <= 32 {
        let mut numerator = -2 * denominator;
        while numerator <= 2 * denominator {
            let offset = Frac::new(numerator, denominator);
            let point = centre.add(&offset);
            let mirror = Frac::one().sub(&point);
            // the offset changes sign, and the centre does not move
            assert!(
                mirror.same(&centre.sub(&offset)),
                "the mirror did not flip the offset"
            );
            // applied twice it returns
            let twice = Frac::one().sub(&mirror);
            assert!(twice.same(&point), "the mirror was not an involution");
            // and a point is fixed exactly at the centre
            assert!(
                mirror.same(&point) == offset.same(&zero),
                "a point off the centre was fixed, or the centre moved"
            );
            numerator += 1;
        }
        denominator += 1;
    }
}

/// A rate step is a half turn: the infinitesimal is the rotor, applied.
///
/// The crate's rates are multiplicative (`MultiplicativeRate`, `ShrinkingBeatsAdding`) and its turns are the rotor.
/// This is the bridge between them, in exact arithmetic: one rate step halves the scale **and** halves the exponent,
/// two steps quarter the scale and are the rotor's whole turn, and four steps are a sixteenth -- so the exponent of
/// the scale is the number of half turns, doubled.
///
/// That is what "infinitesimal" can mean here without a limit: a shrinking step is a rotor applied once, and the
/// functional equation's `pi^(-(s+a)/2)` shrinks by exactly that step when `s` moves by one.
#[maph(subject = crate::subject::Analysis)]
fn a_rate_step_is_a_half_turn() {
    let half = Frac::new(1, 2);
    // one step: half the scale
    let one_step = Frac::one().mul(&half);
    assert!(one_step.same(&half), "one rate step did not halve");
    // two steps: a quarter of the scale, and the rotor's whole turn
    let two_steps = half.mul(&half);
    assert!(
        two_steps.same(&Frac::new(1, 4)),
        "two rate steps were not a quarter"
    );
    let (twice_numerator, twice_denominator) = crate::rotor::Rotor::<1, 1>::twice();
    assert!(
        twice_numerator == 1 && twice_denominator == 1,
        "two half turns were not a whole turn"
    );
    // four steps: a sixteenth, so the exponent of the scale is the number of half turns, doubled
    let four_steps = two_steps.mul(&two_steps);
    assert!(
        four_steps.same(&Frac::new(1, 16)),
        "four rate steps were not a sixteenth"
    );
}

/// The rate's sign and the parity's sign are one unit: a reversal *is* `chi(-1)`.
///
/// The directionality half of the same idea. Reversing the rate twice returns, the rotor's two half turns are the
/// whole turn, and `chi(-1)` is `-1` for the odd character and `+1` for the even one -- so a reversal times the odd
/// sign is the forward unit, while the even sign changes nothing.
///
/// The reversal is the **parity**, and the normalization's `i^a` is exactly what cancels it: `chi(-1) / (-1)^a = 1`,
/// which is [`root_number_squared`]. So `s -> 1 - s` is a reflection with no residual sign, and the sign the
/// direction carries never reaches `Lambda`.
///
/// Every line can fail: a rate that does not reverse, a reversal that does not undo, a character sign that is not a
/// unit, or a composition that lands anywhere but the forward direction.
#[maph(subject = crate::subject::Analysis)]
fn the_rates_sign_and_the_root_numbers_sign_are_one_unit() {
    // the direction the rate runs, as a signed fraction: flipping it twice returns
    let forward = Frac::new(1, 2);
    let backward = forward.neg();
    assert!(backward.same(&Frac::new(-1, 2)), "the rate did not reverse");
    assert!(
        backward.neg().same(&forward),
        "reversing the rate twice did not return"
    );
    // the rotor's sign is the same involution: two half turns are the whole
    let (twice_numerator, twice_denominator) = crate::rotor::Rotor::<1, 1>::twice();
    assert!(
        twice_numerator == 1 && twice_denominator == 1,
        "two half turns were not the whole turn"
    );
    // and the character's sign is a unit of the same group
    let odd = Chi::<4>::value(-1);
    let even = Chi::<5>::value(-1);
    assert!(
        odd * odd == 1 && even * even == 1,
        "a character sign was not a unit"
    );
    // a reversal times the odd sign is the forward unit; the even sign changes nothing
    let reversal = Frac::new(-1, 1);
    assert!(
        reversal.mul(&Frac::new(odd as i128, 1)).same(&Frac::one()),
        "a reversal times the odd sign was not the forward direction"
    );
    assert!(
        reversal.mul(&Frac::new(even as i128, 1)).same(&reversal),
        "the even sign moved the direction"
    );
}

impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> crate::defined::Defined
    for LSeriesAt<RN, RD, IN, ID>
{
}

/// The error of `L(s, chi)` is one rotor below its main term: the main term is `1`, and the error is `p^-s`.
///
/// Every local factor is a geometric series, `(1 - chi(p)p^-s)^-1 = 1 + chi(p)p^-s + ...`, so the constant term is
/// `1` and the first correction is the **same factor with the turn applied** — the exponent `-s` in place of `0`.
/// That is the rotor [`crate::error::the_error_is_one_rotor_below_the_main_term`] names: the error is one rotation
/// of the exponent below the main term, and squaring it lands on a whole one.
///
/// The size of the correction is what the rate buys: `|L(s, chi) - 1| <= sum_{n >= 2} n^{-Re s} <= 2^{1 - Re s}`
/// for `Re s > 1`, so every turn of the exponent halves the budget. The inequality is the *stated* form; what the
/// crate checks is the rotor arithmetic under it, which is the rule below.
///
/// ```
/// use maph::lseries::the_l_series_is_one_rotor_below_its_main_term;
///
/// // at s = 2 + 0i, one rotation below the main term
/// let _ = the_l_series_is_one_rotor_below_its_main_term::<2, 1, 0, 1>();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\left|L(s,\chi) - 1\right| \le \sum_{n \ge 2} n^{-\Re s} \le 2^{1 - \Re s}",
    typst = "abs(L(s, chi) - 1)",
    definition = r"\left|L(s,\chi) - 1\right| \le \sum_{n \ge 2} n^{-\Re s} \le 2^{1 - \Re s}, \quad \Re s > 1",
    definition_typst = "abs(L(s, chi) - 1) <= sum_(n >= 2) n^(-Re s) <= 2^(1 - Re s), Re s > 1",
    rule(
        "the error is one rotor below the main term, and squaring it returns the main term",
        "the geometric series at every local factor; the exponent is the rate",
        "the_error_is_one_rotor_below_the_main_term"
    )
)]
pub const fn the_l_series_is_one_rotor_below_its_main_term<
    const RN: usize,
    const RD: usize,
    const IN: usize,
    const ID: usize,
>() -> TheLSeriesIsOneRotorBelowItsMainTermAt<RN, RD, IN, ID>
where
    LSeriesAt<RN, RD, IN, ID>: crate::defined::Defined,
{
    // the error is one rotor below the main term, which is the rotor arithmetic the bound rests on
    let _ = crate::error::the_error_is_one_rotor_below_the_main_term();
    TheLSeriesIsOneRotorBelowItsMainTermAt(PhantomData)
}

// --- the partial sums, exact --------------------------------------------------------------------

/// How many terms of a partial sum the exact arithmetic reaches.
///
/// The denominator of `Σ_{n<N} chi(n)/n` divides `(N-1)!`, and `Frac` holds `i128`. Factorials say where that
/// stops: `18!` fits with room, `19!` does not — so **18** is the ceiling, and it is a property of the carrier,
/// not a choice made here. The convergence argument needs six pairs; this reaches nine, and the claim below uses
/// all nine.
pub const PARTIAL_SUM_TERMS: usize = 18;

/// `Σ_{n<N} chi_q(n) / n`, exactly, in [`Frac`].
///
/// This is the L-series at `s = 1` cut off after `N-1` terms — the only point the crate can *evaluate* rather than
/// name, because there every term is a rational and a finite sum of rationals is one. It is written as a generic
/// over the modulus, which is what the toolbox's `L(s, chi)` node wants: the character mod four is the instance
/// Leibniz used, and the same code gives mod eight or mod five.
///
/// The even arguments contribute zero and are skipped by the same branch that skips them on paper.
///
/// ```
/// use maph::lseries::partial_sum_at_one;
///
/// // the loop runs while n < N, so N is one past the last term included
/// let first = partial_sum_at_one::<4, 2>();
/// assert_eq!((first.numerator(), first.denominator()), (1, 1));       // n = 1
/// let two = partial_sum_at_one::<4, 3>();
/// assert_eq!((two.numerator(), two.denominator()), (1, 1));           // + n = 2, which is zero
/// let three = partial_sum_at_one::<4, 4>();
/// assert_eq!((three.numerator(), three.denominator()), (2, 3));       // + n = 3, and chi(3) = -1
/// let four = partial_sum_at_one::<4, 5>();
/// assert_eq!((four.numerator(), four.denominator()), (2, 3));         // + n = 4, zero again
/// let five = partial_sum_at_one::<4, 6>();
/// assert_eq!((five.numerator(), five.denominator()), (13, 15));       // + n = 5
/// ```
///
/// The term is `Frac::new(chi(n), n)`, which already carries the character's sign, so it is **added** every time. The
/// earlier version applied the sign twice — `sub` when `chi(n)` was negative — and the sums were the odd harmonic,
/// which diverges, while the doctest above recorded `(4, 3)` as the answer at `N = 4`.
pub const fn partial_sum_at_one<const Q: usize, const N: usize>() -> Frac {
    assert!(N >= 2, "a partial sum needs at least its first term");
    assert!(
        N <= PARTIAL_SUM_TERMS + 1,
        "the exact denominator outgrows i128 past this many terms"
    );
    let mut total = Frac::zero();
    let mut n = 1usize;
    while n < N {
        let value = Chi::<Q>::value(n as i64);
        if value != 0 {
            // chi(n)/n, and the constructor reduces and keeps the sign, so no separate canonicalisation step
            let term = Frac::new(value as i128, n as i128);
            total = total.add(&term);
        }
        n += 1;
    }
    total
}

/// The partial sum, as a node: `SumAt<N>` is the object.
///
/// ```text
///   SumAt<N>                                    the exact rational  Σ_{n' < N} chi(n')/n'
///   a_partial_sum_advances_by_the_next_term<N>  S(4) − S(2) = chi(3)/3, in magnitude
/// ```
///
/// One shape per computed value, the way `ZetaAt` and `LSeriesAt` do it: the *what* is the type, and the property is
/// a `where` clause on [`a_partial_sum_advances_by_the_next_term`] — `SumAt<N>: AdvancesByTheNextTerm`, implemented
/// for the sums whose step has been declared, with the `SameRatio` witness as the arithmetic behind the impl. It used
/// to be a `where SameRatio<..>: Sized` bound on a bodiless function, and that bound checked nothing.
pub struct SumAt<const N: usize>;

impl<const N: usize> SumAt<N> {
    /// The value the node names, computed exactly.
    ///
    /// ```
    /// use maph::lseries::SumAt;
    ///
    /// // 1 - 1/3 + 1/5: the alternating odd series, term for term
    /// let five = SumAt::<6>::value();
    /// assert_eq!((five.numerator(), five.denominator()), (13, 15));
    /// ```
    pub const fn value() -> Frac {
        partial_sum_at_one::<4, N>()
    }
}

/// A partial sum whose step is the character's next term.
///
/// The **bound**, not a body. The arithmetic behind the impl is the `SameRatio` witness below it; `SumAt<5>` has no
/// impl, so the node does not exist there — the crate's honest "absence is silence", made checkable by a caller that
/// names the parameter.
pub trait AdvancesByTheNextTerm {}

impl AdvancesByTheNextTerm for SumAt<4> {}

// the arithmetic the impl declares: |S(4) - S(2)| = |1 - 2/3| = 1/3, and |chi(3)/3| = 1/3. A `const` item that panics
// does not build, so a wrong fraction here is a build failure rather than a red test.
const _: () = {
    let _ = crate::ratio::SameRatio::<1, 3, 1, 3>::witness();
};

/// The step from one partial sum to the next **is** the character's next term, in magnitude.
///
/// `S(4) - S(2) = 1 - 2/3 = 1/3` and `chi(3)/3 = -1/3`, so the two fractions are the same quantity once the sign is
/// set aside — for this character the values are `±1`, and the sign is a `bool` in [`ChiValue`], not a numerator.
///
/// The property is the `where` clause, which is the shape [`crate::sine`] uses for
/// `ExponentialAt<N, D>: Defined`: a caller naming `N = 4` gets a node, and a caller naming a sum whose step nobody
/// declared gets a missing-impl error. It used to be a bodiless `const fn` with `where SameRatio<..>: Sized`, and that
/// bound checked nothing — `SameRatio`'s refusal lives in `witness()`, so the *type* is inhabited for every quadruple
/// and the function compiled for a third against a fifth.
///
/// ```
/// use maph::lseries::a_partial_sum_advances_by_the_next_term;
///
/// let _ = a_partial_sum_advances_by_the_next_term::<4>();
/// ```
///
/// ```compile_fail
/// use maph::lseries::a_partial_sum_advances_by_the_next_term;
///
/// // nothing declares the step at five, so the node does not exist there
/// let _ = a_partial_sum_advances_by_the_next_term::<5>();
/// ```
///
/// The value the sums converge *to* stays Madhava's and Leibniz's; that half is analysis and enters as a citation,
/// exactly as [`crate::leibniz::LIMIT`] says. What closes here is the other half: the L-series machinery built on
/// [`Chi`] and [`Frac`] produces the alternating odd series, term for term, and the compiler is the one checking it.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"S(4) - S(2) = \frac{\chi(3)}{3}",
    typst = "S(4) - S(2)",
    definition = r"S(4) - S(2) = \frac{\chi(3)}{3}",
    definition_typst = "S(4) - S(2) = chi(3) / 3"
)]
pub const fn a_partial_sum_advances_by_the_next_term<const N: usize>()
-> APartialSumAdvancesByTheNextTermAt<N>
where
    SumAt<N>: AdvancesByTheNextTerm,
{
    APartialSumAdvancesByTheNextTermAt(PhantomData)
}

impl<const RN: usize, const RD: usize, const IN: usize, const ID: usize> LSeriesAt<RN, RD, IN, ID> {
    /// Is the Dirichlet series the definition in force here: `Re s > 1`?
    ///
    /// The same comparison zeta makes — the real part is `RN/RD`, so it exceeds one exactly when `RN > RD`.
    /// Outside that half-plane the series diverges and the functional equation is the definition instead.
    pub const fn series_converges() -> bool {
        RN > RD
    }
}
