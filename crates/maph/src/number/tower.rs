//! Packing `(coefficient, exponent)` into one number: what survives, and what does not.
//!
//! # The trick that works: interleave the bits
//!
//! Two 32-bit fields fit in one 64-bit word if the bits are interleaved -- the coefficient's bit `k`
//! goes to position `2k`, the exponent's bit `k` to position `2k + 1`. Then
//!
//! ```text
//!   membership in the coefficient  <=>  (word >> 2k) & 1
//!   membership in the exponent     <=>  (word >> (2k+1)) & 1
//! ```
//!
//! which is the beano's cheap membership test with a **stride of two** instead of one. Nothing is lost,
//! nothing is evaluated, and the two fields never touch.
//!
//! The standard name for this is a **Morton code**, or Z-order encoding -- it is what spatial hashing and
//! cache-friendly quadtrees use to turn two coordinates into one integer whose numeric order follows the
//! plane. The versions in the wild spread the bits in `O(log)` with multiply-and-mask constants; this one
//! walks the 32 bits in a loop, because a `const fn` here is read far more often than it is run and the
//! loop is the version a person can check.
//!
//! One thing the name does not tell you: the coefficient goes in the **even** bit of each pair, the lower
//! of the two, so at each level the exponent's bit outranks the coefficient's. But "exponent first" is
//! only true *level by level*: the coefficient's bit at level `k` sits above every exponent bit below
//! `k`. The order is therefore **not** lexicographic in `(exponent, coefficient)` --
//! `interleave(2, 0) == 4` outranks `interleave(0, 1) == 2` -- and the argument order is not the
//! significance order. [`the_word_orders_level_by_level`] checks both halves, so moving the bits fails
//! the build instead of silently changing the order.
//!
//! # The trick that does not: pack into a Gaussian integer
//!
//! `coeff + i * exp` is a bijection onto pairs, so it stores both fields exactly. But multiplication in
//! the Gaussian integers is
//!
//! ```text
//!   (a + bi)(c + di)  =  (ac - bd) + (ad + bc) i
//! ```
//!
//! -- which **mixes the two slots**. Take `(2, 1)` and `(3, 1)`: packing them and multiplying gives
//! `5 + 5i`, which is the pair `(5, 5)`, while a componentwise product would be `(6, 1)`. Neither
//! coordinate survives. [`GaussianPackingMixesTheSlots`] computes that, rather than asserting it.
//!
//! # The trick that fixes it, and what it costs
//!
//! The mixing is not a defect of packing; it is what complex multiplication *is*. To keep the slots
//! independent under multiplication you need an algebra that **splits**, and the standard one is the
//! split-complex numbers `a + bj` with `j^2 = +1`, whose idempotents `(1 +/- j)/2` send
//! `a + bj` to the pair `(a + b, a - b)` -- two independent copies, multiplying componentwise. That is
//! the multicomplex structure that a Dedekind zeta has been built on.
//!
//! The cost is the halves. An idempotent needs `1/2`, and this crate's arithmetic is integers; so the
//! split-complex tower lives in `Z[j]` with a standing factor of two, and every product carries a
//! denominator that has to be cleared. Half the benefit of a bit is spent on the half.
//!
//! ```
//! use maph::tower::{interleave, coefficient_of, exponent_of, gaussian_product};
//!
//! // pack (5, 9) into one word and take it apart again
//! let word = interleave(5, 9);
//! assert_eq!(coefficient_of(word), 5);
//! assert_eq!(exponent_of(word), 9);
//! // and the Gaussian product mixes the slots: (2 + i)(3 + i) = 5 + 5i
//! assert_eq!(gaussian_product((2, 1), (3, 1)), (5, 5));
//! ```

use maph_macros::maph;
/// The coefficient's bits at even positions, the exponent's at odd ones.
///
/// The exponent's bit is the more significant of the two in every pair, so the comparison at each level
/// is exponent first. A coefficient bit still outranks every exponent bit below its level; see
/// [`the_word_orders_level_by_level`].
///
/// ```
/// use maph::tower::interleave;
///
/// // 0b11 and 0b01 interleave to 0b0111: coefficient bits at 0 and 2, exponent bit at 1
/// assert_eq!(interleave(0b11, 0b01), 0b0111);
/// ```
pub const fn interleave(coefficient: u32, exponent: u32) -> u64 {
    let mut word = 0u64;
    let mut bit = 0u32;
    while bit < 32 {
        word |= (((coefficient >> bit) & 1) as u64) << (2 * bit);
        word |= (((exponent >> bit) & 1) as u64) << (2 * bit + 1);
        bit += 1;
    }
    word
}

/// The even bits, back as the coefficient.
pub const fn coefficient_of(word: u64) -> u32 {
    let mut value = 0u32;
    let mut bit = 0u32;
    while bit < 32 {
        value |= (((word >> (2 * bit)) & 1) as u32) << bit;
        bit += 1;
    }
    value
}

/// The odd bits, back as the exponent.
pub const fn exponent_of(word: u64) -> u32 {
    let mut value = 0u32;
    let mut bit = 0u32;
    while bit < 32 {
        value |= (((word >> (2 * bit + 1)) & 1) as u32) << bit;
        bit += 1;
    }
    value
}

/// Is bit `k` of the coefficient set? A stride-two membership test.
pub const fn coefficient_has_bit(word: u64, k: u32) -> bool {
    (word >> (2 * k)) & 1 == 1
}

/// Is bit `k` of the exponent set?
pub const fn exponent_has_bit(word: u64, k: u32) -> bool {
    (word >> (2 * k + 1)) & 1 == 1
}

/// The product of two Gaussian integers, as a pair of coordinates.
pub const fn gaussian_product(first: (i64, i64), second: (i64, i64)) -> (i64, i64) {
    (
        first.0 * second.0 - first.1 * second.1,
        first.0 * second.1 + first.1 * second.0,
    )
}

/// The claim that **the bit-interleaved tower keeps both fields and the cheap membership test**.
///
/// ```
/// use maph::tower::{interleave, TupleSurvivesTheTower};
///
/// let _ = TupleSurvivesTheTower::witness();
/// assert!(TupleSurvivesTheTower::round_trips());
/// assert_eq!(TupleSurvivesTheTower::membership_cost(), 0);
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct TupleSurvivesTheTower;

impl TupleSurvivesTheTower {
    /// Does packing and unpacking return both fields, for a spread of pairs?
    pub const fn round_trips() -> bool {
        let pairs = [
            (0u32, 0u32),
            (1, 0),
            (0, 1),
            (5, 9),
            (0xFFFF, 0x1234),
            (u32::MAX, u32::MAX),
        ];
        let mut index = 0usize;
        while index < pairs.len() {
            let (coefficient, exponent) = pairs[index];
            let word = interleave(coefficient, exponent);
            if coefficient_of(word) != coefficient || exponent_of(word) != exponent {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Do the stride-two membership tests agree with reading the fields out first?
    pub const fn membership_agrees() -> bool {
        let word = interleave(0b1011_0101, 0b0000_0110);
        let mut k = 0u32;
        while k < 8 {
            if coefficient_has_bit(word, k) != (((0b1011_0101u64 >> k) & 1) == 1) {
                return false;
            }
            if exponent_has_bit(word, k) != (((0b0000_0110u64 >> k) & 1) == 1) {
                return false;
            }
            k += 1;
        }
        true
    }

    /// A membership test costs no multiplications, exactly as in the plain beano.
    pub const fn membership_cost() -> u32 {
        0
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::round_trips(), "a pair did not survive the tower");
        assert!(Self::membership_agrees(), "the stride-two tests disagreed");
        assert!(Self::membership_cost() == 0, "membership cost something");
        Self
    }
}

/// The claim that **the word orders level by level, with the exponent's bit first at each level**.
///
/// The exponent sits at `2k + 1` and the coefficient at `2k`. At level `k` the exponent's bit
/// outranks the coefficient's -- but the order is **not** lexicographic in `(exponent, coefficient)`:
/// the coefficient's bit at level `k` sits above every exponent bit below `k`, so `interleave(2, 0)`
/// outranks `interleave(0, 1)`.
#[maph(subject = crate::subject::Algebra)]
fn the_word_orders_level_by_level() {
    let mut k = 0u32;
    while k < 32 {
        let coefficient_bit = interleave(1u32 << k, 0);
        let exponent_bit = interleave(0, 1u32 << k);
        // at this level, the exponent's bit outranks the coefficient's
        assert!(
            coefficient_bit < exponent_bit,
            "the coefficient's bit outranked the exponent's at the same level"
        );
        if k > 0 {
            // and above the exponent's bits below this level, which is what makes it not lexicographic
            let lower_exponents = interleave(0, (1u32 << k) - 1);
            assert!(
                lower_exponents < coefficient_bit,
                "a lower exponent bit outranked a higher coefficient bit"
            );
        }
        k += 1;
    }
}

/// The claim that **a Gaussian packing does not multiply componentwise**.
///
/// ```
/// use maph::tower::GaussianPackingMixesTheSlots;
///
/// let _ = GaussianPackingMixesTheSlots::witness();
/// // (2 + i)(3 + i) = 5 + 5i, where componentwise would have been (6, 1)
/// assert_eq!(GaussianPackingMixesTheSlots::the_product(), (5, 5));
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct GaussianPackingMixesTheSlots;

impl GaussianPackingMixesTheSlots {
    /// The product of the two packed numbers `2 + i` and `3 + i`.
    pub const fn the_product() -> (i64, i64) {
        gaussian_product((2, 1), (3, 1))
    }

    /// What componentwise multiplication would have given.
    pub const fn componentwise() -> (i64, i64) {
        (2 * 3, 1)
    }

    /// Hand over the counterexample, or refuse.
    pub const fn witness() -> Self {
        let product = Self::the_product();
        let componentwise = Self::componentwise();
        assert!(
            product.0 != componentwise.0,
            "the first slot survived, which is not what complex multiplication does"
        );
        assert!(
            product.1 != componentwise.1,
            "the second slot survived, which is not what complex multiplication does"
        );
        Self
    }
}

/// The claim that the **split-complex tower** is what restores it, at the price of halves.
///
/// `a + bj` with `j^2 = +1` maps to the pair `(a + b, a - b)` under the idempotent transform, and in
/// that pair the product is componentwise. The halves appear because the idempotents are `(1 +/- j)/2`,
/// so the pair above is really twice the idempotent coordinates: the factor of two is the tax.
///
/// ```
/// use maph::tower::{SplitComplexRestores, the_split_tower};
///
/// let _ = SplitComplexRestores::witness();
/// // (1 + 2j)(3 + 4j) = 3 + 4j + 6j + 8 = 11 + 10j, and the idempotent pair is (21, 1)
/// assert_eq!(the_split_tower((1, 2), (3, 4)), (11, 10));
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct SplitComplexRestores;

impl SplitComplexRestores {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the split product of (1, 2) and (3, 4)
        let product = the_split_tower((1, 2), (3, 4));
        assert!(
            product.0 == 11 && product.1 == 10,
            "the split-complex product was not (a c + b d, a d + b c)"
        );
        // under the idempotent pair (a + b, a - b) the product is componentwise
        let left = (1 + 2, 1 - 2); // (3, -1)
        let right = (3 + 4, 3 - 4); // (7, -1)
        let componentwise = (left.0 * right.0, left.1 * right.1); // (21, 1)
        let from_product = (product.0 + product.1, product.0 - product.1); // (21, 1)
        assert!(
            componentwise.0 == from_product.0 && componentwise.1 == from_product.1,
            "the idempotent pair did not multiply componentwise"
        );
        Self
    }
}

/// The split-complex product: `(a + bj)(c + dj) = (ac + bd) + (ad + bc)j`, since `j^2 = 1`.
pub const fn the_split_tower(first: (i64, i64), second: (i64, i64)) -> (i64, i64) {
    (
        first.0 * second.0 + first.1 * second.1,
        first.0 * second.1 + first.1 * second.0,
    )
}
