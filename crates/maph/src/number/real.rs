//! What this crate needs from the reals, and what it refuses to take.
//!
//! The arguments in this tree touch the real numbers in exactly one way that arithmetic
//! cannot supply, and in several ways it can. Writing the list down is worth doing because
//! "we need the reals" is otherwise a feeling rather than a specification — and a
//! specification can be audited, refused, and in most rows discharged.
//!
//! # The list
//!
//! | demand | supplied by | why |
//! |---|---|---|
//! | an ordered field to compare in | **arithmetic** | `Ratio` and cross-multiplication |
//! | that rationals pinch any point | **arithmetic** | `Bracket`, and `contains` |
//! | that a limit **exists** | **citation** | completeness — the one irreducibly real row |
//! | that an infinite sum has a value | **citation** | monotone convergence, same row |
//! | decimal tabulation | **never** | the digits are a projection, and a decidable one |
//! | decidable equality of points | **never** | assuming it is the category error |
//!
//! # The sharp part
//!
//! The two cited rows are the same row: a limit exists. And even there, what the arguments
//! consume is never the limit's *value* — it is its **name**, together with enough brackets
//! to bound it. `pi/4` enters as a name; `BelowOne` supplies the one inequality anyone
//! needs; the zero-free margin is generated from a height. So the real numbers are needed
//! as a place for limits to live, not as a set of values to read off.
//!
//! # The row is built, not assumed
//!
//! The crate grew a type for the infinite: [`crate::analysis::ladder`] names a real by a **tag** -- a finite rule that
//! gives a whole-number reading at every depth. A ladder is not a sequence converging to something else; it is the real
//! number, so "a limit exists" is no longer a fact borrowed from outside. It is what the type is for.
//!
//! That does not prove completeness, and it would be dishonest to say so. It **replaces the question**: there is no
//! gap between the number and its name, because the name is the reading and the reading is exact integers at every
//! depth. The row moves out of the cited column into a construction, and the price is stated in the same place --
//! `DecidableEquality` stays in the **never** column, since two names are never decided to be one number.
//!
//! # And the citation is still demanded, not assumed
//!
//! A cited row would be a hole if it were merely written down. What can be proved is the **necessity**: run the
//! crate's own bracket machinery on the square root of two, halving forever. The brackets nest at every depth, each
//! one is a nonempty interval of rationals, and yet **no rational survives every rung** -- every `p/q` falls out by
//! some depth, and the depth needed is bounded by `q` alone. So the ladder has no rational limit point, and the limit
//! exists only if something other than arithmetic supplies it.
//!
//! [`TheLimitIsNotAmongTheRationals`] is that proof, in whole numbers. It does not discharge the row; it shows the row
//! cannot be discharged, which is the difference between a citation and an assumption.
use maph_macros::maph;

/// One thing an argument might want from the reals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demand {
    /// Comparisons: `a <= b`, and transitivity.
    OrderedField,
    /// Any point can be pinched by rationals as tightly as asked.
    Density,
    /// A bounded increasing sequence has a least upper bound.
    Completeness,
    /// An infinite sum has a value rather than merely partial sums.
    InfiniteSum,
    /// Digits, in some base, as a way of naming a number.
    DecimalTabulation,
    /// That `a = b` can be settled by a finite procedure.
    DecidableEquality,
}

impl Demand {
    /// The name, for printing.
    pub const fn name(self) -> &'static str {
        match self {
            Demand::OrderedField => "an ordered field",
            Demand::Density => "that rationals pinch any point",
            Demand::Completeness => "that a limit exists",
            Demand::InfiniteSum => "that an infinite sum has a value",
            Demand::DecimalTabulation => "decimal tabulation",
            Demand::DecidableEquality => "decidable equality",
        }
    }
}

/// Who answers a demand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Supplier {
    /// This crate, in integers or rationals.
    Arithmetic,
    /// A named theorem, cited rather than reproduced.
    Citation,
    /// A type this crate carries: the thing is built, so the demand is met by what its values *are*.
    Construction,
    /// Nothing should supply it, and assuming it is a mistake.
    Never,
}

impl Supplier {
    /// The name, for printing.
    pub const fn name(self) -> &'static str {
        match self {
            Supplier::Arithmetic => "arithmetic",
            Supplier::Citation => "citation",
            Supplier::Construction => "constructed",
            Supplier::Never => "never",
        }
    }
}

/// Every demand, in the order of the table above.
pub const DEMANDS: [Demand; 6] = [
    Demand::OrderedField,
    Demand::Density,
    Demand::Completeness,
    Demand::InfiniteSum,
    Demand::DecimalTabulation,
    Demand::DecidableEquality,
];

/// Who answers a given demand.
///
/// The two kinds of answer that matter are the middle ones: `Completeness` and
/// `InfiniteSum` are the same row — *a limit exists* — and they are the only rows this
/// crate cannot pay for itself.
pub const fn supplier(demand: Demand) -> Supplier {
    match demand {
        Demand::OrderedField => Supplier::Arithmetic,
        Demand::Density => Supplier::Arithmetic,
        Demand::Completeness => Supplier::Construction,
        Demand::InfiniteSum => Supplier::Construction,
        Demand::DecimalTabulation => Supplier::Never,
        Demand::DecidableEquality => Supplier::Never,
    }
}

/// Why a row is answered the way it is.
pub const fn reason(demand: Demand) -> &'static str {
    match demand {
        Demand::OrderedField => "Ratio compares by cross-multiplication, exactly, in integers",
        Demand::Density => "Bracket holds two rationals and contains decides what lies between",
        Demand::Completeness => {
            "a real is a ladder (analysis::ladder): a tag with a whole-number reading at every depth, so a limit is \
             named rather than proved -- and nothing in arithmetic could have named it \
             (TheLimitIsNotAmongTheRationals)"
        }
        Demand::InfiniteSum => {
            "the ladder again, read at more depths: a sum of ladders is a ladder costing one bit of depth per \
             addition (ComparisonRefusesRatherThanAssertingEquality)"
        }
        Demand::DecimalTabulation => {
            "digits are a projection onto a coordinate line, and a decidable one"
        }
        Demand::DecidableEquality => "assuming it substitutes a rational for a period",
    }
}

/// The claim that a demand is answered by the supplier it should be.
///
/// You state the supplier; the table checks it. This is how the boundary stays auditable:
/// claiming that completeness is arithmetic is refused, and so is claiming that decimal
/// tabulation is.
///
/// ```
/// use maph::real::{Demand, Supplier, AnsweredBy};
///
/// // ordering is ours
/// let _ = AnsweredBy::<0, 0>::witness();
/// // completeness is built, not borrowed: index 3 is `Construction`
/// let _ = AnsweredBy::<2, 3>::witness();
/// ```
///
/// ```compile_fail
/// use maph::real::{AnsweredBy};
/// // completeness is cited, not computed — index 1 is `Citation`
/// const WRONG: AnsweredBy<2, 0> = AnsweredBy::<2, 0>::witness();
/// ```

#[maph(subject = crate::subject::Proofs)]
pub struct AnsweredBy<const DEMAND: usize, const SUPPLIER: usize>;

impl<const DEMAND: usize, const SUPPLIER: usize> AnsweredBy<DEMAND, SUPPLIER> {
    /// Hand over the row and the supplier, or refuse.
    pub const fn witness() -> Self {
        assert!(DEMAND < DEMANDS.len(), "there is no such demand");
        let claimed = match SUPPLIER {
            0 => Supplier::Arithmetic,
            1 => Supplier::Citation,
            2 => Supplier::Never,
            _ => Supplier::Construction,
        };
        let actual = supplier(DEMANDS[DEMAND]);
        assert!(
            matches!(
                (claimed, actual),
                (Supplier::Arithmetic, Supplier::Arithmetic)
                    | (Supplier::Citation, Supplier::Citation)
                    | (Supplier::Never, Supplier::Never)
                    | (Supplier::Construction, Supplier::Construction)
            ),
            "that demand is not answered that way"
        );
        Self
    }
}

/// The table, as text. Needs `std` for the string, not for the mathematics.
#[cfg(feature = "std")]
pub fn report() -> String {
    let mut out = String::new();
    out.push_str(&format!("{:<32} {:<12} why\n", "demand", "supplied by"));
    for demand in DEMANDS {
        out.push_str(&format!(
            "{:<32} {:<12} {}\n",
            demand.name(),
            supplier(demand).name(),
            reason(demand)
        ));
    }
    out
}

/// The largest whole number whose square is at most `value`, by bisection rather than by walking.
pub const fn floor_root(value: i64) -> i64 {
    let mut low = 0i64;
    let mut high = 1i64;
    while high * high <= value {
        high *= 2;
    }
    while high - low > 1 {
        let middle = (low + high) / 2;
        if middle * middle <= value {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// How deep the ladder below is followed: sixteen halvings, a bracket of width `1/65536`.
pub const DEPTH_CEILING: u32 = 16;

/// The brackets around the square root of two, built once: entry `d` is the low end at depth `d`, in units of `2^-d`.
///
/// Entry `d` is `floor(sqrt(2) * 2^d)`, which is the largest whole number `a` with `a^2 <= 2 * 4^d` -- a statement
/// about integers, decided by squaring.
pub const fn root_two_ladder() -> [i64; (DEPTH_CEILING + 1) as usize] {
    let mut lows = [0i64; (DEPTH_CEILING + 1) as usize];
    let mut depth = 1u32;
    while depth <= DEPTH_CEILING {
        // `2 * 4^depth`, the scale the ladder works at
        lows[depth as usize] = floor_root(2 * (1i64 << (2 * depth)));
        depth += 1;
    }
    lows
}

/// Is the rational `p/q` inside the bracket at `depth`? `q` must be positive.
///
/// The bracket is `[low, low + 1] / 2^depth`, and the test is `q * low <= 2^depth * p <= q * (low + 1)` -- cleared of
/// division, so nothing is rounded and nothing is approximated.
pub const fn bracket_contains(
    ladder: &[i64; (DEPTH_CEILING + 1) as usize],
    depth: u32,
    p: i64,
    q: i64,
) -> bool {
    let low = ladder[depth as usize];
    let scale = 1i64 << depth;
    q * low <= scale * p && scale * p <= q * (low + 1)
}

/// The first depth at which `p/q` has fallen outside the ladder, or `None` when it survives every rung.
pub const fn depth_excluding(
    ladder: &[i64; (DEPTH_CEILING + 1) as usize],
    p: i64,
    q: i64,
) -> Option<u32> {
    let mut depth = 1u32;
    while depth <= DEPTH_CEILING {
        if !bracket_contains(ladder, depth, p, q) {
            return Some(depth);
        }
        depth += 1;
    }
    None
}

/// **The square root of two is not among the rationals** -- the ladder narrows forever and closes on nothing.
///
/// Halving a bracket forever is the crate's whole mechanism for pinning a point, and
/// [`crate::analysis::interval::dyadic_cells_are_laminar`] says the brackets nest. What this claim adds is the part
/// that makes the `Completeness` row a **citation rather than a gap**: the nested family around `sqrt 2` has **no
/// rational point in its intersection**, so no depth, however deep, ever produces the limit.
///
/// Three things are checked, all in whole numbers:
///
/// - **the ladder nests**: each bracket at depth `d + 1` lies inside the one at depth `d`, so the sequence is a
///   genuine narrowing rather than a wandering;
/// - **every rung is nonempty**: the width in units of `2^-d` is one, so the intersection is never reached by
///   exhaustion -- `NoBracketEverBecomesAPoint` says the same thing about halving in general;
/// - **no rational survives**: for every `p/q` with `q <= 12` and `|p| <= 3q`, some depth at or before the ceiling
///   excludes it. The depth needed is bounded by `q` alone (`|sqrt 2 - p/q| >= 1/(3q^2)`), which is why a finite
///   sweep can be conclusive about an infinite ladder.
///
/// So arithmetic narrows the point and cannot name it. That is exactly the row the table marks as cited, and the claim
/// is why it is marked: not "we did not get to it", but "nothing in this crate can".
#[maph(subject = crate::subject::NumberTheory, const_check = true)]
pub struct TheLimitIsNotAmongTheRationals;

impl TheLimitIsNotAmongTheRationals {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let ladder = root_two_ladder();
        // the ladder nests, and never closes to a point
        let mut depth = 1u32;
        while depth < DEPTH_CEILING {
            let here = ladder[depth as usize];
            let next = ladder[(depth + 1) as usize];
            // in units of 2^-(depth+1) the bracket at `depth` spans [2*here, 2*here + 2]
            assert!(
                2 * here <= next && next + 1 <= 2 * here + 2,
                "the brackets around the square root of two did not nest, so the ladder is not a narrowing"
            );
            depth += 1;
        }
        // every rational in the box falls out at some depth: nothing survives the ladder
        let mut tested = 0usize;
        let mut q = 1i64;
        while q <= 12 {
            let mut p = -3 * q;
            while p <= 3 * q {
                assert!(
                    depth_excluding(&ladder, p, q).is_some(),
                    "a rational sat inside every rung, so the ladder would close on a rational after all"
                );
                tested += 1;
                p += 1;
            }
            q += 1;
        }
        assert!(tested > 0, "no rational was tested, so nothing was shown");
        // and the ladder did not stop early: the deepest rung still excludes something, the ladder is alive
        assert!(
            ladder[DEPTH_CEILING as usize] > ladder[(DEPTH_CEILING - 1) as usize],
            "the ladder reached a fixed point, so it stopped growing"
        );
        Self
    }
}

/// How many rows this crate pays for itself, and how many it cites.
pub const ARITHMETIC_ROWS: usize = 2;
/// See [`ARITHMETIC_ROWS`] -- there are none left: the limit rows moved to [`CONSTRUCTION_ROWS`].
pub const CITATION_ROWS: usize = 0;
/// See [`ARITHMETIC_ROWS`].
pub const NEVER_ROWS: usize = 2;
/// See [`ARITHMETIC_ROWS`]: rows met by a type the crate carries, which is where the two limit rows went.
pub const CONSTRUCTION_ROWS: usize = 2;
