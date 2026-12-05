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
use crate::logarithm::logarithm;
use crate::quadratic::{Chi4, Chi5};
use proofcarry_macros::{function, math};

/// How far the coefficient identity is checked. A coefficient above this is `generic` and unevaluated.
pub const CHECKED_TO: usize = 60;

/// The coefficients of a truncated Dirichlet series, indexed by `n`.
///
/// Index zero is unused: there is no `n = 0` term in an L-series, and leaving it in makes every index equal to the
/// number it names.
pub type Series = [i64; CHECKED_TO + 1];

/// The series with a single `1` at `n = 1`: the multiplicative identity, and the empty Euler product.
pub const fn unit() -> Series {
    let mut coefficients = [0i64; CHECKED_TO + 1];
    coefficients[1] = 1;
    coefficients
}

/// Multiply by the local factor `1 / (1 - c p^(-s))`, which is the geometric series `sum over k of c^k p^(-ks)`.
///
/// The convolution is the whole of the Euler product: multiplying by a local factor adds every power of that prime
/// with the character's value raised to the same power.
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

/// Is `n` prime? Trial division to the square root, which is enough for the bound here.
pub const fn is_prime(n: usize) -> bool {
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

/// The Euler product over every prime below the bound, as coefficients.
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
#[math(
    subject = crate::subject::NumberTheory,
    needs = "ACharacterValueIsARootOfUnity"
)]
pub struct TheEulerProductIsTheDirichletSeries;

impl TheEulerProductIsTheDirichletSeries {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        let characters: [fn(i64) -> i64; 2] = [Chi4::value, Chi5::value];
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

/// The root number is a **root of unity**, so the functional equation of `L(s, chi)` is a reflection.
///
/// [`crate::gauss`] proves `tau^2 = chi(-1) q` for a real character. Divide both sides by `q` and the root number
/// `epsilon = tau / sqrt(q)` satisfies `epsilon^2 = chi(-1)`, which is `+1` or `-1`: a root of unity, so it has
/// modulus one and cannot scale a zero. That is why the functional equation reads `Lambda(s) = epsilon Lambda(1-s)`
/// rather than `Lambda(s) = (something growing) Lambda(1-s)`.
#[math(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheRootNumberIsARootOfUnity;

impl TheRootNumberIsARootOfUnity {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a real character's sign at -1
        let even = Chi5::value(-1);
        let odd = Chi4::value(-1);

        // epsilon^2 = chi(-1), which must be a unit of the integers
        assert!(
            even == 1 || even == -1,
            "an even character's sign is not a unit"
        );
        assert!(
            odd == 1 || odd == -1,
            "an odd character's sign is not a unit"
        );

        // and the two cases really are different: one character is even, the other odd
        assert!(even != odd, "the two characters have the same parity");

        // a root of unity has modulus squared one, and here the modulus squared *is* chi(-1), so it is a unit
        assert!(
            even * even == 1 && odd * odd == 1,
            "the root number's square is not one"
        );
        Self
    }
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
#[math(
    subject = crate::subject::NumberTheory,
    needs = "ACharacterValueIsARootOfUnity"
)]
pub struct TheLocalFactorIsAGeometricSeries;

impl TheLocalFactorIsAGeometricSeries {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        let characters: [fn(i64) -> i64; 2] = [Chi4::value, Chi5::value];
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
#[math(subject = crate::subject::NumberTheory, const_check = true)]
pub struct ACharacterValueIsARootOfUnity;

impl ACharacterValueIsARootOfUnity {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a `const fn` cannot call through a function pointer, so the two characters are named rather than looped
        let mut n = 1usize;
        while n <= CHECKED_TO {
            let mut which = 0usize;
            while which < 2 {
                let value = if which == 0 {
                    Chi4::value(n as i64)
                } else {
                    Chi5::value(n as i64)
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
        Self
    }
}

/// For an **odd** character the root number squares to minus one, so the functional equation is a quarter turn.
///
/// `epsilon^2 = chi(-1)`, and an odd character has `chi(-1) = -1`. Applying the functional equation twice therefore
/// negates `Lambda`, and applying it four times returns: the root number has **order four**, exactly the shape
/// [`crate::turn::AQuarterTurnSwapsTheCoordinates`] describes on the circle. An even character's root number squares
/// to `+1` and is an involution instead -- which is why the two parities behave differently, and why the crate calls
/// the first one a turn rather than a reflection.
#[math(
    subject = crate::subject::NumberTheory,
    needs = "ACharacterValueIsARootOfUnity;TheRootNumberIsARootOfUnity"
)]
pub struct TheRootNumberOfAnOddCharacterIsAQuarterTurn;

impl TheRootNumberOfAnOddCharacterIsAQuarterTurn {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let odd = Chi4::value(-1);
        let even = Chi5::value(-1);
        assert!(odd == -1, "the character mod four is not odd");
        assert!(even == 1, "the character mod five is not even");

        // epsilon^2 = chi(-1): minus one for the odd character, so four applications return and two do not
        let eps_squared_odd = odd;
        let eps_fourth_odd = eps_squared_odd * eps_squared_odd;
        assert!(
            eps_squared_odd == -1,
            "the odd root number does not square to minus one"
        );
        assert!(eps_fourth_odd == 1, "four applications do not return");

        // an involution squares to one, so the even case is a different order
        let eps_squared_even = even;
        assert!(
            eps_squared_even == 1,
            "the even root number is not an involution"
        );
        assert!(
            eps_squared_odd != eps_squared_even,
            "the two parities have the same root number, so the claim says nothing"
        );
        Self
    }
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
#[function(
    tex = r"L(s, \chi)",
    typst = "L(s, chi)",
    subject = crate::subject::NumberTheory,
    definition = r"L(s, \chi) = \prod_p \left(1 - \chi(p) p^{-s}\right)^{-1}",
    definition_typst = "L(s, chi) = product_p (1 - chi(p) p^(-s))^(-1)",
    rule(
        "the sum of chi(n)/n^s over every n is a product over every prime",
        "Dirichlet (1837): the Euler product, applied factor by factor",
        "TheEulerProductIsTheDirichletSeries"
    ),
    rule(
        "at s = 1 the character mod four gives pi/4",
        "Madhava (c. 1400); Leibniz (1674) -- the alternating odd series",
        "LeibnizAtOne"
    )
)]
pub const fn l_series<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
    chi: ModFour,
) -> LSeriesAt<RN, RD, IN, ID> {
    // every local factor is p^-s = e^(-s log p): the product is built out of log and exp
    let _ = (s, chi, logarithm(crate::ratio::Ratio::<1, 1>::new()));
    LSeriesAt
}
