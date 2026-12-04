//! Poisson summation, exactly -- and it is two statements about one picture.
//!
//! # The identity, in one line
//!
//! ```text
//!   the sum over the lattice   =   the sum over the dual lattice
//! ```
//!
//! Written that way it looks like a theorem about integrals. It is a theorem about **duality**, and the finite
//! version needs no integral at all, because on `Z/8` the dual lattice is just the other seven frequencies.
//!
//! # The two faces
//!
//! Repeating a block and sampling a spectrum are the same operation seen from opposite ends:
//!
//! ```text
//!   periodise by 2   ->   the spectrum survives only at every second frequency, doubled, and is
//!                         exactly zero in between                                   (sampling)
//!   decimate by 2    ->   the spectrum is the sum of itself and its translate by 4    (aliasing)
//! ```
//!
//! [`ThePeriodisationSamplesTheSpectrum`] and [`DecimationAliasesTheSpectrum`] check one face each, in exact
//! arithmetic, with the factor of two carried rather than dropped. Either could be false -- a wrong power of
//! `zeta` in the transform would break both, and the second one breaks with a factor of two that is easy to
//! lose when the division is postponed.
//!
//! # Why this is a node and not a remark
//!
//! It is the engine of [`crate::explicit`]. The explicit formula says a sum over primes equals a sum over zeros,
//! and the reason the two sides can be the same quantity is that one index set is the **dual** of the other.
//! Without this node the explicit formula is a sentence about a contour; with it, the contour is decoration.
//!
//! ```
//! use proofcarry::poisson::{ThePeriodisationSamplesTheSpectrum, DecimationAliasesTheSpectrum};
//!
//! let _ = ThePeriodisationSamplesTheSpectrum::witness();
//! let _ = DecimationAliasesTheSpectrum::witness();
//! ```

use crate::gauss::{CyclotomicField, Elem, Zeta4, Zeta8};
use crate::unitary::dft;

/// A block of four, ready to be repeated.
pub const BLOCKS: [[i64; 4]; 5] = [
    [1, 1, 1, 1],
    [1, 0, 0, 0],
    [1, 2, -1, 3],
    [0, 1, 0, -1],
    [2, -3, 2, 5],
];

/// Sequences of eight, for the decimation direction.
pub const SEQUENCES: [[i64; 8]; 5] = [
    [1, 1, 1, 1, 1, 1, 1, 1],
    [1, 0, 0, 0, 0, 0, 0, 0],
    [1, 2, -1, 3, 4, -2, 0, 5],
    [0, 1, 0, -1, 0, 1, 0, -1],
    [3, 1, 4, 1, 5, 9, 2, 6],
];

/// Repeat a block of four to fill eight.
///
/// ```
/// use proofcarry::poisson::periodise;
///
/// assert_eq!(periodise([1, 2, 3, 4]), [1, 2, 3, 4, 1, 2, 3, 4]);
/// ```
pub const fn periodise(block: [i64; 4]) -> [i64; 8] {
    let mut out = [0i64; 8];
    let mut index = 0usize;
    while index < 8 {
        out[index] = block[index % 4];
        index += 1;
    }
    out
}

/// Take every second entry.
///
/// ```
/// use proofcarry::poisson::decimate;
///
/// assert_eq!(decimate([1, 9, 2, 9, 3, 9, 4, 9]), [1, 2, 3, 4]);
/// ```
pub const fn decimate(values: [i64; 8]) -> [i64; 4] {
    let mut out = [0i64; 4];
    let mut index = 0usize;
    while index < 4 {
        out[index] = values[index * 2];
        index += 1;
    }
    out
}

/// Read a fourth root of unity as an eighth one: `zeta_4 = zeta_8^2`, so the basis embeds on the even powers.
///
/// ```
/// use proofcarry::poisson::{embed, Elem4, Elem8};
///
/// // one becomes one
/// let one = embed(Elem4::one());
/// assert_eq!(one.coefficient(0), 1);
/// assert_eq!(one.coefficient(2), 0);
/// ```
pub const fn embed(value: Elem<Zeta4>) -> Elem<Zeta8> {
    let real = Elem::<Zeta8>::one().scale(value.coefficient(0));
    let imaginary = Elem::<Zeta8>::root(2).scale(value.coefficient(1));
    real.add(&imaginary)
}

/// A fourth root of unity, for the doctest above.
pub type Elem4 = Elem<Zeta4>;

/// An eighth root of unity, for the doctest above.
pub type Elem8 = Elem<Zeta8>;

/// Whether two eighth-root elements agree coefficient by coefficient.
const fn equal8(left: &Elem<Zeta8>, right: &Elem<Zeta8>) -> bool {
    let mut index = 0usize;
    while index < <Zeta8 as CyclotomicField>::DEGREE {
        if left.coefficient(index) != right.coefficient(index) {
            return false;
        }
        index += 1;
    }
    true
}

/// Repeating a block samples its spectrum, and everything between the samples vanishes.
///
/// ```
/// use proofcarry::poisson::ThePeriodisationSamplesTheSpectrum;
///
/// let _ = ThePeriodisationSamplesTheSpectrum::witness();
/// ```
pub struct ThePeriodisationSamplesTheSpectrum;

impl ThePeriodisationSamplesTheSpectrum {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        while which < BLOCKS.len() {
            let block = BLOCKS[which];
            let repeated = periodise(block);
            let long = dft::<Zeta8, 8>(repeated);
            let short = dft::<Zeta4, 4>(block);
            let mut m = 0usize;
            while m < 4 {
                // the surviving frequency is twice the block's own
                let twice = embed(short[m]).scale(2);
                assert!(
                    equal8(&long[m * 2], &twice),
                    "a surviving frequency was not twice the block's"
                );
                // and the frequency between it is gone, exactly
                assert!(
                    equal8(&long[m * 2 + 1], &Elem::<Zeta8>::zero()),
                    "a frequency between the samples did not vanish"
                );
                m += 1;
            }
            which += 1;
        }
        // and the blocks are not all zero, so nothing above is vacuous
        let mut live = 0usize;
        let mut index = 0usize;
        while index < BLOCKS.len() {
            let mut entry = 0usize;
            while entry < 4 {
                if BLOCKS[index][entry] != 0 {
                    live += 1;
                }
                entry += 1;
            }
            index += 1;
        }
        assert!(live > 0, "every block was zero");
        Self
    }
}

/// Sampling a sequence folds its spectrum: the sum of itself and its translate by half the length.
///
/// ```
/// use proofcarry::poisson::DecimationAliasesTheSpectrum;
///
/// let _ = DecimationAliasesTheSpectrum::witness();
/// ```
pub struct DecimationAliasesTheSpectrum;

impl DecimationAliasesTheSpectrum {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut folded = 0usize;
        while which < SEQUENCES.len() {
            let values = SEQUENCES[which];
            let long = dft::<Zeta8, 8>(values);
            let short = dft::<Zeta4, 4>(decimate(values));
            let mut k = 0usize;
            while k < 4 {
                // twice the decimated spectrum is the pair of translates, summed
                let twice = embed(short[k]).scale(2);
                let pair = long[k].add(&long[k + 4]);
                assert!(
                    equal8(&twice, &pair),
                    "the decimated spectrum was not the sum of the two translates"
                );
                folded += 1;
                k += 1;
            }
            which += 1;
        }
        assert!(folded > 0, "nothing was folded");
        Self
    }
}

impl Copy for ThePeriodisationSamplesTheSpectrum {}
impl Clone for ThePeriodisationSamplesTheSpectrum {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ThePeriodisationSamplesTheSpectrum {}
impl crate::claims::Claim for ThePeriodisationSamplesTheSpectrum {}

impl Copy for DecimationAliasesTheSpectrum {}
impl Clone for DecimationAliasesTheSpectrum {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for DecimationAliasesTheSpectrum {}
impl crate::claims::Claim for DecimationAliasesTheSpectrum {}
