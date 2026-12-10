//! Gauss sums, proved: `tau(chi) * conjugate(tau(chi)) = q` for a primitive character modulo `q`.
//!
//! Not the Gaussian integers. Those are [`crate::gaussian_integers`], and the two modules are
//! unrelated: this one is about characters, that one is about `Z[i]`.
//!
//! # What the sum is
//!
//! ```text
//!   tau(chi)  =  sum over a mod q of  chi(a) * zeta_q^a          zeta_q = e^(2 pi i / q)
//! ```
//!
//! and the one fact everything downstream needs is that its **squared modulus is the modulus**:
//!
//! ```text
//!   tau * conjugate(tau)  =  q
//! ```
//!
//! That is what makes the root number `tau / sqrt(q)` have modulus one, which is what makes the
//! functional equation of `L(s, chi)` a *reflection* rather than something with a growth factor in it.
//! For a real character there is a sharper form, `tau^2 = chi(-1) * q`, which the same computation
//! gives for free.
//!
//! # Why this module can check it
//!
//! `zeta_q` is not a real number for `q > 4`, so a float would be the only way to "check" it -- except
//! that the sum lies in the **cyclotomic integers** `Z[zeta_q]`, which is arithmetic with no floats in
//! it at all. An element is a polynomial in `zeta_q` of degree below `phi(q)`, with integer
//! coefficients, multiplied modulo the cyclotomic polynomial. Conjugation sends `zeta_q` to
//! `zeta_q^(q-1)`, which on the basis is a permutation of monomials.
//!
//! So the identity is proved exactly, in integers, once per character:
//!
//! ```
//! use maph::gauss::{Gauss, Gmod, squared_modulus_is_the_modulus};
//!
//! squared_modulus_is_the_modulus::<Gmod<4>>();
//! squared_modulus_is_the_modulus::<Gmod<5>>();
//! // the character mod four has tau = 2i, so its squared modulus is four
//! assert_eq!(Gauss::<Gmod<4>>::show().squared_modulus(), Some(4));
//! assert_eq!(Gauss::<Gmod<5>>::show().squared_modulus(), Some(5));
//! ```
//!
//! And for a real character, the sharper square:
//!
//! ```
//! use maph::gauss::{Gauss, Gmod, square_is_the_parity_times_the_modulus};
//!
//! square_is_the_parity_times_the_modulus::<Gmod<3>>();
//! // mod three: tau^2 = -3, because the character is odd
//! assert_eq!(Gauss::<Gmod<3>>::show().squared(), Some(-3));
//! // mod five: tau^2 = +5, because it is even
//! assert_eq!(Gauss::<Gmod<5>>::show().squared(), Some(5));
//! ```
//!
//! Both are `pub const fn`s generic in the character, because a sentence about every character cannot have a
//! `struct The…` for a name: the noun would be the property and the instances would live in a test file. The
//! registered statements, `the_squared_modulus_is_the_modulus` and `the_square_is_the_parity_times_the_modulus`,
//! are the four moduli this crate names, and `tests/gauss.rs` carries a character that deliberately fails so the
//! assertion is one that can.

use crate::quadratic::Chi;
use maph_macros::maph;

/// A cyclotomic field --- `zeta_q`, with everything else a **function of `q`**.
///
/// The order is a parameter, not a number an author types next to a table an author also types. `Zeta<8>` says eight
/// once; the degree and the polynomial are computed from it, so they cannot disagree with it. A field with a
/// mistyped table is not a field this crate can describe.
pub trait CyclotomicField<const CEIL: usize = DEFAULT_CEIL> {
    /// The order: `zeta_q`.
    const ORDER: usize;
    /// The degree of the cyclotomic polynomial, `phi(q)`.
    const DEGREE: usize;
    /// The coefficients of `Phi_q`, lowest power first, `DEGREE + 1` of them and zero padding above.
    const PHI: [i64; CEIL];
}

/// The widest order the cyclotomic buffers hold — the **bracket**, and the reason `Phi_q` needs no const generic.
///
/// A coefficient array cannot be sized by `phi(q) + 1`: `[i64; D + 1]` is "generic parameters may not be used in const
/// operations" (probed on 1.100.1), and `[i64; D]` is legal but one slot short. So the width is not computed in a type
/// position at all — it is **bracketed** by a power of two far above it, and the buffer reserves the bracket. That is
/// the beano: `2^(b-1) <= phi(q) < 2^b`, one number chosen for the whole family, checked at const time.
///
/// This is decoupled from [`crate::quadratic::MAX_PERIOD`] on purpose. A character's `VALUES` table is one byte per
/// residue and only ever eight wide; a field's buffer is eight bytes per coefficient and worth spending. The two were
/// aliased, which meant a field could not exist for an order a character table had no business holding.
///
/// # The bracket, and the ceiling that replaced it
///
/// A coefficient array cannot be sized by `phi(q) + 1`: `[i64; D + 1]` is "generic parameters may not be used in const
/// operations" (probed on 1.100.1), and `[i64; D]` is legal but one slot short. So the width is never computed in a
/// type position. It is **carried**: [`Root`] and [`Elem`] take a ceiling as a const parameter and reserve it.
///
/// The reason that costs nothing is that **const generic defaults are stable** (probed on 1.100.1):
///
/// ```text
/// pub struct Root<const Q: usize, const CEIL: usize = DEFAULT_CEIL>;
/// Root<8>            // every existing site, unchanged, gets 512 slots
/// Root<8, 16>        // and a caller who knows better can narrow it
/// ```
///
/// So this number is no longer a cap on which fields can exist — it is the default ceiling, and a field for an order
/// above it is one written parameter away. What [`MAX_ORDER`] still bounds is the *tables*, not the type.
pub const MAX_ORDER: usize = 360;

/// The ceiling a field gets when the caller does not name one.
///
/// This is what makes the generic version cost nothing: `const` generic **defaults are stable**, so `Root<8>` still
/// means `Root<8, DEFAULT_CEIL>` at every existing site while `Root<8, 16>` can narrow the buffer. Probed on 1.100.1 --
/// `struct Root<const Q: usize, const CEIL: usize = 512>` accepts both spellings.
pub const DEFAULT_CEIL: usize = 512;

/// How many slots `Phi_q` needs, **for that one order**: `q + 1` for `x^q - 1` before it is divided down, and
/// `2 phi(q) - 1` for a product of two elements. The larger, because both buffers are the same buffer.
pub const fn ceiling_needed(q: usize) -> usize {
    let product = 2 * totient(q) - 1;
    if q + 1 > product { q + 1 } else { product }
}

/// `zeta_q` itself. The only thing the caller supplies is the order.
///
/// ```
/// use maph::gauss::{Elem, Root};
///
/// // the primitive eighth root of unity: zeta^4 = -1, so zeta^8 = 1 and the cosine is sqrt(2)/2
/// let zeta = Elem::<Root<8>>::root(1);
/// let fourth = zeta.multiply(&zeta).multiply(&zeta).multiply(&zeta);
/// assert_eq!(fourth.as_rational(), Some(-1));
/// ```
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Root<const Q: usize, const CEIL: usize = DEFAULT_CEIL>;

impl<const Q: usize, const CEIL: usize> CyclotomicField<CEIL> for Root<Q, CEIL> {
    const ORDER: usize = Q;
    const DEGREE: usize = totient(Q);
    const PHI: [i64; CEIL] = {
        // the bracket, checked where the type can see it: a ceiling too small for this order is a build failure
        // naming the number it needs, not a truncated polynomial.
        assert!(
            CEIL >= ceiling_needed(Q),
            "the ceiling is too narrow for this order"
        );
        cyclotomic::<CEIL>(Q)
    };
}

/// Euler's totient --- how many integers up to `q` share no factor with it. This is `phi(q)`, the degree of `Phi_q`.
pub const fn totient(q: usize) -> usize {
    let mut count = 0usize;
    let mut k = 1usize;
    while k <= q {
        if shares_no_factor(k, q) {
            count += 1;
        }
        k += 1;
    }
    count
}

/// Whether the two integers have no common factor above one.
const fn shares_no_factor(a: usize, b: usize) -> bool {
    let mut left = a;
    let mut right = b;
    while right != 0 {
        let carry = left % right;
        left = right;
        right = carry;
    }
    left == 1
}

/// `Phi_q`, lowest power first: `x^q - 1` divided by the polynomial of every proper divisor of `q`, `Phi_1` included.
///
/// Computed rather than typed. A table an author writes is a second copy of a fact, and two copies drift; the two
/// places a cyclotomic polynomial used to be stated (`ORDER` and `PHI`) are now one.
pub const fn cyclotomic<const CEIL: usize>(q: usize) -> [i64; CEIL] {
    assert!(
        CEIL >= ceiling_needed(q),
        "the coefficient array is too narrow for a cyclotomic polynomial this tall"
    );
    let mut numerator = [0i64; CEIL];
    numerator[0] = -1;
    numerator[q] = 1;
    let mut divisor = 1usize;
    while divisor < q {
        if q % divisor == 0 {
            numerator = divide(numerator, &cyclotomic::<CEIL>(divisor), totient(divisor));
        }
        divisor += 1;
    }
    let mut coefficients = [0i64; CEIL];
    let mut index = 0usize;
    while index < CEIL {
        coefficients[index] = numerator[index];
        index += 1;
    }
    coefficients
}

/// Divide by a monic `factor` of the given degree, assuming the division is exact.
const fn divide<const CEIL: usize>(
    numerator: [i64; CEIL],
    factor: &[i64; CEIL],
    degree: usize,
) -> [i64; CEIL] {
    let mut working = numerator;
    let mut quotient = [0i64; CEIL];
    let mut top = CEIL - 1;
    while top > 0 && working[top] == 0 {
        top -= 1;
    }
    while top >= degree {
        let lead = working[top];
        let shift = top - degree;
        quotient[shift] = lead;
        if lead != 0 {
            let mut power = 0usize;
            while power <= degree {
                working[shift + power] -= lead * factor[power];
                power += 1;
            }
        }
        working[top] = 0;
        if top == 0 {
            break;
        }
        top -= 1;
    }
    quotient
}

/// `zeta` is one for the first time at its own order, evaluated for every field the crate offers.
///
/// The table is computed, so no author can mistype it; what can still be wrong is the **computation**, and this is
/// where it is run. It is an evaluation rather than a claim because there is no longer a statement for a claim to
/// name --- the statement is the definition.
const _: () = {
    check_order::<Root<3>>();
    check_order::<Root<4>>();
    check_order::<Root<5>>();
    check_order::<Root<6>>();
    check_order::<Root<7>>();
    check_order::<Root<8>>();
};

/// Panic unless `zeta` has order exactly `F::ORDER`.
const fn check_order<F: CyclotomicField>() {
    let zeta = Elem::<F>::root(1);
    let mut power = Elem::<F>::one();
    let mut k = 1usize;
    while k <= F::ORDER {
        power = power.multiply(&zeta);
        let is_one = matches!(power.as_rational(), Some(1));
        if k < F::ORDER {
            assert!(
                !is_one,
                "zeta was one at a smaller power than its stated order"
            );
        } else {
            assert!(is_one, "zeta to the stated order was not one");
        }
        k += 1;
    }
}

/// An element of `Z[zeta_q]`: integer coefficients below `phi(q)`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Elem<F: CyclotomicField<CEIL>, const CEIL: usize = DEFAULT_CEIL> {
    coefficients: [i64; CEIL],
    field: core::marker::PhantomData<F>,
}

impl<F: CyclotomicField<CEIL>, const CEIL: usize> Elem<F, CEIL> {
    /// Zero.
    pub const fn zero() -> Self {
        Self {
            coefficients: [0; CEIL],
            field: core::marker::PhantomData,
        }
    }

    /// One.
    pub const fn one() -> Self {
        let mut coefficients = [0i64; CEIL];
        coefficients[0] = 1;
        Self {
            coefficients,
            field: core::marker::PhantomData,
        }
    }

    /// The monomial `zeta^k`, reduced.
    pub const fn root(k: usize) -> Self {
        let exponent = k % F::ORDER;
        let mut coefficients = [0i64; CEIL];
        if exponent < F::DEGREE {
            coefficients[exponent] = 1;
            Self {
                coefficients,
                field: core::marker::PhantomData,
            }
        } else {
            // reduce x^exponent by the cyclotomic polynomial, one degree at a time
            // start from the monomial and work down
            let mut working = [0i64; CEIL];
            working[exponent] = 1;
            let mut degree = exponent;
            while degree >= F::DEGREE {
                let lead = working[degree];
                if lead != 0 {
                    // subtract lead * x^(degree - DEGREE) * Phi
                    let shift = degree - F::DEGREE;
                    let mut power = 0usize;
                    while power <= F::DEGREE {
                        working[shift + power] -= lead * F::PHI[power];
                        power += 1;
                    }
                }
                working[degree] = 0;
                degree -= 1;
            }
            let mut index = 0usize;
            while index < F::DEGREE {
                coefficients[index] = working[index];
                index += 1;
            }
            Self {
                coefficients,
                field: core::marker::PhantomData,
            }
        }
    }

    /// The coefficient of `zeta^k`.
    pub const fn coefficient(&self, k: usize) -> i64 {
        self.coefficients[k]
    }

    /// Is this a whole number, and which one?
    pub const fn as_rational(&self) -> Option<i64> {
        let mut index = 1usize;
        while index < F::DEGREE {
            if self.coefficients[index] != 0 {
                return None;
            }
            index += 1;
        }
        Some(self.coefficients[0])
    }

    /// Plus.
    pub const fn add(&self, other: &Self) -> Self {
        let mut coefficients = [0i64; CEIL];
        let mut index = 0usize;
        while index < CEIL {
            coefficients[index] = self.coefficients[index] + other.coefficients[index];
            index += 1;
        }
        Self {
            coefficients,
            field: core::marker::PhantomData,
        }
    }

    /// Times, with the product reduced by the cyclotomic polynomial.
    pub const fn multiply(&self, other: &Self) -> Self {
        let mut raw = [0i64; CEIL];
        let mut left = 0usize;
        while left < F::DEGREE {
            let mut right = 0usize;
            while right < F::DEGREE {
                raw[left + right] += self.coefficients[left] * other.coefficients[right];
                right += 1;
            }
            left += 1;
        }
        let mut degree = 2 * F::DEGREE - 1;
        while degree >= F::DEGREE {
            let lead = raw[degree];
            if lead != 0 {
                let shift = degree - F::DEGREE;
                let mut power = 0usize;
                while power <= F::DEGREE {
                    raw[shift + power] -= lead * F::PHI[power];
                    power += 1;
                }
            }
            raw[degree] = 0;
            if degree == 0 {
                break;
            }
            degree -= 1;
        }
        let mut coefficients = [0i64; CEIL];
        let mut index = 0usize;
        while index < F::DEGREE {
            coefficients[index] = raw[index];
            index += 1;
        }
        Self {
            coefficients,
            field: core::marker::PhantomData,
        }
    }

    /// The squared modulus, `z` times its conjugate, when that product is rational.
    ///
    /// A single root of unity has length one and its conjugate is its inverse, so its product is `1`.
    /// A **sum** of roots need not be so obliging: `z * conj(z)` is an algebraic integer, and it is
    /// rational only for special `z` -- `zeta + zeta^2` in `Q(zeta_5)` gives `1 - zeta - zeta^2`,
    /// which is not. So the function returns `Option` rather than `i64`, and the `Option` is the
    /// honest part of it: `None` is a real answer here, not a should-never-happen.
    ///
    /// ```
    /// use maph::gauss::{Elem, Root};
    ///
    /// // an eighth root of unity has length one, and two of them have length four
    /// assert_eq!(Elem::<Root<8>>::root(1).squared_modulus(), Some(1));
    /// let two = Elem::<Root<8>>::root(1).add(&Elem::<Root<8>>::root(1));
    /// assert_eq!(two.squared_modulus(), Some(4));
    /// ```
    pub const fn squared_modulus(&self) -> Option<i64> {
        self.multiply(&self.conjugate()).as_rational()
    }

    /// The negative.
    ///
    /// ```
    /// use maph::gauss::{Elem, Root};
    ///
    /// let sum = Elem::<Root<3>>::root(1).add(&Elem::<Root<3>>::root(1).neg());
    /// assert_eq!(sum.as_rational(), Some(0));
    /// ```
    pub const fn neg(&self) -> Self {
        let mut coefficients = [0i64; CEIL];
        let mut index = 0usize;
        while index < CEIL {
            coefficients[index] = -self.coefficients[index];
            index += 1;
        }
        Self {
            coefficients,
            field: core::marker::PhantomData,
        }
    }

    /// Multiply by an **integer**, which needs the sign handled: a loop that adds `times` copies does nothing
    /// at all when `times` is negative, and that is a bug worth not writing twice.
    ///
    /// ```
    /// use maph::gauss::{Elem, Root};
    ///
    /// // three times an eighth of a turn, and minus three times it, add to nothing
    /// let three = Elem::<Root<4>>::root(1).scale(3);
    /// let back = Elem::<Root<4>>::root(1).scale(-3);
    /// assert_eq!(three.add(&back).as_rational(), Some(0));
    /// assert_eq!(Elem::<Root<4>>::root(1).scale(0).as_rational(), Some(0));
    /// ```
    pub const fn scale(&self, times: i64) -> Self {
        let mut coefficients = [0i64; CEIL];
        let mut index = 0usize;
        while index < CEIL {
            coefficients[index] = self.coefficients[index] * times;
            index += 1;
        }
        Self {
            coefficients,
            field: core::marker::PhantomData,
        }
    }

    /// The conjugate: `zeta` goes to `zeta^(-1)`.
    pub const fn conjugate(&self) -> Self {
        let mut total = Self::zero();
        let mut index = 0usize;
        while index < F::DEGREE {
            let coefficient = self.coefficients[index];
            if coefficient != 0 {
                let inverse = (F::ORDER - (index % F::ORDER)) % F::ORDER;
                let monomial = Self::root(inverse);
                total = total.add(&monomial.scale(coefficient));
            }
            index += 1;
        }
        total
    }
}

/// A character's Gauss sum, under the name the docs use.
///
/// An **alias**, not a struct: `Gmod<Q>` was a second name for a character that also carried a field, and once
/// `Character<Quadratic>` owns `Field` there is nothing left for it to add. `Gauss<Gmod<3>>` and `Gauss<Chi<3>>` are
/// the same type, which is the point.
pub type Gmod<const Q: usize> = Chi<Q>;

/// The Gauss sum itself, computed in the cyclotomic integers.
pub struct Gauss<D: crate::quadratic::Character<crate::quadratic::Quadratic>>(
    core::marker::PhantomData<D>,
);

impl<D: crate::quadratic::Character<crate::quadratic::Quadratic>> Gauss<D> {
    /// The sum, ready to be asked for its value.
    pub const fn show() -> Self {
        Self(core::marker::PhantomData)
    }

    /// `tau(chi)`, summed term by term.
    pub const fn tau() -> Elem<D::Field> {
        let mut total = Elem::<D::Field>::zero();
        let mut a = 0usize;
        while a < D::PERIOD {
            let value = D::VALUES[a] as i64;
            if value != 0 {
                let root = Elem::<D::Field>::root(a);
                total = total.add(&root.scale(value));
            }
            a += 1;
        }
        total
    }

    /// `tau * conjugate(tau)`, which must be the whole number `q`.
    ///
    /// `None` when the product is not a whole number, which is the refusal: the crate returns the `Option` its own
    /// `Elem::squared_modulus` already gives rather than flattening it into a number that silently compares unequal.
    pub const fn squared_modulus(&self) -> Option<i64> {
        let tau = Self::tau();
        tau.multiply(&tau.conjugate()).as_rational()
    }

    /// `tau^2`, which is a whole number only for a real character.
    pub const fn squared(&self) -> Option<i64> {
        let tau = Self::tau();
        tau.multiply(&tau).as_rational()
    }
}

impl<D: crate::quadratic::Character<crate::quadratic::Quadratic>> Copy for Gauss<D> {}
impl<D: crate::quadratic::Character<crate::quadratic::Quadratic>> Clone for Gauss<D> {
    fn clone(&self) -> Self {
        *self
    }
}

/// `|tau|^2 = q`, written **once for every character** — the sentence has no instances in it.
///
/// A `const fn` and not a `#[test]`, because a test may not have non-lifetime generic parameters: a generic
/// sentence can only be instantiated by its caller, and [`the_squared_modulus_is_the_modulus`] below is that
/// caller. The body is the statement; there is no trait named after it and no `struct The…` to be a noun.
pub const fn squared_modulus_is_the_modulus<
    D: crate::quadratic::Character<crate::quadratic::Quadratic>,
>() {
    match Gauss::<D>(core::marker::PhantomData).squared_modulus() {
        Some(value) => assert!(
            value == D::PERIOD as i64,
            "the Gauss sum's squared modulus was not the modulus"
        ),
        None => panic!("the Gauss sum's squared modulus was not a whole number"),
    }
}

/// The characters this crate names, and nothing else: a modulus nobody lists is checked by nobody, which is
/// the honest cost of `D` being a type rather than a value.
///
/// `#[maph]` writes `const _: () = the_squared_modulus_is_the_modulus();` under this body, so the four
/// instantiations are evaluated while the crate compiles.
#[maph(subject = crate::subject::NumberTheory)]
fn the_squared_modulus_is_the_modulus() {
    squared_modulus_is_the_modulus::<Gmod<3>>();
    squared_modulus_is_the_modulus::<Gmod<4>>();
    squared_modulus_is_the_modulus::<Gmod<5>>();
    squared_modulus_is_the_modulus::<Gmod<8>>();
}

/// `tau^2 = chi(-1) * q` — the same character, read without the conjugate.
///
/// Only whole when the character is real, which every `Gmod` this crate names is.
pub const fn square_is_the_parity_times_the_modulus<
    D: crate::quadratic::Character<crate::quadratic::Quadratic>,
>() {
    let expected = D::PARITY * D::PERIOD as i64;
    match Gauss::<D>(core::marker::PhantomData).squared() {
        Some(value) => assert!(
            value == expected,
            "tau squared was not the parity times the modulus"
        ),
        None => panic!("tau squared was not a whole number, so the character is not real"),
    }
}

/// The same four characters, and the same problem: the list is the claim.
#[maph(subject = crate::subject::NumberTheory)]
fn the_square_is_the_parity_times_the_modulus() {
    square_is_the_parity_times_the_modulus::<Gmod<3>>();
    square_is_the_parity_times_the_modulus::<Gmod<4>>();
    square_is_the_parity_times_the_modulus::<Gmod<5>>();
    square_is_the_parity_times_the_modulus::<Gmod<8>>();
}

/// The point as a value, as a node.
impl crate::defined::Defined for ThePointValueAt {}

/// The point held as a **sum of powers**, as a node: `sum c_k zeta^k`.
///
/// The type is a marker and cannot add; this is the same object with coefficients, and it is what
/// [`crate::Ring`] can actually operate on.
#[maph(
    subject = crate::subject::Numbers,
    definition = r"z = \sum_k c_k\,\zeta^k",
    definition_typst = "z = sum_k c_k zeta^k"
)]
pub const fn the_point_value() -> ThePointValueAt {
    crate::symbol::the_point();
    ThePointValueAt(core::marker::PhantomData)
}

/// The Gauss sum, as a node.
impl crate::defined::Defined for TheGaussSumAt {}

/// `tau(chi)`, as a node: a sum of points weighted by a character.
#[maph(
    subject = crate::subject::NumberTheory,
    definition = r"\tau(\chi) = \sum_{a \bmod q} \chi(a)\,\zeta_q^{a}",
    definition_typst = "tau(chi) = sum_(a mod q) chi(a) zeta_q^a"
)]
pub const fn the_gauss_sum() -> TheGaussSumAt {
    the_point_value();
    TheGaussSumAt(core::marker::PhantomData)
}
