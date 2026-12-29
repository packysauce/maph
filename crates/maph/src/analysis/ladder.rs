//! A real number, as a **ladder**: the infinite characterised by one finite reading at each depth.
//!
//! [`crate::real`] says the crate cites one row — *a limit exists* — because arithmetic can narrow a point and cannot
//! name it. This module is the answer to that: a real is not a value to be computed, it is **a thing with a reading at
//! every depth**, and the reading is a whole number. The infinite is never written down; it is referred to by the rule
//! that gives its reading.
//!
//! ```text
//!   a ladder      a tag (a finite name) and, at each depth d, a bracket [low, low + width] / 2^d
//!   a rational    a ladder of width zero -- its bracket is a single point
//!   the root of 2 a ladder of width one unit -- it is pinned by a property, not by a value
//! ```
//!
//! # What "exists" means here
//!
//! A ladder is not a sequence converging to something else. The ladder **is** the real, and the row that used to be a
//! citation becomes a construction: there is no gap between the thing and its name, because the name is the reading
//! and the reading is exact integers at every depth. Nothing is approximated and nothing is truncated.
//!
//! # Equality is still undecidable, and that is a feature
//!
//! Two ladders can be read at a depth, and the read either separates them or does not. [`compare`] therefore returns
//! an order **or a refusal**, and never equality: two different tags are distinct reals however close their brackets
//! look, and two identical tags are the same name. `DecidableEquality` stays in the never column, now with a mechanism
//! behind it rather than a rule -- the depth you read at is the precision you have, and a comparison outside it is not
//! answered.
//!
//! # Tickets
//!
//! Every operation costs a known number of bits of depth: a sum doubles the width's unit count, so it wants one more
//! depth for the same precision. That is the price of never taking a limit, and it is a number the caller can read
//! ([`sum_width_units`]).

use crate::real::floor_root;
use maph_macros::maph;

/// How many ladders this module names. A closed set: the ladder is a **tag**, so the set of reals the crate can talk
/// about is a finite list that grows by asking for another tag, not by an act of approximation.
pub const TAG_COUNT: usize = 7;

/// The tag for zero.
pub const ZERO: usize = 0;
/// The tag for one.
pub const ONE: usize = 1;
/// The tag for a half.
pub const HALF: usize = 2;
/// The tag for three halves.
pub const THREE_HALVES: usize = 3;
/// The tag for two.
pub const TWO: usize = 4;
/// The tag for the square root of two.
pub const ROOT_TWO: usize = 5;
/// The tag for the square root of two over two, the cosine of an eighth of a turn.
pub const ROOT_HALF: usize = 6;

/// The name of a ladder, for printing.
pub const fn name(tag: usize) -> &'static str {
    match tag {
        ZERO => "zero",
        ONE => "one",
        HALF => "a half",
        THREE_HALVES => "three halves",
        TWO => "two",
        ROOT_TWO => "the square root of two",
        ROOT_HALF => "the square root of two over two",
        _ => "no such ladder",
    }
}

/// Is this ladder a **point** -- a rational, with a bracket of width zero?
pub const fn is_exact(tag: usize) -> bool {
    matches!(tag, ZERO | ONE | HALF | THREE_HALVES | TWO)
}

/// The width of the bracket at any depth, in units of `2^-depth`: zero for a rational, one for a ladder that still
/// leaves something open.
///
/// The unit count does not change with the depth, which is what makes the ladder a *narrowing*: the same one unit is
/// divided by a larger and larger power of two.
pub const fn width_units(tag: usize) -> i64 {
    if is_exact(tag) { 0 } else { 1 }
}

/// `2^depth`, the scale a depth reads at.
pub const fn scale(depth: u32) -> i64 {
    1i64 << depth
}

/// The low end of the bracket at `depth`, in units of `2^-depth`.
///
/// Every arm is whole-number arithmetic: the rational tags are shifts, and the two irrational tags are the largest
/// whole number whose square is at most the value they are pinned by. Nothing here computes a root.
pub const fn low(tag: usize, depth: u32) -> i64 {
    match tag {
        ZERO => 0,
        ONE => scale(depth),
        HALF => scale(depth - 1),
        THREE_HALVES => 3 * scale(depth - 1),
        TWO => 2 * scale(depth),
        // the largest `a` with `a^2 <= 2 * 4^depth`, which is `floor(sqrt 2 * 2^depth)`
        ROOT_TWO => floor_root(2 * scale(2 * depth)),
        // the same, one depth shallower: `floor(sqrt 2 * 2^(depth-1))`
        ROOT_HALF => floor_root(2 * scale(2 * depth - 2)),
        _ => 0,
    }
}

/// Does the rational `p/q` fall inside the ladder's bracket at `depth`? `q` must be positive.
///
/// The test is `q * low <= 2^depth * p <= q * (low + width)`, cleared of every division.
pub const fn contains(tag: usize, depth: u32, p: i64, q: i64) -> bool {
    let low = low(tag, depth);
    let scale = scale(depth);
    q * low <= scale * p && scale * p <= q * (low + width_units(tag))
}

/// The order of two ladders at a depth: `-1` for the first below, `1` for above, and **`None` when the brackets
/// overlap** -- which is a refusal, not a tie.
///
/// Equality is never returned. Two ladders that agree at a depth are still two names, and the crate does not decide
/// whether two names are one number: that is the `DecidableEquality` row, and it is in the never column.
pub const fn compare(left: usize, right: usize, depth: u32) -> Option<i8> {
    let scale = scale(depth);
    let left_low = low(left, depth);
    let left_high = left_low + width_units(left);
    let right_low = low(right, depth);
    let right_high = right_low + width_units(right);
    let _ = scale;
    if left_high < right_low {
        Some(-1)
    } else if right_high < left_low {
        Some(1)
    } else {
        None
    }
}

/// The first depth at which two ladders separate, or `None` when the ceiling is reached without an answer.
pub const fn separates_at(left: usize, right: usize, ceiling: u32) -> Option<u32> {
    let mut depth = 1u32;
    while depth <= ceiling {
        let verdict = compare(left, right, depth);
        if verdict.is_some() {
            return Some(depth);
        }
        depth += 1;
    }
    None
}

/// Are two verdicts the same? `Option::eq` is not const, so the comparison is written out.
pub const fn same_verdict(left: Option<i8>, right: Option<i8>) -> bool {
    match (left, right) {
        (Some(one), Some(other)) => one == other,
        (None, None) => true,
        _ => false,
    }
}

/// Is the verdict "the first was above the second"?
pub const fn is_above(verdict: Option<i8>) -> bool {
    match verdict {
        Some(1) => true,
        _ => false,
    }
}

/// The width of a sum's bracket, in units at the same depth: adding two ladders costs **one bit**.
pub const fn sum_width_units(left: usize, right: usize) -> i64 {
    width_units(left) + width_units(right)
}

/// **A ladder has one width at every depth** -- the same unit count divided by a larger power of two, so it narrows at
/// exactly the rate the depth supplies.
///
/// Two things are checked for every tag. The width is the same at every depth, and the readings **agree across
/// depths**: the reading at `d + 1` is the reading at `d` doubled, or doubled plus one. Without the second check a
/// tag could be a different bracket at every depth and still look like a ladder; with it, the tag is one object read at
/// increasing precision.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct ALadderHasOneWidthAtEveryDepth;

impl ALadderHasOneWidthAtEveryDepth {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut tag = 0usize;
        while tag < TAG_COUNT {
            assert!(
                width_units(tag) == 0 || width_units(tag) == 1,
                "a ladder's width is neither a point nor a single unit"
            );
            let mut depth = 1u32;
            while depth < 12 {
                let here = low(tag, depth);
                let deeper = low(tag, depth + 1);
                if is_exact(tag) {
                    assert!(
                        deeper == 2 * here,
                        "an exact ladder's reading at a deeper depth is not the previous one doubled"
                    );
                } else {
                    assert!(
                        deeper == 2 * here || deeper == 2 * here + 1,
                        "a narrow ladder's reading fell outside the two places the previous one allows"
                    );
                }
                depth += 1;
            }
            tag += 1;
        }
        Self
    }
}

/// **The ladder around the root is pinned by a property, not by a value** -- squaring its bracket always contains two.
///
/// This is what the tag *means*: at every depth, `left^2 <= 2 * 4^d < right^2`. So the ladder is the unique narrowing
/// with that property, and the crate never needs to know what the root is -- only what it does. That is the whole
/// point of characterising the infinite instead of computing it.
///
/// The claim also shows the tag is distinct from the rational that looks closest at shallow depths: three halves
/// overlaps the root's bracket at depths one, two and three, and separates at four.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheLadderAroundTheRootSquaresToTwo;

impl TheLadderAroundTheRootSquaresToTwo {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut depth = 1u32;
        while depth <= 10 {
            let left = low(ROOT_TWO, depth);
            let right = left + width_units(ROOT_TWO);
            let scaled = 2 * scale(2 * depth);
            assert!(
                left * left <= scaled && scaled < right * right,
                "the root's bracket does not square to enclose two, so the tag is not pinned by its property"
            );
            depth += 1;
        }
        // three halves looks like the root for three depths and is not it
        assert!(
            compare(THREE_HALVES, ROOT_TWO, 1).is_none()
                && compare(THREE_HALVES, ROOT_TWO, 2).is_none()
                && compare(THREE_HALVES, ROOT_TWO, 3).is_none(),
            "three halves separated from the root sooner than it should"
        );
        assert!(
            is_above(compare(THREE_HALVES, ROOT_TWO, 4)),
            "three halves did not resolve above the root at depth four"
        );
        Self
    }
}

/// **A comparison refuses rather than asserting equality** -- and every pair of distinct ladders resolves eventually.
///
/// At any depth a read gives an order or nothing: two brackets either stand apart or overlap, and when they overlap the
/// honest answer is that this depth does not decide. Equality is never among the answers, which is the mechanism behind
/// the `DecidableEquality` row being in the never column -- the crate compares names, and a name is not a value.
///
/// What makes the refusal *local* rather than useless is the second half: every pair of distinct tags separates at some
/// depth inside the ceiling, so precision is a budget and not a wall.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct ComparisonRefusesRatherThanAssertingEquality;

impl ComparisonRefusesRatherThanAssertingEquality {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // two ladders fitted their brackets without overlapping: every distinct ladder separates
        let mut left = 0usize;
        while left < TAG_COUNT {
            let mut right = 0usize;
            while right < TAG_COUNT {
                if left != right {
                    assert!(
                        separates_at(left, right, 16).is_some(),
                        "two distinct ladders never separated, so the names would not be distinguishable"
                    );
                    // and the separation is consistent with itself: the sign does not flip with depth
                    if let Some(depth) = separates_at(left, right, 16) {
                        let verdict = compare(left, right, depth);
                        let mut deeper = depth + 1;
                        while deeper <= 16 {
                            assert!(
                                same_verdict(compare(left, right, deeper), verdict),
                                "the order of two ladders changed as the depth increased"
                            );
                            deeper += 1;
                        }
                    }
                } else {
                    // a ladder never separates from itself: no depth turns a name into a comparison
                    let mut depth = 1u32;
                    while depth <= 16 {
                        assert!(
                            compare(left, left, depth).is_none(),
                            "a ladder compared against itself produced an order, so equality would be available"
                        );
                        depth += 1;
                    }
                }
                right += 1;
            }
            left += 1;
        }
        // a sum's width is the sum of the widths: one bit of depth per addition
        assert!(
            sum_width_units(ROOT_TWO, ROOT_TWO) == 2,
            "a sum of two narrow ladders did not cost two units of width"
        );
        assert!(
            sum_width_units(ZERO, ROOT_TWO) == 1,
            "adding an exact ladder changed the width, so the cost is not the sum of the widths"
        );
        Self
    }
}
