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
    /// Nothing should supply it, and assuming it is a mistake.
    Never,
}

impl Supplier {
    /// The name, for printing.
    pub const fn name(self) -> &'static str {
        match self {
            Supplier::Arithmetic => "arithmetic",
            Supplier::Citation => "citation",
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
        Demand::Completeness => Supplier::Citation,
        Demand::InfiniteSum => Supplier::Citation,
        Demand::DecimalTabulation => Supplier::Never,
        Demand::DecidableEquality => Supplier::Never,
    }
}

/// Why a row is answered the way it is.
pub const fn reason(demand: Demand) -> &'static str {
    match demand {
        Demand::OrderedField => "Ratio compares by cross-multiplication, exactly, in integers",
        Demand::Density => "Bracket holds two rationals and contains decides what lies between",
        Demand::Completeness => "a least upper bound is a theorem about the reals, not arithmetic",
        Demand::InfiniteSum => "monotone convergence, which is completeness in another dress",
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
/// use proofcarry::real::{Demand, Supplier, AnsweredBy};
///
/// // ordering is ours
/// let _ = AnsweredBy::<0, 0>::witness();
/// // completeness is not
/// let _ = AnsweredBy::<2, 1>::witness();
/// ```
///
/// ```compile_fail
/// use proofcarry::real::{AnsweredBy};
/// // completeness is cited, not computed — index 1 is `Citation`
/// const WRONG: AnsweredBy<2, 0> = AnsweredBy::<2, 0>::witness();
/// ```
pub struct AnsweredBy<const DEMAND: usize, const SUPPLIER: usize>;

impl<const DEMAND: usize, const SUPPLIER: usize> AnsweredBy<DEMAND, SUPPLIER> {
    /// Hand over the row and the supplier, or refuse.
    pub const fn witness() -> Self {
        assert!(DEMAND < DEMANDS.len(), "there is no such demand");
        let claimed = match SUPPLIER {
            0 => Supplier::Arithmetic,
            1 => Supplier::Citation,
            _ => Supplier::Never,
        };
        let actual = supplier(DEMANDS[DEMAND]);
        assert!(
            matches!(
                (claimed, actual),
                (Supplier::Arithmetic, Supplier::Arithmetic)
                    | (Supplier::Citation, Supplier::Citation)
                    | (Supplier::Never, Supplier::Never)
            ),
            "that demand is not answered that way"
        );
        Self
    }
}

impl<const DEMAND: usize, const SUPPLIER: usize> Copy for AnsweredBy<DEMAND, SUPPLIER> {}
impl<const DEMAND: usize, const SUPPLIER: usize> Clone for AnsweredBy<DEMAND, SUPPLIER> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const DEMAND: usize, const SUPPLIER: usize> crate::claims::sealed::Sealed
    for AnsweredBy<DEMAND, SUPPLIER>
{
}
impl<const DEMAND: usize, const SUPPLIER: usize> crate::claims::Claim
    for AnsweredBy<DEMAND, SUPPLIER>
{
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

/// How many rows this crate pays for itself, and how many it cites.
pub const ARITHMETIC_ROWS: usize = 2;
/// See [`ARITHMETIC_ROWS`].
pub const CITATION_ROWS: usize = 2;
/// See [`ARITHMETIC_ROWS`].
pub const NEVER_ROWS: usize = 2;
