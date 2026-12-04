//! The DFT of a **bit sequence**, exactly, in the cyclotomic integers.
//!
//! # A bit sequence has a spectrum, and it is arithmetic
//!
//! For a sequence of `N` bits, the transform is
//!
//! ```text
//!   X(k)  =  sum over set bits m of   zeta_N^(m k)          zeta_N = e^(2 pi i / N)
//! ```
//!
//! so **the contribution of one bit at position `m` to frequency `k` is a monomial in `zeta_N`** --
//! exactly the `(coefficient, exponent)` pair of [`crate::monomial`], with the coefficient a bit and the
//! exponent `m k`. And the whole spectrum lies in `Z[zeta_N]`, which is the ring [`crate::gauss`] already
//! builds, so nothing here is a float or an approximation.
//!
//! # Parseval, for bits
//!
//! `sum |x(n)|^2 = (1/N) sum |X(k)|^2`, and for a bit sequence the left side is the **popcount**. So
//!
//! ```text
//!   N * popcount  =  sum over k of  X(k) * conjugate(X(k))
//! ```
//!
//! -- the number of set bits is the total energy of the spectrum, divided by the length. For `0b1011` over
//! four points the spectrum is `3, 1, -1, 1`, whose squared magnitudes sum to twelve, which is `4 * 3`.
//!
//! # And one special case is already proved
//!
//! When the bit sequence is a **character's table**, the DFT is a Gauss sum. `gauss::Gauss::tau()` computes
//! exactly this, and `gauss::SquaredModulusIsTheModulus` proves its squared modulus is the modulus -- so
//! this module's transform has one theorem already standing behind it.
//!
//! ```
//! use proofcarry::spectrum::{dft, ParsevalForBits};
//! use proofcarry::gauss::Zeta4;
//!
//! let _ = ParsevalForBits::<Zeta4, 0b1011, 4>::witness();
//! let spectrum = dft::<Zeta4>(0b1011, 4);
//! // the zeroth coefficient is the number of set bits
//! assert_eq!(spectrum[0].as_rational(), Some(3));
//! ```

use crate::gauss::{CyclotomicField, Elem};

/// The discrete Fourier transform of a bitmask, over `size` points, in `Z[zeta_size]`.
///
/// Bit `m` of the mask contributes `zeta_size^(m k)` to coefficient `k`, which is the whole of what
/// "a binary contribution from a particular frequency" means.
pub const fn dft<F: CyclotomicField + Copy>(mask: u64, size: usize) -> [Elem<F>; 8] {
    assert!(
        size >= 2 && size <= 8,
        "the buffer holds eight coefficients"
    );
    let mut out = [Elem::<F>::zero(); 8];
    let mut position = 0usize;
    while position < size {
        if (mask >> position) & 1 == 1 {
            let mut frequency = 0usize;
            while frequency < size {
                let exponent = (position * frequency) % size;
                let term = Elem::<F>::root(exponent);
                out[frequency] = out[frequency].add(&term);
                frequency += 1;
            }
        }
        position += 1;
    }
    out
}

/// How many bits of the mask are set, within `size` positions.
pub const fn popcount(mask: u64, size: usize) -> u64 {
    let mut count = 0u64;
    let mut position = 0usize;
    while position < size {
        count += (mask >> position) & 1;
        position += 1;
    }
    count
}

/// The claim that **Parseval holds for a bit sequence**: `N * popcount = sum |X(k)|^2`, exactly.
///
/// ```
/// use proofcarry::spectrum::ParsevalForBits;
/// use proofcarry::gauss::{Zeta4, Zeta5, Zeta8};
///
/// let _ = ParsevalForBits::<Zeta4, 0b1011, 4>::witness();
/// let _ = ParsevalForBits::<Zeta5, 0b10101, 5>::witness();
/// let _ = ParsevalForBits::<Zeta8, 0b1100_1100, 8>::witness();
/// ```
pub struct ParsevalForBits<F: CyclotomicField + Copy, const MASK: u64, const SIZE: usize>(
    core::marker::PhantomData<F>,
);

impl<F: CyclotomicField + Copy, const MASK: u64, const SIZE: usize> ParsevalForBits<F, MASK, SIZE> {
    /// The total energy of the spectrum, as a whole number if it is one.
    pub const fn energy() -> Option<i64> {
        let spectrum = dft::<F>(MASK, SIZE);
        let mut total = Elem::<F>::zero();
        let mut frequency = 0usize;
        while frequency < 8 {
            total = total.add(&spectrum[frequency].multiply(&spectrum[frequency].conjugate()));
            frequency += 1;
        }
        total.as_rational()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let expected = SIZE as i64 * popcount(MASK, SIZE) as i64;
        match Self::energy() {
            Some(energy) => assert!(
                energy == expected,
                "the spectrum's energy was not N times the popcount"
            ),
            None => panic!("the energy was not a whole number, which Parseval forbids"),
        }
        // and the transform is not vacuous: the zeroth coefficient counts the set bits
        let spectrum = dft::<F>(MASK, SIZE);
        let zeroth = spectrum[0].as_rational();
        let counted = match zeroth {
            Some(value) => value,
            None => panic!("the zeroth coefficient was not a whole number"),
        };
        assert!(
            counted == popcount(MASK, SIZE) as i64,
            "the zeroth coefficient did not count the set bits"
        );
        Self(core::marker::PhantomData)
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the number of set bits is the total energy of the spectrum divided by the length"
    }
}

/// The claim that **one bit at position `m` contributes exactly a monomial** at each frequency.
///
/// ```
/// use proofcarry::spectrum::{dft, TheFrequencyIsAMonomial};
/// use proofcarry::gauss::Zeta4;
///
/// let _ = TheFrequencyIsAMonomial::witness();
/// // bit 1 alone over four points: the frequencies are 1, i, -1, -i, in that order
/// let single = dft::<Zeta4>(0b0010, 4);
/// assert_eq!(single[0].as_rational(), Some(1));
/// assert_eq!(single[1].coefficient(1), 1); // i
/// ```
pub struct TheFrequencyIsAMonomial;

impl TheFrequencyIsAMonomial {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        use crate::gauss::Zeta4;
        let single = dft::<Zeta4>(0b0010, 4);
        // frequency zero sees the bit as one
        let zero_frequency = match single[0].as_rational() {
            Some(value) => value,
            None => panic!("the zeroth frequency was not a whole number"),
        };
        assert!(
            zero_frequency == 1,
            "the zeroth frequency did not count the single bit"
        );
        // frequency one is i, frequency two is minus one, frequency three is minus i
        assert!(
            single[1].coefficient(0) == 0 && single[1].coefficient(1) == 1,
            "frequency one was not i"
        );
        let two_frequency = match single[2].as_rational() {
            Some(value) => value,
            None => panic!("the second frequency was not a whole number"),
        };
        assert!(two_frequency == -1, "frequency two was not minus one");
        assert!(
            single[3].coefficient(0) == 0 && single[3].coefficient(1) == -1,
            "frequency three was not minus i"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a single set bit contributes one monomial per frequency, and nothing else"
    }
}

impl<F: CyclotomicField + Copy, const MASK: u64, const SIZE: usize> Copy
    for ParsevalForBits<F, MASK, SIZE>
{
}
impl<F: CyclotomicField + Copy, const MASK: u64, const SIZE: usize> Clone
    for ParsevalForBits<F, MASK, SIZE>
{
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for TheFrequencyIsAMonomial {}
impl Clone for TheFrequencyIsAMonomial {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F: CyclotomicField + Copy, const MASK: u64, const SIZE: usize> crate::claims::sealed::Sealed
    for ParsevalForBits<F, MASK, SIZE>
{
}
impl<F: CyclotomicField + Copy, const MASK: u64, const SIZE: usize> crate::claims::Claim
    for ParsevalForBits<F, MASK, SIZE>
{
}
impl crate::claims::sealed::Sealed for TheFrequencyIsAMonomial {}
impl crate::claims::Claim for TheFrequencyIsAMonomial {}
