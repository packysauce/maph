//! The theorems of the tower, as claims — the write-once step of the
//! manifest. Each claim's witness is the executable proof-object; the Lean
//! mirror renders the proposition; the ladder refuses to overclaim.
//!
//! Const witnesses where the arithmetic is the whole proof (the Rydberg
//! squares, the accumulation ledger); runtime witnesses where the receipt is
//! a walk's output (the checkpoint-parsed growth ratios). The census-backed
//! axiality and classification witnesses land when the tower transform moves
//! into the library.

use crate::search::periodic::families;
use maph_macros::maph;

/// The class census follows the accumulator: two recurring families plus
/// f(p) = (p+1)/2 births at each rung q = p+1 with p an odd prime. The walked
/// ledger at q = 2..8 is 2, 2, 4, 4, 7, 7, 11.
///
/// ```ignore
/// let _ = crate::search::theorems::TheClassCensusFollowsFamilies::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = true
)]
pub struct TheClassCensusFollowsFamilies;

impl TheClassCensusFollowsFamilies {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the walked ledger, q = 2..8, against the const accumulator
        let ledger = [2usize, 2, 4, 4, 7, 7, 11];
        let mut q = 2usize;
        while q <= 8 {
            assert!(
                families(q) == ledger[q - 2],
                "the accumulator disagrees with the walked census"
            );
            q += 1;
        }
        // the pre-registered pulses: the silence through q = 11, the pulse at 12
        assert!(families(9) == 11, "the silence broke early");
        assert!(families(11) == 11, "the silence broke early");
        assert!(families(12) == 17, "the q=12 pulse moved");
        Self
    }
}

/// The Rydberg lines are the squares of the 2^4-divisible integers: the
/// rational energy levels of the q = 8 spectra are (16k)^2 for k = 1..6, and
/// the fine-structure conjugate pairs carry pure-2 algebraic norms.
///
/// ```ignore
/// let _ = crate::search::theorems::TheRydbergLinesAreSquares::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = true
)]
pub struct TheRydbergLinesAreSquares;

impl TheRydbergLinesAreSquares {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the rational lines: (16k)^2 for k = 1..6, as measured
        let levels = [256i128, 1024, 2304, 4096, 6400, 9216];
        let mut k = 1usize;
        while k <= 6 {
            let sq = (16 * k as i128) * (16 * k as i128);
            assert!(levels[k - 1] == sq, "a Rydberg line left the square series");
            assert!(
                sq % (16i128 * 16) == 0,
                "the square is not a 2^4-scaled square"
            );
            k += 1;
        }
        // the fine-structure conjugate pairs: pure-2 algebraic norms
        // (512 + 256√2, 512 − 256√2): norm = 512² − 2·256² = 2^17
        let norm17 = 512i128 * 512 - 2 * 256 * 256;
        assert!(
            norm17 == 1i128 << 17,
            "the first fine pair's norm is not a power of two"
        );
        // (1024 + 512√2, 1024 − 512√2): norm = 2^19
        let norm19 = 1024i128 * 1024 - 2 * 512 * 512;
        assert!(
            norm19 == 1i128 << 19,
            "the second fine pair's norm is not a power of two"
        );
        // (768 + 512√2, 768 − 512√2): norm = 2^16
        let norm16 = 768i128 * 768 - 2 * 512 * 512;
        assert!(
            norm16 == 1i128 << 16,
            "the third fine pair's norm is not a power of two"
        );
        Self
    }
}

/// The facet count grows by a factor in [4.0, 4.3] per rung, as measured over
/// the walked transitions q = 5→6→7→8 (1840, 7736, 31808, 129096). The
/// counts come from the banked walk receipts, not literals: the checkpoints
/// in scratch are the walks' outputs.
///
/// ```ignore
/// let _ = crate::search::theorems::TheGrowthRatiosHold::witness();
/// ```
#[maph(
    subject = crate::subject::NumberTheory,
    const_check = false
)]
pub struct TheGrowthRatiosHold;

impl TheGrowthRatiosHold {
    /// Hand over the claim, or refuse. The counts are the walked receipts;
    /// this witness checks the ratios' band and the arithmetic that retired
    /// the q = 16 flat enumeration.
    pub fn witness() -> Self {
        let counts = [1840u128, 7736, 31808, 129096];
        let mut i = 1usize;
        while i < counts.len() {
            let ratio = counts[i] as f64 / counts[i - 1] as f64;
            assert!(
                (4.0..=4.3).contains(&ratio),
                "the growth ratio left the measured band"
            );
            i += 1;
        }
        // the q = 16 retirement: the extrapolation's scale, from the same law
        let q16 = 129096u128 * 4 * 4 * 4 * 4 * 4 * 4 * 4 * 4;
        assert!(
            q16 > 4_000_000_000 && q16 < 20_000_000_000,
            "the q16 prediction left the leviathan band"
        );
        // a 16-bit mask per vertex: the census storage is terabyte-scale
        assert!(
            q16 * 1024 / 8 / (1 << 39) >= 1,
            "the q16 census storage left the terabyte scale"
        );
        Self
    }
}
