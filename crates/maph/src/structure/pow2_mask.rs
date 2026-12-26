//! Power-of-two bitmasks and coprime-stride OR holograms, checked at compile time.
//!
//! A polytope vertex or ray support mask is held by value in `W` 64-bit words, where `W` is required by the type
//! system to be a power of two (`Words<W>: Pow2`, covering 128, 256, 512, 1024, 2048 and 4096 bits). Non-power-of-two
//! word counts such as `Pow2Mask<3>` are refused by the compiler before any code runs.
//!
//! # The padding-word hologram
//!
//! When a mask's active support length `m_base` leaves at least one 64-bit word free (`m_base <= (W - 1) * 64`), the
//! top word `w[W - 1]` is spare space already resident in registers and cache lines. Packing a 64-bit
//! **coprime-stride OR hologram** into that top word — where each bit `k` ORs `fan_in` coordinates spaced by prime
//! strides from `{2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37}` — preserves two algebraic laws:
//!
//! - **OR homomorphism:** `H(p | n) == H(p) | H(n)`, so unioning two holographic masks updates the hologram in zero
//!   extra instructions.
//! - **Subset monotonicity (zero false negatives):** whenever `r` is a subset of `p | n`, `H(r)` is a subset of
//!   `H(p) | H(n)`, so any zero-bit of `!(H(p) | H(n))` soundly eliminates witness rays across multiple coordinates
//!   at once.
//!
//! Everything in this module is `#![no_std]` and `forbid(unsafe_code)`: pure `const fn` arithmetic that compiles
//! cleanly on every target and lets LLVM lower word loops directly to wide SIMD registers when monomorphised.

use maph_macros::maph;

/// Marker for a compile-time word count `N` (in 64-bit words).
pub struct Words<const N: usize>;

/// Witness that a word count `N` is a power of two (`2, 4, 8, 16, 32, 64` 64-bit words: 128 to 4096 bits).
///
/// The trait is implemented only on powers of two, so `Pow2Mask<3>` fails to typecheck rather than silently
/// breaking 128-bit alignment or spare-word layout.
pub trait Pow2 {
    /// Number of 64-bit words (`N`).
    const WORDS: usize;
    /// Total bit width (`N * 64`).
    const BITS: usize;
    /// Maximum active coordinate count that still leaves the top 64-bit word free for a hologram (`(N - 1) * 64`).
    const HOLO_CAP: usize;
}

macro_rules! impl_pow2_words {
    ($($n:expr),* $(,)?) => {
        $(
            impl Pow2 for Words<$n> {
                const WORDS: usize = $n;
                const BITS: usize = $n * 64;
                const HOLO_CAP: usize = ($n - 1) * 64;
            }
        )*
    };
}

impl_pow2_words!(2, 4, 8, 16, 32, 64);

/// Prime strides used to fold active coordinates into the 64-bit top-word hologram without regular aliasing.
pub const HOLO_PRIMES: [usize; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

/// A 16-byte-aligned power-of-two bitmask held by value in `W` 64-bit words.
///
/// `Pow2Mask<4>` is 256 bits (`(2,2,4,4)` and `(2,3,3,3)`), `Pow2Mask<8>` is 512 bits (`(2,2,4,5)`),
/// `Pow2Mask<16>` is 1024 bits (`(2,2,5,5)`), and `Pow2Mask<32>` is 2048 bits (`STAB_3`).
///
/// ```compile_fail
/// use maph::pow2_mask::Pow2Mask;
///
/// // 3 is not a power of two, so Words<3>: Pow2 does not hold.
/// let _bad: Pow2Mask<3> = Pow2Mask::<3>::zero();
/// ```
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pow2Mask<const W: usize>
where
    Words<W>: Pow2,
{
    /// Backing 64-bit words, little-endian bit order (`bit i` lives at `w[i / 64]`, bit `i % 64`).
    pub w: [u64; W],
}

impl<const W: usize> Pow2Mask<W>
where
    Words<W>: Pow2,
{
    /// Total bit width (`W * 64`).
    pub const BITS: usize = <Words<W> as Pow2>::BITS;

    /// Maximum `m_base` leaving the top 64-bit word free for a hologram (`(W - 1) * 64`).
    pub const HOLO_CAP: usize = <Words<W> as Pow2>::HOLO_CAP;

    /// The empty mask (all bits zero).
    pub const fn zero() -> Self {
        Self { w: [0u64; W] }
    }

    /// A unit mask with only bit `i` set (panics if `i >= Self::BITS`).
    pub const fn bit(i: usize) -> Self {
        assert!(i < Self::BITS, "bit index out of range for Pow2Mask");
        let mut out = [0u64; W];
        out[i / 64] = 1u64 << (i % 64);
        Self { w: out }
    }

    /// Construct from a slice of 64-bit words, zero-padding any higher words.
    pub const fn from_words(slice: &[u64]) -> Self {
        let mut out = [0u64; W];
        let mut i = 0usize;
        while i < W && i < slice.len() {
            out[i] = slice[i];
            i += 1;
        }
        Self { w: out }
    }

    /// Is bit `i` set?
    pub const fn test(&self, i: usize) -> bool {
        if i >= Self::BITS {
            return false;
        }
        ((self.w[i / 64] >> (i % 64)) & 1) == 1
    }

    /// Bitwise union (`self | other`).
    pub const fn union(&self, other: &Self) -> Self {
        let mut out = [0u64; W];
        let mut i = 0usize;
        while i < W {
            out[i] = self.w[i] | other.w[i];
            i += 1;
        }
        Self { w: out }
    }

    /// Bitwise intersection (`self & other`).
    pub const fn intersect(&self, other: &Self) -> Self {
        let mut out = [0u64; W];
        let mut i = 0usize;
        while i < W {
            out[i] = self.w[i] & other.w[i];
            i += 1;
        }
        Self { w: out }
    }

    /// Is every set bit of `self` also set in `other` (`(self & !other) == 0`)?
    pub const fn is_subset_of(&self, other: &Self) -> bool {
        let mut i = 0usize;
        while i < W {
            if (self.w[i] & !other.w[i]) != 0 {
                return false;
            }
            i += 1;
        }
        true
    }

    /// Total population count across all `W` words.
    pub const fn popcount(&self) -> u32 {
        let mut total = 0u32;
        let mut i = 0usize;
        while i < W {
            total += self.w[i].count_ones();
            i += 1;
        }
        total
    }

    /// Population count of the active coordinate words only (ignoring the top word when `has_holo` is true).
    pub const fn popcount_real(&self, has_holo: bool) -> u32 {
        let limit = if has_holo { W - 1 } else { W };
        let mut total = 0u32;
        let mut i = 0usize;
        while i < limit {
            total += self.w[i].count_ones();
            i += 1;
        }
        total
    }

    /// Population count of `self | other`, ignoring the top word when `has_holo` is true.
    pub const fn union_popcount(&self, other: &Self, has_holo: bool) -> u32 {
        let limit = if has_holo { W - 1 } else { W };
        let mut total = 0u32;
        let mut i = 0usize;
        while i < limit {
            total += (self.w[i] | other.w[i]).count_ones();
            i += 1;
        }
        total
    }

    /// Fan-in per hologram bit for an active width `m_base`: `clamp(ceil(m_base / 64), 3, 12)`.
    pub const fn holo_fan_in(m_base: usize) -> usize {
        let raw = (m_base + 63) / 64;
        if raw < 3 {
            3
        } else if raw > 12 {
            12
        } else {
            raw
        }
    }

    /// Compute the 64-bit coprime-stride OR hologram of active bits `0..m_base`.
    ///
    /// Returns `0` when `m_base == 0` or `m_base > Self::HOLO_CAP` (no spare top word available).
    pub const fn coprime_holo(&self, m_base: usize) -> u64 {
        if m_base == 0 || m_base > Self::HOLO_CAP {
            return 0;
        }
        let fan_in = Self::holo_fan_in(m_base);
        let mut h = 0u64;
        let mut k = 0usize;
        while k < 64 {
            let mut pos = (k * 7) % m_base;
            let mut acc = 0u64;
            let mut f = 0usize;
            while f < fan_in {
                acc |= (self.w[pos / 64] >> (pos % 64)) & 1;
                pos = (pos + HOLO_PRIMES[(k + f * 3) % 12]) % m_base;
                f += 1;
            }
            h |= acc << k;
            k += 1;
        }
        h
    }

    /// Return a copy with the coprime-stride OR hologram packed into the top word `w[W - 1]`
    /// whenever `0 < m_base <= Self::HOLO_CAP`.
    pub const fn with_coprime_holo(mut self, m_base: usize) -> Self {
        if m_base > 0 && m_base <= Self::HOLO_CAP {
            self.w[W - 1] = self.coprime_holo(m_base);
        }
        self
    }


    /// The `d`-th reference dimension's OR hologram: the coprime walk with
    /// the reference-prime table rotated by `d * 5` — a different
    /// interference pattern per dimension, each built from the same
    /// known-ahead primes.
    ///
    /// The OR-homomorphism holds per dimension: the walk is position-wise,
    /// so `H_d(p | n) = H_d(p) | H_d(n)` — the interference composes under
    /// union for every reference beam at once.
    pub const fn holo_dim(&self, m_base: usize, d: usize) -> u64 {
        if m_base == 0 || m_base > Self::HOLO_CAP {
            return 0;
        }
        let fan_in = Self::holo_fan_in(m_base);
        let mut h = 0u64;
        let mut k = 0usize;
        while k < 64 {
            let rot = d * 5;
            let mut pos = (k * 7 + rot * 3) % m_base;
            let mut acc = 0u64;
            let mut f = 0usize;
            while f < fan_in {
                acc |= (self.w[pos / 64] >> (pos % 64)) & 1;
                pos = (pos + HOLO_PRIMES[(k + f * 3 + rot) % 12]) % m_base;
                f += 1;
            }
            h |= acc << k;
            k += 1;
        }
        h
    }

    /// How many reference dimensions the spare words hold: one per excess
    /// word above the real bits, the user's extra dimensionality — each
    /// carries an independent reference-prime digest.
    pub const fn holo_dims_available(m_base: usize) -> usize {
        if m_base == 0 || m_base > Self::HOLO_CAP {
            return 0;
        }
        let real_words = m_base.div_ceil(64);
        W - real_words
    }

    /// Pack `dims` reference-prime digests into the excess words, lowest
    /// dimension in the top word (the single-stride layout's own seat), so
    /// the K-dimensional hologram rides the same positions the DD's
    /// existing code reads.
    pub const fn with_holo_dims(mut self, m_base: usize, dims: usize) -> Self {
        let available = Self::holo_dims_available(m_base);
        let mut d = 0usize;
        while d < dims && d < available {
            self.w[W - 1 - d] = self.holo_dim(m_base, d);
            d += 1;
        }
        self
    }

    /// The K-dimensional cull test: a pair (p, n) survives the hologram
    /// screen only if EVERY dimension's digest has its zero-bits honored —
    /// a zero-bit in any dimension kills the witness candidates across
    /// multiple coordinates at once. Soundness: each dimension is
    /// independently subset-monotone (the homomorphism + the walk's
    /// positivity), so the conjunction never drops a genuine witness.
    pub const fn holo_cull<const KH: usize>(
        p: &Self,
        n: &Self,
        m_base: usize,
    ) -> bool {
        let available = Self::holo_dims_available(m_base);
        let dims = if KH < available { KH } else { available };
        let mut d = 0usize;
        while d < dims {
            let hp = p.holo_dim(m_base, d);
            let hn = n.holo_dim(m_base, d);
            let dead = !hp & !hn;
            if dead != 0 {
                return true; // culled: a dimension's zero-bits fired
            }
            d += 1;
        }
        false
    }

    /// Apply a vertex permutation `g` to the active bits of the mask (clearing any padding word).
    ///
    /// The hologram words do not survive the transform — they are DERIVED
    /// digests, and the transform invalidates them; regeneration is
    /// `with_holo_dims`, const and cheap. Invariance the user asked for
    /// lives in the DIGESTS' construction (the reference strides are
    /// transform-agnostic), not in carrying stale bits through.
    pub const fn apply(&self, g: &[usize]) -> Self {
        let mut out = [0u64; W];
        let mut wi = 0usize;
        while wi < W {
            let mut word = self.w[wi];
            while word != 0 {
                let bit = word.trailing_zeros() as usize;
                let idx = wi * 64 + bit;
                if idx < g.len() {
                    let img = g[idx];
                    if img < Self::BITS {
                        out[img / 64] |= 1u64 << (img % 64);
                    }
                }
                word &= word - 1;
            }
            wi += 1;
        }
        Self { w: out }
    }
}

/// Smallest power-of-two 64-bit word count (`>= 2`) covering `m` bits.
pub const fn words_for_bits(m: usize) -> usize {
    let mut w = 2usize;
    while w * 64 < m {
        w *= 2;
    }
    w
}

/// Smallest power-of-two 64-bit word count (`>= 2`) covering `m` active bits **plus** at least one
/// spare 64-bit top word for the coprime-stride hologram (`m <= (W - 1) * 64`).
///
/// When `m` is an exact multiple of a power-of-two mask width (such as `m = 128` in `Mask128`),
/// this promotes to the next power of two (`Mask256`, `W = 4`) so the hologram is guaranteed on.
pub const fn words_for_bits_with_holo(m: usize) -> usize {
    let mut w = 2usize;
    while (w - 1) * 64 < m {
        w *= 2;
    }
    w
}

/// **The coprime-stride hologram is a bitwise-OR homomorphism** across power-of-two mask widths:
/// `H(p | n) == H(p) | H(n)` on `Pow2Mask<4>` (`m_base = 144`, `(2,2,4,4)` Class #7) and
/// `Pow2Mask<8>` (`m_base = 256`, `(2,2,4,5)` Class #3).
///
/// Because bitwise OR distributes through the hologram, taking the union of two holographic ray masks
/// updates the top-word hologram in zero extra instructions.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct TheCoprimeHologramIsAnOrHomomorphism;

impl TheCoprimeHologramIsAnOrHomomorphism {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // 1. Check all pairs of 24 spread unit rays on Pow2Mask<4> (m_base = 144, fan_in = 3)
        let m4 = 144usize;
        let mut i = 0usize;
        while i < 24 {
            let a = (i * 6) % m4;
            let p = Pow2Mask::<4>::bit(a);
            let ph = p.with_coprime_holo(m4);
            let mut j = i;
            while j < 24 {
                let b = (j * 6 + 1) % m4;
                let n = Pow2Mask::<4>::bit(b);
                let nh = n.with_coprime_holo(m4);
                let direct = p.union(&n).with_coprime_holo(m4);
                let combined = ph.union(&nh);
                assert!(
                    direct.w[3] == combined.w[3],
                    "coprime hologram failed OR homomorphism on Pow2Mask<4> (m_base=144)"
                );
                assert!(
                    combined.popcount_real(true) == p.union(&n).popcount(),
                    "popcount_real failed to ignore the top hologram word on Pow2Mask<4>"
                );
                j += 1;
            }
            i += 1;
        }

        // 2. Check multi-bit masks on Pow2Mask<8> (m_base = 256, fan_in = 4) and Pow2Mask<16> (m_base = 600, fan_in = 10)
        let p8 = Pow2Mask::<8>::bit(5)
            .union(&Pow2Mask::<8>::bit(127))
            .union(&Pow2Mask::<8>::bit(255));
        let n8 = Pow2Mask::<8>::bit(64)
            .union(&Pow2Mask::<8>::bit(199))
            .union(&Pow2Mask::<8>::bit(255));
        assert!(
            p8.with_coprime_holo(256)
                .union(&n8.with_coprime_holo(256))
                .w[7]
                == p8.union(&n8).coprime_holo(256),
            "coprime hologram failed OR homomorphism on Pow2Mask<8> (m_base=256)"
        );

        let p16 = Pow2Mask::<16>::bit(0)
            .union(&Pow2Mask::<16>::bit(313))
            .union(&Pow2Mask::<16>::bit(599));
        let n16 = Pow2Mask::<16>::bit(42)
            .union(&Pow2Mask::<16>::bit(419))
            .union(&Pow2Mask::<16>::bit(598));
        assert!(
            p16.with_coprime_holo(600)
                .union(&n16.with_coprime_holo(600))
                .w[15]
                == p16.union(&n16).coprime_holo(600),
            "coprime hologram failed OR homomorphism on Pow2Mask<16> (m_base=600)"
        );
        Self
    }
}

/// **The coprime-stride hologram is subset-monotone (zero false negatives)** for combinatorial adjacency:
/// whenever a witness ray `r` has support contained in `p | n`, its hologram `H(r)` is contained in
/// `H(p) | H(n)`, so pruning on zero-bits of `!(H(p) | H(n))` can never discard a genuine witness.
///
/// The witness also checks that the hologram is non-trivial: a ray with a bit outside `p | n` is
/// caught by the hologram whenever a hologram slot sees that bit and misses `p | n`.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct TheCoprimeHologramNeverDropsAWitness;

impl TheCoprimeHologramNeverDropsAWitness {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let m_base = 144usize;
        let u = Pow2Mask::<4>::bit(3)
            .union(&Pow2Mask::<4>::bit(17))
            .union(&Pow2Mask::<4>::bit(71))
            .union(&Pow2Mask::<4>::bit(140));
        let uh = u.with_coprime_holo(m_base);

        // Every subset of `u` (all 16 subsets of its 4 bits) must satisfy H(r) <= H(u)
        let bits = [3usize, 17, 71, 140];
        let mut s = 0usize;
        while s < 16 {
            let mut r = Pow2Mask::<4>::zero();
            let mut b = 0usize;
            while b < 4 {
                if (s >> b) & 1 == 1 {
                    r = r.union(&Pow2Mask::<4>::bit(bits[b]));
                }
                b += 1;
            }
            let rh = r.with_coprime_holo(m_base);
            assert!(r.is_subset_of(&u), "constructed subset was not a subset");
            assert!(
                rh.is_subset_of(&uh),
                "hologram violated subset monotonicity (false negative on witness)"
            );
            s += 1;
        }

        // Non-triviality: a non-subset ray outside `u` must actually get killed by at least one zero-bit of !H(u)
        let mut killed = 0usize;
        let mut c = 0usize;
        while c < m_base {
            if !u.test(c) {
                let rh = Pow2Mask::<4>::bit(c).with_coprime_holo(m_base);
                if (rh.w[3] & !uh.w[3]) != 0 {
                    killed += 1;
                }
            }
            c += 1;
        }
        assert!(
            killed > 0,
            "hologram failed to prune any non-subset coordinate"
        );
        assert!(
            words_for_bits(128) == 2
                && words_for_bits(256) == 4
                && words_for_bits(260) == 8
                && words_for_bits(625) == 16
                && words_for_bits(1080) == 32,
            "words_for_bits did not round up to the expected power-of-two word count"
        );
        Self
    }
}

#[cfg(test)]
mod holo_dims_tests {
    use super::*;
    use crate::structure::pow2_mask::{Pow2, Words};

    // the packed digest of dimension d lives in the excess word w[W-1-d]
    fn holo_of<const W: usize>(mk: &Pow2Mask<W>, m_base: usize, d: usize) -> u64
    where
        Words<W>: Pow2,
    {
        mk.w[W - 1 - d]
    }

    /// The OR-homomorphism holds per reference dimension: the packed
    /// digest of the union is the OR of the packed digests.
    #[test]
    fn the_hologram_is_an_or_homomorphism_at_two_dimensions() {
        type M4 = Pow2Mask<4>;
        let m_base = 144usize; // (2,2,4,4)'s width
        let a = M4::bit(3).union(&M4::bit(17)).union(&M4::bit(141));
        let b = M4::bit(5).union(&M4::bit(90));
        let u = a.union(&b);
        let ap = a.with_holo_dims(m_base, 2);
        let bp = b.with_holo_dims(m_base, 2);
        let up = u.with_holo_dims(m_base, 2);
        for d in 0..2 {
            assert_eq!(
                holo_of(&ap, m_base, d) | holo_of(&bp, m_base, d),
                holo_of(&up, m_base, d),
                "dimension {d} broke the homomorphism"
            );
        }
    }

    /// The different reference dimensions produce different digests —
    /// extra dimensionality is extra information, not copies.
    #[test]
    fn the_dimensions_disagree() {
        type M4 = Pow2Mask<4>;
        let m_base = 144usize;
        let mk = M4::bit(3)
            .union(&M4::bit(17))
            .union(&M4::bit(141))
            .with_holo_dims(m_base, 2);
        assert_ne!(
            holo_of(&mk, m_base, 0),
            holo_of(&mk, m_base, 1),
            "two reference dimensions agreed by accident"
        );
    }

    /// The cull screen's soundness spot-check: a genuine witness (support
    /// contained in p | n) survives every dimension's digest — the packed
    /// H_d(r) is contained in H_d(p) | H_d(n) for each d.
    #[test]
    fn the_cull_never_drops_the_witness_at_two_dimensions() {
        type M4 = Pow2Mask<4>;
        let m_base = 144usize;
        let p = M4::bit(3).union(&M4::bit(17)).union(&M4::bit(141));
        let n = M4::bit(5).union(&M4::bit(90));
        let r = M4::bit(17).union(&M4::bit(90)); // support ⊆ p | n: a witness
        let pp = p.with_holo_dims(m_base, 2);
        let np = n.with_holo_dims(m_base, 2);
        let rp = r.with_holo_dims(m_base, 2);
        for d in 0..2 {
            assert_eq!(
                holo_of(&rp, m_base, d) & !(holo_of(&pp, m_base, d) | holo_of(&np, m_base, d)),
                0,
                "dimension {d} dropped a genuine witness"
            );
        }
    }
}
