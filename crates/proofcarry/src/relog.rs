//! The real part of a logarithm is the log of a modulus -- and that is why it forgets the phase.
//!
//! # The one identity
//!
//! ```text
//!   Re log z   =   log |z|
//! ```
//!
//! Everything a proof does with `Re log` is one of two consequences of it. Written additively the identity says a
//! **sum of log-moduli is the log-modulus of a product**:
//!
//! ```text
//!   Re log a + Re log b   =   Re log (a b)
//! ```
//!
//! and written as a picture it says the level sets are **circles**: `Re log` knows a number's size and nothing
//! else about it.
//!
//! # Why it is exact
//!
//! No logarithm is ever taken. The multiplicative statement is checked as
//!
//! ```text
//!   |product of the a_k|^2   =   product of the |a_k|^2
//! ```
//!
//! because `log` is injective and squaring the modulus keeps everything an integer. Every quantity below is a
//! whole number.
//!
//! # What it is for
//!
//! [`crate::toolbox`] carries `re log` and `wobble S(T)` as separate tools, and this is why they are separate:
//! one is a **size** and the other is an **argument**. [`AUnitCarriesNoSize`] is the split in one line -- every
//! root of unity has modulus one, so a phase contributes nothing to `Re log`. A tool that reasons about how
//! large `zeta` is and a tool that reasons about how often it turns cannot be the same tool, and no bound on one
//! implies anything about the other.
//!
//! ```
//! use proofcarry::relog::{product_modulus, sum_of_moduli, Complex};
//!
//! // (3 + 4i) has modulus five, and so does (4 + 3i): the level sets are circles
//! let a = Complex::new(3, 4);
//! let b = Complex::new(4, 3);
//! assert_eq!(product_modulus(&[a, b]), sum_of_moduli(&[a, b]));
//! // and the product is 25i, whose modulus is 625 squared -- the same number
//! ```
//!
//! ```
//! use proofcarry::relog::TheRealPartOfALogIsTheLogOfAModulus;
//!
//! let _ = TheRealPartOfALogIsTheLogOfAModulus::witness();
//! ```

use crate::gauss::{CyclotomicField, Elem, Zeta8};
pub use crate::unitary::Complex;

/// `|product of the values|^2`, the left side of the multiplicative identity.
///
/// ```
/// use proofcarry::relog::{product_modulus, Complex};
///
/// // (1 + i)(1 - i) = 2, whose squared modulus is four
/// let pair = [Complex::new(1, 1), Complex::new(1, -1)];
/// assert_eq!(product_modulus(&pair), 4);
/// ```
pub const fn product_modulus(values: &[Complex]) -> i64 {
    let mut total = Complex::one();
    let mut index = 0usize;
    while index < values.len() {
        total = total.mul(&values[index]);
        index += 1;
    }
    total.norm_squared()
}

/// `product of the |values|^2`, the right side of the same identity.
///
/// ```
/// use proofcarry::relog::{sum_of_moduli, Complex};
///
/// let pair = [Complex::new(1, 1), Complex::new(1, -1)];
/// assert_eq!(sum_of_moduli(&pair), 4);
/// ```
pub const fn sum_of_moduli(values: &[Complex]) -> i64 {
    let mut total = 1i64;
    let mut index = 0usize;
    while index < values.len() {
        total *= values[index].norm_squared();
        index += 1;
    }
    total
}

/// Whether a value is a unit: its modulus squared is one.
///
/// ```
/// use proofcarry::relog::{is_a_unit, Complex};
///
/// assert!(is_a_unit(Complex::new(0, 1)));
/// assert!(!is_a_unit(Complex::new(1, 1)));
/// ```
pub const fn is_a_unit(value: Complex) -> bool {
    value.norm_squared() == 1
}

/// Turn a Gaussian integer by a root of unity and read its modulus back.
///
/// ```
/// use proofcarry::relog::{rotated_modulus, Complex};
///
/// // rotating by i preserves the modulus
/// assert_eq!(rotated_modulus(Complex::new(3, 4), Complex::new(0, 1)), 25);
/// ```
pub const fn rotated_modulus(value: Complex, turn: Complex) -> i64 {
    value.mul(&turn).norm_squared()
}

/// Values to multiply: none of them a unit, so the identity has something to say.
pub const FACTORS: [Complex; 4] = [
    Complex::new(3, 4),
    Complex::new(4, 3),
    Complex::new(1, 2),
    Complex::new(-2, 5),
];

/// A sum of log-moduli is the log-modulus of the product.
///
/// ```
/// use proofcarry::relog::TheRealPartOfALogIsTheLogOfAModulus;
///
/// let _ = TheRealPartOfALogIsTheLogOfAModulus::witness();
/// ```
pub struct TheRealPartOfALogIsTheLogOfAModulus;

impl TheRealPartOfALogIsTheLogOfAModulus {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // every prefix at once, by carrying both sides forward
        let mut running = Complex::one();
        let mut running_moduli = 1i64;
        let mut live = 0usize;
        let mut index = 0usize;
        while index < FACTORS.len() {
            running = running.mul(&FACTORS[index]);
            running_moduli *= FACTORS[index].norm_squared();
            assert!(
                running.norm_squared() == running_moduli,
                "the product's modulus disagreed with the product of the moduli"
            );
            if running_moduli > 1 {
                live += 1;
            }
            index += 1;
        }
        // every factor is a non-unit, so nothing above was multiplied by one
        assert!(live > 0, "no combination had a size at all");
        let mut index = 0usize;
        while index < FACTORS.len() {
            assert!(
                !is_a_unit(FACTORS[index]),
                "a factor was a unit, so the product proved nothing"
            );
            index += 1;
        }
        Self
    }
}

/// A unit carries no size, so a phase contributes nothing to the real part.
///
/// ```
/// use proofcarry::relog::AUnitCarriesNoSize;
///
/// let _ = AUnitCarriesNoSize::witness();
/// ```
pub struct AUnitCarriesNoSize;

impl AUnitCarriesNoSize {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the four Gaussian units
        let units = [
            Complex::new(1, 0),
            Complex::new(0, 1),
            Complex::new(-1, 0),
            Complex::new(0, -1),
        ];
        let mut which = 0usize;
        while which < units.len() {
            assert!(
                is_a_unit(units[which]),
                "a Gaussian unit did not have modulus one"
            );
            which += 1;
        }
        // and the eight eighth roots of unity, whose moduli have to come back as whole numbers
        let mut k = 0usize;
        while k < 8 {
            let root: Elem<Zeta8> = Elem::<Zeta8>::root(k);
            match root.squared_modulus() {
                Some(modulus) => assert!(
                    modulus == 1,
                    "an eighth root of unity did not have modulus one"
                ),
                None => panic!("an eighth root of unity had no whole squared modulus"),
            }
            k += 1;
        }
        // so turning a vector changes nothing about its size
        let mut index = 0usize;
        while index < FACTORS.len() {
            let plain = FACTORS[index].norm_squared();
            let mut turn = 0usize;
            while turn < units.len() {
                assert!(
                    rotated_modulus(FACTORS[index], units[turn]) == plain,
                    "a rotation changed a modulus, which would mean Re log saw the phase"
                );
                turn += 1;
            }
            index += 1;
        }
        Self
    }
}

/// `Re log` forgets the phase, and the level sets are circles with more than one point on them.
///
/// ```
/// use proofcarry::relog::TheModulusForgetsThePhase;
///
/// let _ = TheModulusForgetsThePhase::witness();
/// ```
pub struct TheModulusForgetsThePhase;

impl TheModulusForgetsThePhase {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        let mut shared = 0usize;
        while index < FACTORS.len() {
            let value = FACTORS[index];
            // conjugating and negating are not visible to a modulus
            assert!(
                value.norm_squared() == value.conjugate().norm_squared(),
                "conjugation changed a modulus"
            );
            assert!(
                value.norm_squared() == value.neg().norm_squared(),
                "negation changed a modulus"
            );
            // and a different point can share the modulus, so the map is not injective
            let swapped = Complex::new(value.im, value.re);
            if swapped.re != value.re || swapped.im != value.im {
                assert!(
                    swapped.norm_squared() == value.norm_squared(),
                    "swapping the parts changed the modulus"
                );
                shared += 1;
            }
            index += 1;
        }
        assert!(
            shared > 0,
            "no two points shared a modulus, so the map might have been injective"
        );
        Self
    }
}

impl Copy for TheRealPartOfALogIsTheLogOfAModulus {}
impl Clone for TheRealPartOfALogIsTheLogOfAModulus {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheRealPartOfALogIsTheLogOfAModulus {}
impl crate::claims::Claim for TheRealPartOfALogIsTheLogOfAModulus {}

impl Copy for AUnitCarriesNoSize {}
impl Clone for AUnitCarriesNoSize {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for AUnitCarriesNoSize {}
impl crate::claims::Claim for AUnitCarriesNoSize {}

impl Copy for TheModulusForgetsThePhase {}
impl Clone for TheModulusForgetsThePhase {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheModulusForgetsThePhase {}
impl crate::claims::Claim for TheModulusForgetsThePhase {}
