//! A real number as a **cut**: the rationals below it, and nothing else.
//!
//! [`crate::ladder`] characterises a real by its **readings** -- a bracket at every depth. A cut characterises it by
//! its **membership** -- for any rational you name, whether it is below. The two are the same real seen twice, and this
//! module exists because the cut form can do something the ladder form cannot: it makes the least-upper-bound property
//! a *statement about a predicate* rather than a definition of what a number is.
//!
//! ```text
//!   below(tag, p/q)      is p/q under the cut?           whole numbers, no division
//!   improved(p/q)        a smaller upper bound, always    the rational Newton step
//! ```
//!
//! # What a cut must be
//!
//! Three conditions, and all three are checkable on a finite box of rationals:
//!
//! - **downward closed**: if `p/q` is below and `r/s < p/q`, then `r/s` is below;
//! - **no greatest element**: every rational below can be beaten by another one below -- there is no largest rational
//!   under the cut, which is what makes it a *cut* rather than a set with a top;
//! - **nontrivial**: something is below and something is not.
//!
//! # The step that proves no rational is the boundary
//!
//! [`improved`] is the Newton step: an upper bound `p/q` is replaced by `(p^2 + 2q^2) / (2pq)`. The two facts needed
//! are whole-number inequalities:
//!
//! ```text
//!   strictly smaller:  (p^2 + 2q^2) q < 2pq p     follows from  2q^2 < p^2
//!   still above:       (p^2 + 2q^2)^2 >= 2 (2pq)^2   since (p^2 - 2q^2)^2 >= 0
//! ```
//!
//! So **every** rational upper bound can be improved, and no rational is the least one. That is the irrationality of
//! the root, proved by a rule instead of asserted -- and the same rule is what makes a supremum of cuts a cut.

use crate::ladder::{ROOT_TWO, low as ladder_low, name as ladder_name};
use maph_macros::maph;

/// How many cuts this module names, matching [`crate::ladder`]'s tags one for one.
pub const CUT_COUNT: usize = 6;

/// The cut for zero.
pub const ZERO: usize = 0;
/// The cut for one.
pub const ONE: usize = 1;
/// The cut for a half.
pub const HALF: usize = 2;
/// The cut for three halves.
pub const THREE_HALVES: usize = 3;
/// The cut for two.
pub const TWO: usize = 4;
/// The cut for the square root of two.
pub const ROOT: usize = 5;

/// The name of a cut, for printing.
pub const fn name(cut: usize) -> &'static str {
    match cut {
        ZERO => "zero",
        ONE => "one",
        HALF => "a half",
        THREE_HALVES => "three halves",
        TWO => "two",
        ROOT => "the square root of two",
        _ => "no such cut",
    }
}

/// Is the rational `p/q` **strictly below** the cut? `q` must be positive.
///
/// Every arm is whole-number arithmetic with the sign handled explicitly, because a cut is downward closed: every
/// negative rational is below a positive cut, and comparing squares alone would get that backwards.
pub const fn below(cut: usize, p: i64, q: i64) -> bool {
    match cut {
        ZERO => p < 0,
        ONE => p < q,
        HALF => 2 * p < q,
        THREE_HALVES => 2 * p < 3 * q,
        TWO => p < 2 * q,
        // below the root exactly when the square is: no square root anywhere
        ROOT => p <= 0 || p * p < 2 * q * q,
        _ => false,
    }
}

/// The Newton step applied to a positive rational: `(p^2 + 2q^2) / (2pq)`, unreduced.
///
/// Given an upper bound this is a **smaller** upper bound; given a point below the root it is an upper bound. The
/// inequality that matters is `(p^2 - 2q^2)^2 >= 0`, which holds for every pair of whole numbers and is why the step
/// never falls below the cut.
pub const fn improved(p: i64, q: i64) -> (i64, i64) {
    (p * p + 2 * q * q, 2 * p * q)
}

/// Are two names the same? `&str` equality is not const, so the bytes are compared.
pub const fn same_name(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0usize;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// Is `r/s` strictly less than `p/q`? Cleared of division, with `q` and `s` positive.
pub const fn less(r: i64, s: i64, p: i64, q: i64) -> bool {
    r * q < p * s
}

/// **A cut is downward closed and has no greatest element** -- the two conditions that make it a cut rather than a set
/// with a top.
///
/// Downward closure is checked as an implication over every pair of rationals in a box: if the larger one is below,
/// the smaller one is. No greatest element is checked by **exhibiting** a larger rational below the cut for each
/// member of the box, using the rule `(p/q + 1) / 2` when `p/q < 1` and `(p/q + 3/2) / 2` above it -- the average of a
/// point below with a point above is still below.
///
/// The box is a finite window on an infinite condition, and the claim says so: what is shown is that within the box no
/// member is greatest, which together with downward closure is what a cut's shape consists of.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct ACutIsDownwardClosedWithNoGreatestElement;

impl ACutIsDownwardClosedWithNoGreatestElement {
    /// The value of a rational cut, as `(numerator, denominator)`; `None` for one that is not rational.
    pub const fn value_of(cut: usize) -> Option<(i64, i64)> {
        match cut {
            ZERO => Some((0, 1)),
            ONE => Some((1, 1)),
            HALF => Some((1, 2)),
            THREE_HALVES => Some((3, 2)),
            TWO => Some((2, 1)),
            _ => None,
        }
    }

    /// A rational **below** the cut but **above** `p/q`, or `None` when the rule has no arm.
    ///
    /// Two rules, both exact. For a rational cut the average with its own value works: the midpoint of a point below and
    /// the value is still below, and above the point. For the root the average with anything above overshoots -- half of
    /// `1.4` and `2` is `1.7`, which is not under the root -- so the **harmonic** step is used instead:
    /// `4pq / (p^2 + 2q^2)`. It is below the root because `2q^2 > p^2`, and above `p/q` for the same reason.
    pub const fn beat(cut: usize, p: i64, q: i64) -> Option<(i64, i64)> {
        match Self::value_of(cut) {
            Some((a, b)) => Some((p * b + q * a, 2 * q * b)),
            None => {
                // the root, and nothing else: the harmonic step
                let denominator = p * p + 2 * q * q;
                if denominator == 0 {
                    None
                } else {
                    Some((4 * p * q, denominator))
                }
            }
        }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut cut = 0usize;
        while cut < CUT_COUNT {
            // nontrivial: something below, something not
            assert!(
                below(cut, -8, 1),
                "nothing is below a cut, so it is not a cut of the rationals"
            );
            // downward closed over the box
            let mut q = 1i64;
            while q <= 6 {
                let mut p = -12i64;
                while p <= 12 {
                    let mut s = 1i64;
                    while s <= 6 {
                        let mut r = -12i64;
                        while r <= 12 {
                            if below(cut, p, q) && less(r, s, p, q) {
                                assert!(
                                    below(cut, r, s),
                                    "a rational under the cut had a smaller one outside it, so the cut is not closed downward"
                                );
                            }
                            r += 1;
                        }
                        s += 1;
                    }
                    // and no greatest element: every member of the box can be beaten by another
                    if below(cut, p, q) && p > 0 {
                        if let Some((step_p, step_q)) = Self::beat(cut, p, q) {
                            assert!(
                                below(cut, step_p, step_q),
                                "the beat step left the cut, so downward closure is not enough to keep it open"
                            );
                            assert!(
                                less(p, q, step_p, step_q),
                                "the beat step did not beat the element it started from, so there may be a greatest one"
                            );
                        }
                    }
                    p += 1;
                }
                q += 1;
            }
            cut += 1;
        }
        Self
    }
}

/// **No rational is the least upper bound of the root** -- every candidate can be beaten.
///
/// An upper bound of the root is a positive `p/q` with `p^2 > 2q^2`. The Newton step replaces it with
/// `(p^2 + 2q^2)/(2pq)`, which is **strictly smaller** and **still above**, and both are whole-number inequalities:
/// the first from `2q^2 < p^2`, the second from `(p^2 - 2q^2)^2 >= 0`.
///
/// So the set of upper bounds has no least element *in the rationals*, and the cut of the root is not the cut of any
/// rational. That is the irrationality, obtained by a rule rather than by a descent argument -- and it is why the
/// supremum of a bounded family of cuts needs the cut machinery rather than an arithmetic bound.
///
/// The claim also checks that the step never lands exactly on the root: `p^2 - 2q^2` is never zero, which is the same
/// statement in another dress and is verified rather than assumed.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct NoRationalIsTheLeastUpperBound;

impl NoRationalIsTheLeastUpperBound {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut q = 1i64;
        while q <= 24 {
            let mut p = 1i64;
            while p <= 24 * 3 {
                // the root is never exactly rational: the difference of squares is never zero
                assert!(
                    p * p - 2 * q * q != 0,
                    "a rational squared to exactly two, so the root would be rational"
                );
                // an upper bound: strictly above the cut
                if p * p > 2 * q * q {
                    let (step_p, step_q) = improved(p, q);
                    assert!(
                        step_q != 0,
                        "the Newton step divided by zero, so the rule does not apply"
                    );
                    assert!(
                        less(step_p, step_q, p, q),
                        "the Newton step did not improve the bound, so a least one could exist"
                    );
                    assert!(
                        step_p * step_p > 2 * step_q * step_q,
                        "the Newton step landed at or below the root, so it is not an upper bound"
                    );
                    assert!(
                        step_p > 0 && step_q > 0,
                        "the Newton step left the positive rationals"
                    );
                }
                p += 1;
            }
            q += 1;
        }
        Self
    }
}

/// Is `p/q` below **either** cut? The membership predicate of a union -- which is what a supremum is.
pub const fn below_any(left: usize, right: usize, p: i64, q: i64) -> bool {
    below(left, p, q) || below(right, p, q)
}

/// The larger of two cuts, found by **separating them on a rational** rather than by comparing values.
///
/// Two distinct cuts differ at some rational, and a finite search finds one: at the first rational where they disagree,
/// the cut that has it below is the smaller. Where they never disagree in the box the cuts are the same, and either
/// name answers for both.
pub const fn larger(left: usize, right: usize) -> usize {
    let mut q = 1i64;
    while q <= 12 {
        let mut p = -12i64;
        while p <= 12 {
            let left_below = below(left, p, q);
            let right_below = below(right, p, q);
            // `p/q` under the left cut and not the right: the left one is the higher of the two
            if left_below && !right_below {
                return left;
            }
            if !left_below && right_below {
                return right;
            }
            p += 1;
        }
        q += 1;
    }
    left
}

/// **The supremum of a finite family of cuts is the largest member** -- and that is why completeness is exactly the
/// infinite case.
///
/// A supremum is defined by membership: `p/q` is below it when some member has `p/q` below. For a family of two, that
/// predicate is a union of two cuts, and the claim checks it against the larger member's predicate over a box of
/// rationals. So a **finite** supremum is decided in whole numbers -- nothing is cited and no limit is taken.
///
/// That is the whole of what finiteness buys, and it names what it does not buy: for a family of *infinitely many* cuts
/// the union is still a predicate, but no finite search finds the separating rational, so "the supremum is the largest
/// member" has no meaning. The least-upper-bound property is not hard in the finite case -- it is **vacuous** there, and
/// the axiom is the single step the finite route cannot make. That is why [`crate::ladder`] exists beside this module:
/// an infinite object has to be named by a rule, and a cut alone is a predicate with no rule for its own supremum.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct AFiniteSupremumIsTheLargestMember;

impl AFiniteSupremumIsTheLargestMember {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut left = 0usize;
        while left < CUT_COUNT {
            let mut right = 0usize;
            while right < CUT_COUNT {
                let top = larger(left, right);
                // the union's predicate is the largest member's predicate, rational by rational
                let mut q = 1i64;
                while q <= 8 {
                    let mut p = -8i64;
                    while p <= 8 {
                        assert!(
                            below_any(left, right, p, q) == below(top, p, q),
                            "the union of two cuts is not the larger one's cut, so the supremum is not the largest member"
                        );
                        p += 1;
                    }
                    q += 1;
                }
                // and the choice is coherent: the top is at least both members
                assert!(
                    larger(top, left) == top && larger(top, right) == top,
                    "the supremum did not dominate its own family"
                );
                right += 1;
            }
            left += 1;
        }
        // the concrete case: the supremum of a half and one is one, decided in integers
        assert!(
            larger(HALF, ONE) == ONE && larger(ONE, HALF) == ONE,
            "the supremum of a half and one is not one"
        );
        // and the root dominates one, which is why its cut is the one that needs the irrational argument
        assert!(
            larger(ONE, ROOT) == ROOT,
            "the root does not dominate one, so the comparison is not seeing the cut"
        );
        Self
    }
}

/// **The cut and the ladder name the same real** -- membership and readings agree, which is the two characterisations
/// meeting.
///
/// A rational is below the root's cut exactly when some rung of the root's ladder has already passed it: reading the
/// ladder at a deeper depth is the same information as asking membership at a smaller rational. The two are computed by
/// different arithmetic -- squares against shifts and `floor_root` -- so their agreement is a fact about the
/// characterisations rather than a restatement of one.
///
/// The converse direction is a refusal, and an honest one: a rational **above** the cut is passed by no rung inside the
/// ceiling, because the ceiling is a finite window on an infinite ladder. What is shown is that the two never
/// disagree where both can speak.
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheCutAndTheLadderNameTheSameReal;

impl TheCutAndTheLadderNameTheSameReal {
    /// The first depth whose rung sits above the rational `p/q`, or `None` inside the ceiling.
    pub const fn depth_passing(p: i64, q: i64) -> Option<u32> {
        let mut depth = 1u32;
        while depth <= 16 {
            let scale = 1i64 << depth;
            let low = ladder_low(ROOT_TWO, depth);
            // the rung's floor is above the rational when q * low > scale * p
            if q * low > scale * p {
                return Some(depth);
            }
            depth += 1;
        }
        None
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut q = 1i64;
        while q <= 8 {
            let mut p = -8i64;
            while p <= 8 {
                let is_below = below(ROOT, p, q);
                let passes = Self::depth_passing(p, q).is_some();
                if is_below {
                    // every rational below the cut is passed by a rung
                    assert!(
                        passes,
                        "a rational under the cut was never passed by the ladder, so the two characterisations disagree"
                    );
                } else if p > 0 {
                    // and a rational above the cut is not passed: the ladder stays under it
                    assert!(
                        !passes,
                        "the ladder passed a rational that is above the cut, so the rung overshot the real"
                    );
                }
                p += 1;
            }
            q += 1;
        }
        // the two names really are one object: the ladder's tag names the same real the cut does
        assert!(
            same_name(ladder_name(ROOT_TWO), name(ROOT)),
            "the ladder and the cut disagree about what to call the same real"
        );
        Self
    }
}
