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
//! use maph::spectrum::{dft, ParsevalForBits};
//! use maph::gauss::Root;
//!
//! let _ = ParsevalForBits::<Root<4>, 0b1011, 4>::witness();
//! let spectrum = dft::<Root<4>>(0b1011, 4);
//! // the zeroth coefficient is the number of set bits
//! assert_eq!(spectrum[0].as_rational(), Some(3));
//! ```

use crate::gauss::{CyclotomicField, Elem};
use maph_macros::maph;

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
/// use maph::spectrum::ParsevalForBits;
/// use maph::gauss::{Root};
///
/// let _ = ParsevalForBits::<Root<4>, 0b1011, 4>::witness();
/// let _ = ParsevalForBits::<Root<5>, 0b10101, 5>::witness();
/// let _ = ParsevalForBits::<Root<8>, 0b1100_1100, 8>::witness();
/// ```
#[maph(subject = crate::subject::Algebra)]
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
}

// The claim that **one bit at position `m` contributes exactly a monomial** at each frequency.
//
// ```
// use maph::spectrum::{dft, TheFrequencyIsAMonomial};
// use maph::gauss::Root;
//
// let _ = TheFrequencyIsAMonomial::witness();
// // bit 1 alone over four points: the frequencies are 1, i, -1, -i, in that order
// let single = dft::<Root<4>>(0b0010, 4);
// assert_eq!(single[0].as_rational(), Some(1));
// assert_eq!(single[1].coefficient(1), 1); // i
// ```
#[maph]
fn the_frequency_is_a_monomial() {
    use crate::gauss::Root;
    let single = dft::<Root<4>>(0b0010, 4);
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
}
/// The order-finding step of Shor's algorithm, as arithmetic on a bit mask.
///
/// Reduce `a^m mod N` and mark the positions where the result is one. Those positions are exactly the multiples of the
/// **order** `r` of `a`, so the mask is an impulse train of period `r` -- and its spectrum is supported exactly on the
/// multiples of `N/r`:
///
/// ```text
///   mask      bit m set  iff  r divides m
///   X(k)      N/r   when k is a multiple of N/r
///             0     otherwise
/// ```
///
/// That is the whole reason a quantum computer factors: measure a frequency `k`, and `k/N` is a close rational
/// approximation to `j/r`, so the denominator of its continued fraction is the order. Everything after that is
/// gcd and division, which this crate already has in `binary` and `gcd`.
///
/// Checked exactly in `Z[zeta_N]` at the sizes an eight-point field cannot reach -- `N = 4` and `N = 6`; the `N = 8`
/// case with a coset offset lives in `examples/shors_algorithm` as `the_transform_of_a_comb_is_a_comb`, which also
/// compares the direct sum against the closed form. Nothing here is a float, a sample, or a probability. What is *not* checked, and cannot be here, is the physics -- the superposition and the measurement are
/// why a frequency can be read out at all, and this claim starts after that.
///
/// ```
/// use maph::spectrum::the_order_lands_on_the_multiples;
/// use maph::gauss::Root;
///
/// // period two modulo four: the spectrum sits on the even frequencies, valued two
/// const _: () = {
///     assert!(the_order_lands_on_the_multiples::<Root<4>, 4, 2>());
/// };
/// ```
#[maph(subject = crate::subject::Algebra)]
const fn shor_s_order_finding_step() {
    assert!(
        the_order_lands_on_the_multiples::<crate::gauss::Root<4>, 4, 2>(),
        "period two modulo four did not land on the multiples of two"
    );
    assert!(
        the_order_lands_on_the_multiples::<crate::gauss::Root<6>, 6, 2>(),
        "period two modulo six did not land on the multiples of three"
    );
    assert!(
        the_order_lands_on_the_multiples::<crate::gauss::Root<6>, 6, 3>(),
        "period three modulo six did not land on the multiples of two"
    );
    // `Q = 8` with an offset is `examples/shors_algorithm`'s `the_transform_of_a_comb_is_a_comb`, which is the better
    // check there -- it compares the direct sum against the closed form and carries a non-coset control. This claim
    // keeps only what that one cannot say: the two sizes that do not fit an eight-point field, and the reading below
    // that would be wrong.
    // and the support is `N/r`, not `r`: the wrong reading is refused, which is what makes the claim about the
    // order rather than about any periodic mask
    assert!(
        !the_support_is_the_period::<crate::gauss::Root<6>, 6, 2>(),
        "the support was on the period as well, so the two readings are not distinguishable here"
    );
}

/// The mask whose set bits are the multiples of `PERIOD`, below `SIZE`.
pub const fn multiples_of<const PERIOD: usize, const SIZE: usize>() -> u64 {
    let mut mask = 0u64;
    let mut position = 0usize;
    while position < SIZE {
        if position % PERIOD == 0 {
            mask |= 1 << position;
        }
        position += 1;
    }
    mask
}

/// Is the spectrum of an impulse train of period `PERIOD` supported exactly on the multiples of `SIZE / PERIOD`, with
/// the value `SIZE / PERIOD` there and zero elsewhere?
pub const fn the_order_lands_on_the_multiples<
    F: CyclotomicField + Copy,
    const SIZE: usize,
    const PERIOD: usize,
>() -> bool {
    let mask = multiples_of::<PERIOD, SIZE>();
    let spectrum = dft::<F>(mask, SIZE);
    let quotient = SIZE / PERIOD;
    let value = quotient as i64;
    let mut frequency = 0usize;
    while frequency < SIZE {
        let expected = if frequency % quotient == 0 { value } else { 0 };
        match spectrum[frequency].as_rational() {
            Some(actual) => {
                if actual != expected {
                    return false;
                }
            }
            // a coefficient of `Z[zeta_N]` that is not an integer cannot be the support this claims
            None => return false,
        }
        frequency += 1;
    }
    true
}

/// The plausible misreading: that the spectrum is supported on the multiples of the **period** rather than of
/// `SIZE / PERIOD`. It is false, and saying so is what makes the claim above about the order rather than about any
/// periodic mask.
pub const fn the_support_is_the_period<
    F: CyclotomicField + Copy,
    const SIZE: usize,
    const PERIOD: usize,
>() -> bool {
    let mask = multiples_of::<PERIOD, SIZE>();
    let spectrum = dft::<F>(mask, SIZE);
    let value = (SIZE / PERIOD) as i64;
    let mut frequency = 0usize;
    while frequency < SIZE {
        let expected = if frequency % PERIOD == 0 { value } else { 0 };
        // `Option` equality is not const, so the comparison is a match
        match spectrum[frequency].as_rational() {
            Some(actual) => {
                if actual != expected {
                    return false;
                }
            }
            None => return false,
        }
        frequency += 1;
    }
    true
}
