//! Gauss sums, proved: `tau(chi) * conjugate(tau(chi)) = q` for a primitive character modulo `q`.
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
//! use proofcarry::gauss::{Gauss, Gmod3, Gmod4, Gmod5, Gmod8, SquaredModulusIsTheModulus};
//!
//! let _ = SquaredModulusIsTheModulus::<Gmod4>::witness();
//! let _ = SquaredModulusIsTheModulus::<Gmod5>::witness();
//! // the character mod four has tau = 2i, so its squared modulus is four
//! assert_eq!(Gauss::<Gmod4>::show().squared_modulus(), 4);
//! assert_eq!(Gauss::<Gmod5>::show().squared_modulus(), 5);
//! ```
//!
//! And for a real character, the sharper square:
//!
//! ```
//! use proofcarry::gauss::{Gauss, Gmod3, Gmod5, SquareIsTheParityTimesTheModulus};
//!
//! let _ = SquareIsTheParityTimesTheModulus::<Gmod3>::witness();
//! // mod three: tau^2 = -3, because the character is odd
//! assert_eq!(Gauss::<Gmod3>::show().squared(), -3);
//! // mod five: tau^2 = +5, because it is even
//! assert_eq!(Gauss::<Gmod5>::show().squared(), 5);
//! ```

use crate::quadratic::{Chi3, Chi4, Chi5, Chi8};

/// A cyclotomic field: the order `q`, the degree `phi(q)`, and the cyclotomic polynomial.
pub trait CyclotomicField {
    /// The order: `zeta_q`.
    const ORDER: usize;
    /// The degree of the cyclotomic polynomial.
    const DEGREE: usize;
    /// The coefficients of `Phi_q`, lowest power first, `DEGREE + 1` of them.
    const PHI: [i64; 5];
}

/// The field of the third roots of unity: `zeta^2 + zeta + 1 = 0`.
#[derive(Clone, Copy)]
pub struct Zeta3;

impl CyclotomicField for Zeta3 {
    const ORDER: usize = 3;
    const DEGREE: usize = 2;
    const PHI: [i64; 5] = [1, 1, 1, 0, 0];
}

/// The field of the fourth roots of unity: `zeta^2 + 1 = 0`.
#[derive(Clone, Copy)]
pub struct Zeta4;

impl CyclotomicField for Zeta4 {
    const ORDER: usize = 4;
    const DEGREE: usize = 2;
    const PHI: [i64; 5] = [1, 0, 1, 0, 0];
}

/// The field of the fifth roots of unity: `zeta^4 + zeta^3 + zeta^2 + zeta + 1 = 0`.
#[derive(Clone, Copy)]
pub struct Zeta5;

impl CyclotomicField for Zeta5 {
    const ORDER: usize = 5;
    const DEGREE: usize = 4;
    const PHI: [i64; 5] = [1, 1, 1, 1, 1];
}

/// The field of the eighth roots of unity: `zeta^4 + 1 = 0`.
#[derive(Clone, Copy)]
pub struct Zeta8;

impl CyclotomicField for Zeta8 {
    const ORDER: usize = 8;
    const DEGREE: usize = 4;
    const PHI: [i64; 5] = [1, 0, 0, 0, 1];
}

/// An element of `Z[zeta_q]`: integer coefficients below `phi(q)`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Elem<F: CyclotomicField> {
    coefficients: [i64; 4],
    field: core::marker::PhantomData<F>,
}

impl<F: CyclotomicField> Elem<F> {
    /// Zero.
    pub const fn zero() -> Self {
        Self {
            coefficients: [0; 4],
            field: core::marker::PhantomData,
        }
    }

    /// One.
    pub const fn one() -> Self {
        let mut coefficients = [0i64; 4];
        coefficients[0] = 1;
        Self {
            coefficients,
            field: core::marker::PhantomData,
        }
    }

    /// The monomial `zeta^k`, reduced.
    pub const fn root(k: usize) -> Self {
        let exponent = k % F::ORDER;
        let mut coefficients = [0i64; 4];
        if exponent < F::DEGREE {
            coefficients[exponent] = 1;
            Self {
                coefficients,
                field: core::marker::PhantomData,
            }
        } else {
            // reduce x^exponent by the cyclotomic polynomial, one degree at a time
            // start from the monomial and work down
            let mut working = [0i64; 9];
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
        let mut coefficients = [0i64; 4];
        let mut index = 0usize;
        while index < 4 {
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
        let mut raw = [0i64; 9];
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
        let mut coefficients = [0i64; 4];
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

    /// The squared modulus, `z` times its conjugate -- a **whole number**, because a root of unity has
    /// length one and its conjugates are its inverses.
    ///
    /// `None` when the product is not rational, which for a cyclotomic integer should not happen; returning
    /// an `Option` rather than an `i64` keeps the function honest about what it has checked.
    ///
    /// ```
    /// use proofcarry::gauss::{Elem, Zeta8};
    ///
    /// // an eighth root of unity has length one, and two of them have length four
    /// assert_eq!(Elem::<Zeta8>::root(1).squared_modulus(), Some(1));
    /// let two = Elem::<Zeta8>::root(1).add(&Elem::<Zeta8>::root(1));
    /// assert_eq!(two.squared_modulus(), Some(4));
    /// ```
    pub const fn squared_modulus(&self) -> Option<i64> {
        self.multiply(&self.conjugate()).as_rational()
    }

    /// The negative.
    ///
    /// ```
    /// use proofcarry::gauss::{Elem, Zeta3};
    ///
    /// let sum = Elem::<Zeta3>::root(1).add(&Elem::<Zeta3>::root(1).neg());
    /// assert_eq!(sum.as_rational(), Some(0));
    /// ```
    pub const fn neg(&self) -> Self {
        let mut coefficients = [0i64; 4];
        let mut index = 0usize;
        while index < 4 {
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
    /// use proofcarry::gauss::{Elem, Zeta4};
    ///
    /// // three times an eighth of a turn, and minus three times it, add to nothing
    /// let three = Elem::<Zeta4>::root(1).scale(3);
    /// let back = Elem::<Zeta4>::root(1).scale(-3);
    /// assert_eq!(three.add(&back).as_rational(), Some(0));
    /// assert_eq!(Elem::<Zeta4>::root(1).scale(0).as_rational(), Some(0));
    /// ```
    pub const fn scale(&self, times: i64) -> Self {
        let magnitude = if times < 0 { -times } else { times };
        let mut total = Self::zero();
        let mut step = 0i64;
        while step < magnitude {
            total = total.add(self);
            step += 1;
        }
        if times < 0 { total.neg() } else { total }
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
                let scaled = Self {
                    coefficients: [
                        monomial.coefficients[0] * coefficient,
                        monomial.coefficients[1] * coefficient,
                        monomial.coefficients[2] * coefficient,
                        monomial.coefficients[3] * coefficient,
                    ],
                    field: core::marker::PhantomData,
                };
                total = total.add(&scaled);
            }
            index += 1;
        }
        total
    }
}

/// A character paired with the field its Gauss sum lives in.
pub trait GaussData {
    /// The modulus.
    const PERIOD: usize;
    /// The character's values over one period.
    const VALUES: [i8; 8];
    /// `chi(-1)`.
    const PARITY: i64;
    /// The field `zeta_q` lives in.
    type Field: CyclotomicField;
}

/// The character mod three, in `Z[zeta_3]`.
pub struct Gmod3;

impl GaussData for Gmod3 {
    const PERIOD: usize = 3;
    const VALUES: [i8; 8] = <Chi3 as crate::quadratic::QuadraticCharacter>::VALUES;
    const PARITY: i64 = -1;
    type Field = Zeta3;
}

/// The character mod four, in `Z[zeta_4]`.
pub struct Gmod4;

impl GaussData for Gmod4 {
    const PERIOD: usize = 4;
    const VALUES: [i8; 8] = <Chi4 as crate::quadratic::QuadraticCharacter>::VALUES;
    const PARITY: i64 = -1;
    type Field = Zeta4;
}

/// The character mod five, in `Z[zeta_5]`.
pub struct Gmod5;

impl GaussData for Gmod5 {
    const PERIOD: usize = 5;
    const VALUES: [i8; 8] = <Chi5 as crate::quadratic::QuadraticCharacter>::VALUES;
    const PARITY: i64 = 1;
    type Field = Zeta5;
}

/// The character mod eight, in `Z[zeta_8]`.
pub struct Gmod8;

impl GaussData for Gmod8 {
    const PERIOD: usize = 8;
    const VALUES: [i8; 8] = <Chi8 as crate::quadratic::QuadraticCharacter>::VALUES;
    const PARITY: i64 = 1;
    type Field = Zeta8;
}

/// The Gauss sum itself, computed in the cyclotomic integers.
pub struct Gauss<D: GaussData>(core::marker::PhantomData<D>);

impl<D: GaussData> Gauss<D> {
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
                let term = Elem {
                    coefficients: [
                        root.coefficient(0) * value,
                        root.coefficient(1) * value,
                        root.coefficient(2) * value,
                        root.coefficient(3) * value,
                    ],
                    field: core::marker::PhantomData,
                };
                total = total.add(&term);
            }
            a += 1;
        }
        total
    }

    /// `tau * conjugate(tau)`, which must be the whole number `q`.
    pub const fn squared_modulus(&self) -> i64 {
        let tau = Self::tau();
        let product = tau.multiply(&tau.conjugate());
        match product.as_rational() {
            Some(value) => value,
            None => -1_000_000,
        }
    }

    /// `tau^2`, which is a whole number only for a real character.
    pub const fn squared(&self) -> i64 {
        let tau = Self::tau();
        let product = tau.multiply(&tau);
        match product.as_rational() {
            Some(value) => value,
            None => -1_000_000,
        }
    }
}

impl<D: GaussData> Copy for Gauss<D> {}
impl<D: GaussData> Clone for Gauss<D> {
    fn clone(&self) -> Self {
        *self
    }
}

/// The claim that **the squared modulus of the Gauss sum is the modulus**, for a primitive character.
///
/// ```
/// use proofcarry::gauss::{Gmod3, Gmod4, Gmod5, Gmod8, SquaredModulusIsTheModulus};
///
/// let _ = SquaredModulusIsTheModulus::<Gmod3>::witness();
/// let _ = SquaredModulusIsTheModulus::<Gmod4>::witness();
/// let _ = SquaredModulusIsTheModulus::<Gmod5>::witness();
/// let _ = SquaredModulusIsTheModulus::<Gmod8>::witness();
/// ```
pub struct SquaredModulusIsTheModulus<D: GaussData>(core::marker::PhantomData<D>);

impl<D: GaussData> SquaredModulusIsTheModulus<D> {
    /// Hand over the identity, or refuse.
    pub const fn witness() -> Self {
        let gauss = Gauss::<D>(core::marker::PhantomData);
        assert!(
            gauss.squared_modulus() == D::PERIOD as i64,
            "the Gauss sum's squared modulus was not the modulus"
        );
        Self(core::marker::PhantomData)
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the squared modulus of a primitive Gauss sum is the modulus"
    }
}

/// The sharper form for a **real** character: `tau^2 = chi(-1) * q`.
///
/// ```
/// use proofcarry::gauss::{Gmod3, Gmod8, SquareIsTheParityTimesTheModulus};
///
/// let _ = SquareIsTheParityTimesTheModulus::<Gmod3>::witness();
/// let _ = SquareIsTheParityTimesTheModulus::<Gmod8>::witness();
/// ```
pub struct SquareIsTheParityTimesTheModulus<D: GaussData>(core::marker::PhantomData<D>);

impl<D: GaussData> SquareIsTheParityTimesTheModulus<D> {
    /// Hand over the identity, or refuse.
    pub const fn witness() -> Self {
        let gauss = Gauss::<D>(core::marker::PhantomData);
        let expected = D::PARITY * D::PERIOD as i64;
        assert!(
            gauss.squared() == expected,
            "tau squared was not the parity times the modulus"
        );
        Self(core::marker::PhantomData)
    }
}

impl<D: GaussData> Copy for SquaredModulusIsTheModulus<D> {}
impl<D: GaussData> Clone for SquaredModulusIsTheModulus<D> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<D: GaussData> Copy for SquareIsTheParityTimesTheModulus<D> {}
impl<D: GaussData> Clone for SquareIsTheParityTimesTheModulus<D> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D: GaussData> crate::claims::sealed::Sealed for SquaredModulusIsTheModulus<D> {}
impl<D: GaussData> crate::claims::Claim for SquaredModulusIsTheModulus<D> {}
impl<D: GaussData> crate::claims::sealed::Sealed for SquareIsTheParityTimesTheModulus<D> {}
impl<D: GaussData> crate::claims::Claim for SquareIsTheParityTimesTheModulus<D> {}
