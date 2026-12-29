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

    /// `self^n`, by squaring: `log2(n)` multiplies rather than `n`.
    ///
    /// This is the operation the subgroup tests need and the crate did not have. `x^q = 1` decides membership in
    /// `mu_q`, and `x^m = 1` is what the pairing's cyclotomic subgroup would need -- except `m` is too wide to write,
    /// which [`TheSubgroupExponentDoesNotFit`] refuses by name.
    ///
    /// ```
    /// use maph::gauss::{Elem, Root};
    ///
    /// // every root of unity is one to the modulus, and a power of a root is a root
    /// assert!(Elem::<Root<5>>::root(2).power(5).same(&Elem::<Root<5>>::one()));
    /// assert!(Elem::<Root<5>>::root(2).power(3).same(&Elem::<Root<5>>::root(6)));
    /// ```
    pub const fn power(&self, mut exponent: usize) -> Self {
        let mut result = Self::one();
        // `*self` is not available: `Copy` on `Elem` is derived and therefore requires `F: Copy`, which
        // `CyclotomicField` does not promise. The coefficients are all this needs.
        // `*self` is not available: `Copy` on `Elem` is derived and therefore requires `F: Copy`, which
        // `CyclotomicField` does not promise. The coefficients are all this needs.
        let mut base = Self {
            coefficients: self.coefficients,
            field: core::marker::PhantomData,
        };
        while exponent > 0 {
            if exponent & 1 == 1 {
                result = result.multiply(&base);
            }
            base = base.multiply(&base);
            exponent >>= 1;
        }
        result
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

    /// The Galois automorphism `zeta` goes to `zeta^a`, which needs `a` coprime to the order.
    ///
    /// `a` not coprime is **refused rather than answered**: if `a` shares a factor with `q` then `zeta^a` is not a
    /// primitive `q`-th root, so it is a root of a different cyclotomic polynomial and the map does not respect
    /// `Phi_q`. There is nothing to compute and a wrong answer would look exactly like a right one.
    ///
    /// ```
    /// use maph::gauss::{Elem, Root};
    ///
    /// // sigma_2 fixes zeta + zeta^2 on the third roots, because 2 is its own inverse
    /// let zeta = Elem::<Root<3>>::root(1);
    /// let real = zeta.add(&Elem::<Root<3>>::root(2));
    /// assert!(real.galois(2).as_rational() == real.as_rational());
    /// ```
    ///
    /// ```compile_fail
    /// use maph::gauss::{Elem, Root};
    ///
    /// // 2 shares a factor with 4, so this is not a Galois action
    /// const NOT_AN_AUTOMORPHISM: Elem<Root<4>> = Elem::<Root<4>>::root(1).galois(2);
    /// ```
    pub const fn galois(&self, a: usize) -> Self {
        let reduced = a % F::ORDER;
        assert!(
            shares_no_factor(reduced, F::ORDER),
            "a Galois action needs an exponent coprime to the order"
        );
        let mut total = Self::zero();
        let mut index = 0usize;
        while index < F::DEGREE {
            let coefficient = self.coefficients[index];
            if coefficient != 0 {
                let image = (reduced * (index % F::ORDER)) % F::ORDER;
                let monomial = Self::root(image);
                total = total.add(&monomial.scale(coefficient));
            }
            index += 1;
        }
        total
    }

    /// The conjugate: `zeta` goes to `zeta^(-1)`. This **is** `galois(order - 1)`, and now it is written as that.
    pub const fn conjugate(&self) -> Self {
        self.galois(F::ORDER - 1)
    }

    /// Are two elements the same? `==` is not available in a `const fn`, so the coefficients are compared one by one.
    ///
    /// This lives here rather than beside a caller because one caller had grown its own copy, and a comparison that
    /// stops early or reads the wrong bound is a check that silently passes.
    pub const fn same(&self, other: &Self) -> bool {
        let mut index = 0usize;
        while index < F::DEGREE {
            if self.coefficients[index] != other.coefficients[index] {
                return false;
            }
            index += 1;
        }
        true
    }
}

/// The maximal real subfield `Z[zeta_q]^+`: the elements the conjugate fixes.
///
/// `sigma_{-1}` is `zeta -> zeta^(-1)`, so its fixed points are the elements that behave like reals. The wrapper
/// exists because two facts follow from `sigma_{-1}` being an automorphism, and neither is checkable at the point of
/// use:
///
/// - the product of two of these is one of these, so [`Real::multiply`] carries no assertion;
/// - the conjugate of one is itself, so `x * conj(x)` is `x^2` here and **not** a norm.
///
/// # The trap this type exists to name
///
/// [`Elem::squared_modulus`] is `x * conj(x)`, and that is the field norm only when the Galois group is `{1, -1}` --
/// `q = 3, 4, 6` and nothing else. At `q = 8` the group is `C2 x C2`, so `x * conj(x)` is an element of
/// `Z[zeta_8]^+` and not a whole number, which is why `squared_modulus` returns an `Option` at all. Reading that
/// `Option` as "the norm, when it happens to be rational" gives a unit test that is correct on the Gaussian integers
/// and wrong everywhere above them.
///
/// ```
/// use maph::gauss::{Elem, Real, Root};
///
/// // zeta + zeta^-1 is real; zeta is not
/// let sum = Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::root(4));
/// assert!(Real::<5>::admitted(&sum).is_some());
/// assert!(Real::<5>::admitted(&Elem::<Root<5>>::root(1)).is_none());
/// ```
pub struct Real<const Q: usize, const CEIL: usize = DEFAULT_CEIL> {
    value: Elem<Root<Q, CEIL>, CEIL>,
}

impl<const Q: usize, const CEIL: usize> Clone for Real<Q, CEIL> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const Q: usize, const CEIL: usize> Copy for Real<Q, CEIL> {}

impl<const Q: usize, const CEIL: usize> Real<Q, CEIL> {
    /// The element, if the conjugate fixes it.
    pub const fn admitted(value: &Elem<Root<Q, CEIL>, CEIL>) -> Option<Self> {
        if value.same(&value.conjugate()) {
            Some(Self { value: *value })
        } else {
            None
        }
    }

    /// The element, which is real by construction.
    pub const fn value(&self) -> &Elem<Root<Q, CEIL>, CEIL> {
        &self.value
    }

    /// The product, with **no assertion**: the fixed points of an automorphism are closed under the product.
    pub const fn multiply(&self, other: &Self) -> Self {
        Self {
            value: self.value.multiply(&other.value),
        }
    }

    /// The conjugate, which is the element itself. This is the definition of the subfield, so it is a value and not
    /// a check.
    pub const fn conjugate(&self) -> Self {
        *self
    }

    /// Zero, which is real.
    pub const fn zero() -> Self {
        Self {
            value: Elem::<Root<Q, CEIL>, CEIL>::zero(),
        }
    }

    /// One, which is real.
    pub const fn one() -> Self {
        Self {
            value: Elem::<Root<Q, CEIL>, CEIL>::one(),
        }
    }

    /// An **integer**, as a real element: the fixed points contain the rationals.
    pub const fn integer(times: i64) -> Self {
        Self {
            value: Elem::<Root<Q, CEIL>, CEIL>::one().scale(times),
        }
    }

    /// The sum, with **no assertion**: the fixed points of an automorphism are closed under addition.
    pub const fn add(&self, other: &Self) -> Self {
        Self {
            value: self.value.add(&other.value),
        }
    }

    /// The difference.
    pub const fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    /// The negative.
    pub const fn neg(&self) -> Self {
        Self {
            value: self.value.neg(),
        }
    }

    /// Times an integer.
    pub const fn scale(&self, times: i64) -> Self {
        Self {
            value: self.value.scale(times),
        }
    }
}

impl<F: CyclotomicField<CEIL>, const CEIL: usize> Elem<F, CEIL> {
    /// The **field norm**: the product of every conjugate, `N(x) = prod_{a in (Z/q)^x} sigma_a(x)`.
    ///
    /// This is the whole reason [`galois`](Self::galois) was worth writing. `squared_modulus` is `x * sigma_{-1}(x)`,
    /// which is the norm only when the Galois group has two elements; this is the norm, at every order, in
    /// `phi(q) - 1` multiplies.
    ///
    /// ```
    /// use maph::gauss::{Elem, Root};
    ///
    /// // a root of unity has norm one, and the integer two has norm 2^4 in the fifth roots
    /// assert_eq!(Elem::<Root<5>>::root(1).norm().as_rational(), Some(1));
    /// assert_eq!(Elem::<Root<5>>::one().scale(2).norm().as_rational(), Some(16));
    /// ```
    pub const fn norm(&self) -> Self {
        let mut total = Self::one();
        let mut a = 1usize;
        while a < F::ORDER {
            if shares_no_factor(a, F::ORDER) {
                total = total.multiply(&self.galois(a));
            }
            a += 1;
        }
        total
    }

    /// The inverse of a **unit**, from its norm: `x^(-1) = N(x) * prod_{a != 1} sigma_a(x)`.
    ///
    /// The identity is one line. `x * prod_{a != 1} sigma_a(x)` is `prod_a sigma_a(x)`, which is `N(x)`; when
    /// `N(x) = ±1` that product *is* the inverse, so no division is needed anywhere and the whole computation stays in
    /// the ring.
    ///
    /// A non-unit is **refused by name**, because there is no inverse to give.
    pub const fn inverse(&self) -> Self {
        let norm = match self.norm().as_rational() {
            Some(value) => value,
            None => panic!(
                "the norm was not a whole number, so this element is not in the field of fractions"
            ),
        };
        assert!(
            norm == 1 || norm == -1,
            "the norm is not one or minus one, so this element is not a unit"
        );
        let mut others = Self::one();
        let mut a = 1usize;
        while a < F::ORDER {
            if shares_no_factor(a, F::ORDER) && a % F::ORDER != 1 {
                others = others.multiply(&self.galois(a));
            }
            a += 1;
        }
        others.scale(norm)
    }
}

/// A **unit** of `Z[zeta_q]`: an element whose norm is one or minus one.
///
/// The wrapper exists for the same reason [`Real`] does, one level up. A unit's product is a unit and its inverse is a
/// unit, so [`Unit::multiply`] and [`Unit::inverse`] carry no assertion -- the membership test is the only way in, and
/// it is exact rather than heuristic: the norm of an algebraic integer is an integer, so `N(x) = ±1` is a decision
/// procedure and not a search.
///
/// ```
/// use maph::gauss::{Elem, Root, Unit};
///
/// // every root of unity is a unit; the integer two is not
/// assert!(Unit::<5>::admitted(&Elem::<Root<5>>::root(2)).is_some());
/// assert!(Unit::<5>::admitted(&Elem::<Root<5>>::one().scale(2)).is_none());
/// ```
pub struct Unit<const Q: usize, const CEIL: usize = DEFAULT_CEIL> {
    value: Elem<Root<Q, CEIL>, CEIL>,
}

impl<const Q: usize, const CEIL: usize> Clone for Unit<Q, CEIL> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const Q: usize, const CEIL: usize> Copy for Unit<Q, CEIL> {}

impl<const Q: usize, const CEIL: usize> Unit<Q, CEIL> {
    /// The element, if its norm is one or minus one.
    pub const fn admitted(value: &Elem<Root<Q, CEIL>, CEIL>) -> Option<Self> {
        // `Some(1) | Some(-1)` as a pattern needs `PartialEq` in a `const fn`, which is not stable yet; reading the
        // number out first is the same test without the trait.
        let norm = match value.norm().as_rational() {
            Some(norm) => norm,
            None => return None,
        };
        if norm == 1 || norm == -1 {
            Some(Self { value: *value })
        } else {
            None
        }
    }

    /// The element, which is a unit by construction.
    pub const fn value(&self) -> &Elem<Root<Q, CEIL>, CEIL> {
        &self.value
    }

    /// The product, with **no assertion**: the norm is multiplicative, so the product of two units is one.
    pub const fn multiply(&self, other: &Self) -> Self {
        Self {
            value: self.value.multiply(&other.value),
        }
    }

    /// The inverse, with **no assertion**: [`Elem::inverse`] is defined by the norm, and admission proved the norm is
    /// one or minus one.
    pub const fn inverse(&self) -> Self {
        Self {
            value: self.value.inverse(),
        }
    }
}

/// The unit group as a node: `Z[zeta_q]^x = { x : N(x) = ±1 }`.
#[maph(
    subject = crate::subject::NumberTheory,
    definition = r"\mathbb{Z}[\zeta_q]^{\times} = \{\, x : N(x) = \pm 1 \,\}",
    definition_typst = "ZZ[zeta_q]^times = { x : N(x) = plus minus 1 }"
)]
pub const fn the_unit_group() -> TheUnitGroupAt {
    TheUnitGroupAt(core::marker::PhantomData)
}

/// The step, known at compile time, as a node.
impl crate::defined::Defined for TheUnitGroupAt {}

/// The fixed points of one automorphism, as a node: `Z[zeta]^+ = { x : sigma_{-1}(x) = x }`.
#[maph(
    subject = crate::subject::NumberTheory,
    definition = r"\mathbb{Z}[\zeta_q]^{+} = \{\, x : \sigma_{-1}(x) = x \,\}",
    definition_typst = "ZZ[zeta_q]^+ = { x : sigma_(-1)(x) = x }"
)]
pub const fn the_real_subfield() -> TheRealSubfieldAt {
    TheRealSubfieldAt(core::marker::PhantomData)
}

/// The step, known at compile time, as a node.
impl crate::defined::Defined for TheRealSubfieldAt {}

/// `sigma_a(x y) = sigma_a(x) sigma_a(y)` **and** `sigma_a` is not the identity: both halves, because either alone is
/// satisfiable by something wrong.
///
/// A map that ignores `a` is multiplicative and useless; a map that moves `zeta` but does not respect the product is
/// the other failure. The claim checks both, on two Galois groups with different shapes: the fifth roots are a cyclic
/// group of order four, and the eighth roots are `C2 x C2`, where three involutions generate.
const fn galois_is_multiplicative<const Q: usize>(a: usize, x: &Elem<Root<Q>>, y: &Elem<Root<Q>>) {
    let product = x.multiply(y);
    assert!(
        product.galois(a).same(&x.galois(a).multiply(&y.galois(a))),
        "sigma_a did not commute with the product"
    );
}

/// `sigma_a(zeta) = zeta^a`, read off the element rather than trusted: the exponent really moves.
const fn galois_moves_the_root<const Q: usize>(a: usize) {
    let root = Elem::<Root<Q>>::root(1);
    assert!(
        root.galois(a).same(&Elem::<Root<Q>>::root(a)),
        "sigma_a did not send zeta to zeta to the a"
    );
    if a != 1 {
        assert!(
            !root.galois(a).same(&root),
            "sigma_a fixed zeta, so the exponent was ignored"
        );
    }
}

#[maph(subject = crate::subject::NumberTheory)]
fn the_galois_action_is_multiplicative_and_moves_the_root() {
    the_real_subfield();
    // C4: every exponent coprime to five
    let fifth_x = Elem::<Root<5>>::root(1)
        .add(&Elem::<Root<5>>::root(3))
        .scale(2);
    let fifth_y = Elem::<Root<5>>::root(2).add(&Elem::<Root<5>>::one());
    let mut a = 1usize;
    while a < 5 {
        galois_is_multiplicative::<5>(a, &fifth_x, &fifth_y);
        galois_moves_the_root::<5>(a);
        a += 1;
    }

    // C2 x C2: the eighth roots, where three involutions generate, so a cyclic sweep would miss the point
    let eighth_x = Elem::<Root<8>>::root(1).add(&Elem::<Root<8>>::root(5));
    let eighth_y = Elem::<Root<8>>::root(3).scale(-2);
    let coprime: [usize; 4] = [1, 3, 5, 7];
    let mut index = 0usize;
    while index < 4 {
        galois_is_multiplicative::<8>(coprime[index], &eighth_x, &eighth_y);
        galois_moves_the_root::<8>(coprime[index]);
        index += 1;
    }
}

/// The real subfield is closed under the product, which is what makes [`Real::multiply`] total.
#[maph(subject = crate::subject::NumberTheory)]
fn the_real_subfield_is_closed_under_the_product() {
    the_real_subfield();
    let fifth_x = Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::root(4));
    let fifth_y = Elem::<Root<5>>::root(2)
        .add(&Elem::<Root<5>>::root(3))
        .scale(3);
    let left = match Real::<5>::admitted(&fifth_x) {
        Some(value) => value,
        None => panic!("zeta + zeta^-1 was not real"),
    };
    let right = match Real::<5>::admitted(&fifth_y) {
        Some(value) => value,
        None => panic!("zeta^2 + zeta^3 was not real"),
    };
    let product = left.multiply(&right);
    assert!(
        product.value().same(&fifth_x.multiply(&fifth_y)),
        "the product of two real elements was not their product"
    );
    assert!(
        Real::<5>::admitted(product.value()).is_some(),
        "the real subfield was not closed under the product"
    );
    // and the refusal is real: a root of unity above the second is not in the subfield
    assert!(
        Real::<5>::admitted(&Elem::<Root<5>>::root(1)).is_none(),
        "admission let a non-real element through, so the closure above proves nothing"
    );
}

/// The conjugate is the **identity** on the real subfield, and so `squared_modulus` is a square there, not a norm.
///
/// This is the half of the trap that is cheap to state and expensive to remember. The other half -- that on a root of
/// unity the conjugate *is* the inverse -- is [`on_a_root_of_unity_the_conjugate_is_the_inverse`].
#[maph(subject = crate::subject::NumberTheory)]
fn the_conjugate_does_nothing_on_the_real_subfield() {
    the_real_subfield();
    let fifth = Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::root(4));
    let real = match Real::<5>::admitted(&fifth) {
        Some(value) => value,
        None => panic!("zeta + zeta^-1 was not real"),
    };
    assert!(
        real.conjugate().value().same(real.value()),
        "the conjugate moved a real element"
    );
    // and therefore `x * conj(x)` is `x^2`, which is why `squared_modulus` needs the `Option`
    assert!(
        real.value().squared_modulus().is_none(),
        "the square of a real element happened to be rational, so this case proves nothing"
    );
}

/// On a root of unity the conjugate **is** the inverse, which is the relation that makes `mu_q` a subgroup of units.
///
/// The real subfield fixes the conjugate; the roots of unity invert under it. The two statements are true of different
/// elements and the same automorphism, and conflating them is how `x * conj(x)` gets read as a norm.
#[maph(subject = crate::subject::NumberTheory)]
fn on_a_root_of_unity_the_conjugate_is_the_inverse() {
    the_real_subfield();
    let mut k = 0usize;
    while k < 5 {
        let root = Elem::<Root<5>>::root(k);
        assert!(
            root.multiply(&root.conjugate())
                .same(&Elem::<Root<5>>::one()),
            "a root of unity times its conjugate was not one"
        );
        k += 1;
    }
}

/// `x^(a + b) = x^a x^b`, and the exponent wraps at the order for a root of unity.
///
/// The homomorphism property is what makes `power` a decision procedure rather than a loop: `x^q = 1` separates the
/// `q` roots of unity from everything else, and this claim is what lets the tests below use it.
#[maph(subject = crate::subject::NumberTheory)]
fn the_powers_add_and_the_roots_of_unity_wrap() {
    let base = Elem::<Root<5>>::root(2).add(&Elem::<Root<5>>::one());
    let mut a = 0usize;
    while a < 4 {
        let mut b = 0usize;
        while b < 4 {
            assert!(
                base.power(a + b)
                    .same(&base.power(a).multiply(&base.power(b))),
                "the powers did not add"
            );
            b += 1;
        }
        a += 1;
    }
    // and at the order, the exponent wraps: `root(k)^n` is `root(k*n)`, which is `one` at a multiple of `q`
    let mut k = 0usize;
    while k < 5 {
        let root = Elem::<Root<5>>::root(k);
        assert!(
            root.power(5).same(&Elem::<Root<5>>::one()),
            "a root of unity to the modulus was not one"
        );
        assert!(
            root.power(3).same(&Elem::<Root<5>>::root(3 * k)),
            "a power of a root was not the root the exponent names"
        );
        k += 1;
    }
}

/// `x^q = 1` really does separate the roots of unity, which is the whole reason `power` exists.
///
/// A test that every root passes is half a test: the elements that are *not* roots of unity have to fail it, or the
/// predicate answers `true` for everything and `mu_q` membership means nothing. Both sides are checked here.
#[maph(subject = crate::subject::NumberTheory)]
fn the_modulus_power_separates_the_roots_of_unity() {
    let one = Elem::<Root<5>>::one();
    // every one of the five passes
    let mut k = 0usize;
    while k < 5 {
        assert!(
            Elem::<Root<5>>::root(k).power(5).same(&one),
            "a root of unity failed its own modulus test"
        );
        k += 1;
    }
    // and these do not: a real unit that is not a root, and an element with no reason to be one
    let golden = Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::root(4));
    assert!(
        !golden.power(5).same(&one),
        "zeta + zeta^-1 passed the test, so the test does not separate anything"
    );
    let shifted = Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::one());
    assert!(
        !shifted.power(5).same(&one),
        "1 + zeta passed the test, so the test does not separate anything"
    );
}

/// `sigma_a(tau(chi)) = chi(a) tau(chi)`: **the Gauss sum is an eigenvector of the Galois group**, with the character
/// as the eigenvalue.
///
/// This is the sentence `tau^2 = chi(-1) q` rests on. The Galois group permutes the `q`-th roots, and `tau` is a sum
/// of all of them, so the only way it can move is by a scalar -- and the scalar is `chi(a)`, because the permutation
/// `a` reindexes the sum through the character. Once this holds, every statement about `tau`'s size is a statement
/// about one eigenvalue and its square.
///
/// Written for every character, and instantiated by [`the_gauss_sum_is_an_eigenvector`] for the four the crate names.
pub const fn gauss_sum_is_an_eigenvector<
    D: crate::quadratic::Character<crate::quadratic::Quadratic>,
>() {
    let tau = Gauss::<D>::tau();
    let mut a = 1usize;
    while a < D::PERIOD {
        if shares_no_factor(a, D::PERIOD) {
            let eigenvalue = D::VALUES[a] as i64;
            assert!(
                tau.galois(a).same(&tau.scale(eigenvalue)),
                "sigma_a did not scale the Gauss sum by chi(a)"
            );
        }
        a += 1;
    }
}

/// The same four characters, and the eigenvalue relation read off each of them.
#[maph(subject = crate::subject::NumberTheory)]
fn the_gauss_sum_is_an_eigenvector() {
    the_real_subfield();
    gauss_sum_is_an_eigenvector::<Gmod<3>>();
    gauss_sum_is_an_eigenvector::<Gmod<4>>();
    gauss_sum_is_an_eigenvector::<Gmod<5>>();
    gauss_sum_is_an_eigenvector::<Gmod<8>>();
}

/// The action is a **group** action: `sigma_a(sigma_b(x)) = sigma_(a*b)(x)`, and `zeta` has `phi(q)` distinct images.
///
/// Composition failing means the `a` is not being reduced the way the ring needs. The second half has to be checked on
/// `zeta` and **not** on some other element: an arbitrary element is fixed by a subgroup -- that is exactly what
/// [`Real`] is -- so `x` is the wrong witness for faithfulness. `sigma_a(zeta) = zeta^a`, which is `zeta` only at
/// `a = 1`, so `zeta` is the element whose orbit has one point per automorphism.
#[maph(subject = crate::subject::NumberTheory)]
fn the_galois_action_composes_and_is_faithful() {
    the_real_subfield();
    let x = Elem::<Root<8>>::root(1)
        .add(&Elem::<Root<8>>::root(3))
        .scale(2);
    let generator = Elem::<Root<8>>::root(1);
    let mut distinct = 0usize;
    let mut a = 1usize;
    while a < 8 {
        if shares_no_factor(a, 8) {
            let mut b = 1usize;
            while b < 8 {
                if shares_no_factor(b, 8) {
                    assert!(
                        x.galois(b).galois(a).same(&x.galois((a * b) % 8)),
                        "the automorphisms did not compose"
                    );
                    // `zeta` moves to a new root for every exponent, so these images are `phi(8)` apart
                    assert!(
                        !generator.galois(a).same(&generator) || a == 1,
                        "a nontrivial exponent fixed zeta"
                    );
                    b += 1;
                }
                b += 1;
            }
            distinct += 1;
            a += 1;
        }
        a += 1;
    }
    assert!(
        distinct == totient(8),
        "the action's image is not the size of the unit group"
    );
}

/// The norm is a **whole number**, and it is multiplicative: `N(x y) = N(x) N(y)`.
///
/// The first half is why `Unit` can exist at all -- a norm that could be irrational would make `N(x) = ±1` a comparison
/// between algebraic numbers rather than integers. The second is why the product of two units is a unit without a
/// second check.
#[maph(subject = crate::subject::NumberTheory)]
fn the_norm_is_whole_and_multiplicative() {
    the_unit_group();
    let fifth_x = Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::root(3));
    let fifth_y = Elem::<Root<5>>::root(2)
        .add(&Elem::<Root<5>>::one())
        .scale(3);
    assert!(
        fifth_x.norm().as_rational().is_some() && fifth_y.norm().as_rational().is_some(),
        "a norm was not a whole number"
    );
    let left = match fifth_x.norm().as_rational() {
        Some(value) => value,
        None => panic!("the first norm was not whole"),
    };
    let right = match fifth_y.norm().as_rational() {
        Some(value) => value,
        None => panic!("the second norm was not whole"),
    };
    let product_norm = match fifth_x.multiply(&fifth_y).norm().as_rational() {
        Some(value) => value,
        None => panic!("the product's norm was not whole"),
    };
    assert!(
        product_norm == left * right,
        "the norm was not multiplicative"
    );
}

/// A unit times its inverse is one, which is the claim the whole `inverse` construction rests on.
///
/// If this passed trivially -- if `x * x^-1` were one because `x^-1` had been *defined* that way -- it would prove
/// nothing. It does not: `x^-1` is computed as `±prod_{a != 1} sigma_a(x)`, a product of conjugates with no division
/// in it, so the identity is a real identity about the Galois orbit.
#[maph(subject = crate::subject::NumberTheory)]
fn a_unit_times_its_inverse_is_one() {
    the_unit_group();
    let one = Elem::<Root<5>>::one();
    let candidates: [Elem<Root<5>>; 4] = [
        Elem::<Root<5>>::root(1),
        Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::one()),
        Elem::<Root<5>>::root(1).add(&Elem::<Root<5>>::root(4)),
        Elem::<Root<5>>::root(1)
            .add(&Elem::<Root<5>>::root(2))
            .add(&Elem::<Root<5>>::one()),
    ];
    let mut index = 0usize;
    while index < candidates.len() {
        let unit = match Unit::<5>::admitted(&candidates[index]) {
            Some(value) => value,
            None => panic!("a candidate was not a unit, so the list is wrong"),
        };
        assert!(
            unit.value().multiply(unit.inverse().value()).same(&one),
            "a unit times its computed inverse was not one"
        );
        index += 1;
    }
    // and the refusal is real: an integer above one is not a unit in the fifth roots
    assert!(
        Unit::<5>::admitted(&Elem::<Root<5>>::one().scale(2)).is_none(),
        "two was admitted as a unit"
    );
}

/// The **3-4-1 inequality**, as an identity in `Z[zeta]^+` rather than a coefficient list.
///
/// Put `s = zeta + zeta^(-1)`, which is `2 cos(theta)`. Then two facts, both checked in the ring:
///
/// ```text
///   cos 2 theta as a ring element   zeta^2 + zeta^-2  =  s^2 - 2      the double angle, derived
///   the square                       (s + 2)^2        =  6 + 4s + (s^2 - 2)
/// ```
///
/// Substituting `s = 2c` in the second gives `4c^2 + 8c + 4 = 4(c + 1)^2`, so `3 + 4c + cos 2 theta = 2(c + 1)^2`.
/// That is the polynomial [`crate::region::IsASquare`] compares, and until this claim existed the step from `cos 2
/// theta` to `2c^2 - 1` was an expansion written in a comment with nothing checking it.
///
/// The point of doing it here is that the non-negativity is now **the triviality that a square is a square**: no
/// ordering on the reals, no bracket, no absolute value. Positivity is what excludes zeros from the horn, and
/// positivity now has a type.
///
/// Generic over the order, so it is one identity instantiated at each `q` rather than four expansions.
pub const fn three_four_one_holds_in<const Q: usize>() {
    let zeta = Elem::<Root<Q>>::root(1);
    let s_element = zeta.add(&zeta.conjugate());
    let twice_angle = zeta.power(2).add(&zeta.power(2).conjugate());
    let s = match Real::<Q>::admitted(&s_element) {
        Some(value) => value,
        None => panic!("zeta + zeta^-1 was not real"),
    };
    let t = match Real::<Q>::admitted(&twice_angle) {
        Some(value) => value,
        None => panic!("zeta^2 + zeta^-2 was not real"),
    };

    // the double angle, derived: `zeta^2 + zeta^-2` is `s^2 - 2`, not an expansion written down by hand
    let double_angle = s.multiply(&s).sub(&Real::<Q>::integer(2));
    assert!(
        t.value().same(double_angle.value()),
        "cos 2 theta was not s squared minus two, so the double angle is wrong"
    );

    // and the square: `(s + 2)^2 = 6 + 4s + (s^2 - 2)`
    let shifted = s.add(&Real::<Q>::integer(2));
    let square = shifted.multiply(&shifted);
    let expanded = Real::<Q>::integer(6).add(&s.scale(4)).add(&t);
    assert!(
        square.value().same(expanded.value()),
        "the trigonometric polynomial was not a square in the real subfield"
    );

    // and the RHS is `2 (3 + 4 cos + cos 2 theta)`, which is positive for the only reason a square is
    assert!(
        square.value().norm().as_rational().is_some(),
        "the square's norm was not whole, so it is not an algebraic integer here"
    );
}

/// The same identity at the four orders the crate names.
#[maph(subject = crate::subject::NumberTheory)]
fn the_three_four_one_is_a_square_in_the_real_subfield() {
    the_real_subfield();
    three_four_one_holds_in::<3>();
    three_four_one_holds_in::<4>();
    three_four_one_holds_in::<5>();
    three_four_one_holds_in::<8>();
}

/// The length of the walk `1 -> a -> a^2 -> ...` modulo `q`, or `None` if it never returns to one.
const fn orbit_length(q: usize, a: usize) -> Option<usize> {
    let mut steps = 1usize;
    let mut k = a % q;
    while k != 1 {
        if steps > q {
            return None;
        }
        k = (a * k) % q;
        steps += 1;
    }
    Some(steps)
}

/// Three conditions, and only the first is why [`Elem::galois`] refuses.
///
/// The first version of this claim said a coprime `a` walks **every** vertex of the `q`-gon, and the build refused
/// it: `sigma_a` walks the *powers of `a`*, so the orbit has `ord_q(a)` elements, and that divides `phi(q)` rather
/// than being `q`. So there are three facts and conflating them is the error:
///
/// - **coprime is what closes the loop.** Sharing a factor makes the walk fall into a fixed point or into zero and
///   never return to one, which is why `galois` refuses it rather than drawing a smaller figure.
/// - **the orbit length divides `phi(q)`.** It is the multiplicative order.
/// - **every primitive root is visited only when `a` is a primitive root**, which is a different and stronger
///   condition -- `a = 4` on the fifth roots closes after two steps and is still a valid automorphism.
#[maph(subject = crate::subject::NumberTheory)]
fn the_star_closes_exactly_when_the_exponent_is_coprime() {
    let mut q = 3usize;
    while q <= 9 {
        let mut a = 1usize;
        while a < q {
            let orbit = orbit_length(q, a);
            if shares_no_factor(a, q) {
                let length = match orbit {
                    Some(length) => length,
                    None => {
                        panic!("a coprime exponent never returned to one, so the walk never closes")
                    }
                };
                assert!(
                    totient(q) % length == 0,
                    "the orbit length did not divide phi(q), so it is not a multiplicative order"
                );
            } else {
                assert!(
                    orbit.is_none(),
                    "an exponent sharing a factor returned to one, so the refusal is wrong"
                );
            }
            a += 1;
        }
        q += 1;
    }

    // and the third condition is strictly stronger than the first: both of these are units on the fifth roots,
    // and only one of them visits every primitive root
    let two = match orbit_length(5, 2) {
        Some(length) => length,
        None => panic!("two never returned to one modulo five"),
    };
    let four = match orbit_length(5, 4) {
        Some(length) => length,
        None => panic!("four never returned to one modulo five"),
    };
    assert!(two == 4, "two was not a primitive root modulo five");
    assert!(four == 2, "four did not close after two steps");
}

/// The bits a pairing's subgroup exponent needs: `Phi_k(p)` is about `p^(k-1)`, so `(k - 1) * bits(p)`.
const fn subgroup_exponent_bits(k: usize, prime_bits: usize) -> usize {
    (k - 1) * prime_bits
}
/// The subgroup `{ x : x^m = 1 }` for a pairing's `m` is **refused, by name**, because `m` does not fit a `usize`.
///
/// The pairing literature works in the cyclotomic subgroup `G_{Phi_k(p)}` of `F_(p^k)^*`. The membership test is
/// `x^m = 1` with `m = Phi_k(p)`, and for a sixth-degree extension over a 256-bit prime that is a 512-bit exponent.
/// No `const` parameter can hold it, so `x^m` cannot be written, so the subgroup cannot be stated here.
///
/// This is the same door `HurwitzBoundsDivisionNotDimension` closes at sixteen dimensions: not "unbuilt", but "cannot
/// exist in a type this crate can write". The budget is a **parameter**, so the boundary is checked rather than
/// asserted.
///
/// ```
/// use maph::gauss::TheSubgroupExponentDoesNotFit;
///
/// // a 32-bit exponent is a `usize`, so this is a subgroup this crate can name
/// let _ = TheSubgroupExponentDoesNotFit::<32>::witness();
/// ```
///
/// ```compile_fail
/// use maph::gauss::TheSubgroupExponentDoesNotFit;
///
/// // sixth degree over a 256-bit prime: the exponent is wider than the machine word
/// const TOO_WIDE: TheSubgroupExponentDoesNotFit<512> =
///     TheSubgroupExponentDoesNotFit::<512>::witness();
/// ```
#[maph(subject = crate::subject::NumberTheory)]
pub struct TheSubgroupExponentDoesNotFit<const BITS: usize>;

impl<const BITS: usize> TheSubgroupExponentDoesNotFit<BITS> {
    /// Hand over the subgroup, or refuse an exponent the machine word cannot hold.
    pub const fn witness() -> Self {
        assert!(
            BITS <= usize::BITS as usize,
            "the subgroup exponent does not fit in a usize, so `x^m = 1` cannot be stated"
        );
        Self
    }
}

/// The boundary, as arithmetic: a sixth-degree pairing exponent is wider than the word, and a fourth-degree one at
/// the same prime is not.
///
/// Both sides are computed, so a wrong [`subgroup_exponent_bits`] fails here rather than in a comment.
// A word-width claim: on a 32-bit target the sixth-degree exponent's
// refusal is structural (`TheSubgroupExponentDoesNotFit::<64>` above
// refuses the build itself), so the boundary statement is made on the
// 64-bit machine, where the word and the exponent are the same width.
#[cfg(target_pointer_width = "64")]
#[maph(subject = crate::subject::NumberTheory)]
fn the_pairing_exponent_is_wider_than_the_word() {
    let _ = TheSubgroupExponentDoesNotFit::<64>::witness();
    assert!(
        subgroup_exponent_bits(6, 256) > usize::BITS as usize,
        "a sixth-degree pairing exponent fit, which the refusal above says it cannot"
    );
    assert!(
        subgroup_exponent_bits(4, 16) <= usize::BITS as usize,
        "a fourth-degree exponent over a small prime did not fit, so the boundary is wrong"
    );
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

// The `Ring` impl lives here, not in `number`: the trait is `number`'s and the type is this module's, and an impl
// is allowed beside the type. In `number` it was a downward edge (a carrier importing a carrier's carrier), which
// is the one direction the layers gate refuses.
impl<F: CyclotomicField + Copy + PartialEq> crate::ring::Ring for Elem<F> {
    const ZERO: Self = Elem::<F>::zero();
    const ONE: Self = Elem::<F>::one();

    fn plus(self, other: Self) -> Self {
        self.add(&other)
    }

    /// `a - b`, spent as `a + (-b)`.
    fn minus(self, other: Self) -> Self {
        self.add(&other.neg())
    }

    fn times(self, other: Self) -> Self {
        self.multiply(&other)
    }

    fn is_zero(self) -> bool {
        self == Self::ZERO
    }
}

/// The claim that **a turn's squared modulus is one, in the ring**.
///
/// This is the claim I would have said the crate could not make, and it is already here in pieces:
/// [`Elem::squared_modulus`] is `x * conj(x)` as a whole number, [`Elem::norm`] is the field norm, and
/// [`Unit`] is the type whose defining property is that its norm is one or minus one.
///
/// For a turn it holds at every exponent: `zeta^k * conj(zeta^k) = 1`, an integer identity with no real numbers in it.
/// The conjugate is the inverse, and the modulus is what the product is — so `|e^(i theta)| = 1` **is** available for
/// a rational turn. What is not available is the step from "every rational turn" to "every real `theta`", and that is
/// the completeness gap, not a gap in the modulus.
///
/// # The two representations agree
///
/// The angle layer names the reflection of `K/N` as `(N - K)/N`; the ring layer conjugates `zeta^k` to `zeta^(N - k)`.
/// This claim checks they name the same exponent, so the modulus live in the ring and the angle live in the point are
/// two views of one object rather than two conventions that happen to look alike.
///
/// ```
/// use maph::gauss::ATurnSquaredModulusIsOne;
///
/// // a fifth turn, and every fifth root: the modulus squared is one
/// let _ = ATurnSquaredModulusIsOne::<5>::witness();
/// assert_eq!(ATurnSquaredModulusIsOne::<5>::squared_modulus_at(3), Some(1));
/// ```
///
/// ```compile_fail
/// use maph::gauss::ATurnSquaredModulusIsOne;
/// // a turn divided into no parts names no root
/// const NONE: ATurnSquaredModulusIsOne<0> = ATurnSquaredModulusIsOne::<0>::witness();
/// ```
#[maph(subject = crate::subject::Algebra)]
pub struct ATurnSquaredModulusIsOne<const N: usize>;

impl<const N: usize> ATurnSquaredModulusIsOne<N> {
    /// The squared modulus of the `k`th root: `x * conj(x)`, as a whole number when it is one.
    pub const fn squared_modulus_at(k: usize) -> Option<i64> {
        Elem::<Root<N>>::root(k).squared_modulus()
    }

    /// The exponent the ring's conjugation sends `k` to.
    pub const fn reflected_exponent(k: usize) -> usize {
        (N - k % N) % N
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(N >= 1, "a turn needs at least one division");
        let mut k = 0usize;
        while k < N {
            // the modulus squared is one, exactly
            match Self::squared_modulus_at(k) {
                Some(value) => assert!(
                    value == 1,
                    "a root of unity had a squared modulus other than one"
                ),
                None => panic!("the squared modulus of a root of unity was not a whole number"),
            }
            // the conjugate is the inverse: zeta^k * zeta^(N-k) = 1
            let product = Elem::<Root<N>>::root(k)
                .multiply(&Elem::<Root<N>>::root(Self::reflected_exponent(k)));
            match product.as_rational() {
                Some(value) => assert!(
                    value == 1,
                    "a root times its conjugate was not one, so the conjugate is not the inverse"
                ),
                None => panic!("a root times its conjugate left the rationals"),
            }
            // and the angle layer names the same reflection
            let (reflect_numerator, _) = crate::symbol::reflect_point(N, k);
            assert!(
                reflect_numerator % N == Self::reflected_exponent(k),
                "the angle layer and the ring layer named different reflections"
            );
            k += 1;
        }
        Self
    }
}
