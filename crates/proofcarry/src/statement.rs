//! The theorem, written down so the gap is visible.
//!
//! Everything else in this crate is scaffolding around two sentences:
//!
//! ```text
//!   for every N there is a prime p with p > N and p = 1 mod 4
//!   for every N there is a prime p with p > N and p = 3 mod 4
//! ```
//!
//! Those are Dirichlet's theorem at `q = 4`. **This crate does not prove them**, and the
//! point of naming them as a type is that the gap stays visible: what [`crate::progression`]
//! establishes is the *restriction* of these sentences to the bounds the searches reach,
//! which is a different thing and should never be confused with them.
//!
//! # Why say it twice
//!
//! It is easy for a project like this one to drift into implying it has proved the theorem,
//! because every individual gate is true and each one is adjacent to the statement. Writing
//! the statement down, and giving it a [`PROVED`] flag that is `false`, makes that drift a
//! compile-time-visible fact rather than a matter of careful reading.

/// The theorem, as a type: primes without end in one residue class.
///
/// The parameter is the class. There is no `witness()` and no `Claim` impl, because there is
/// nothing here for the compiler to discharge — and adding a gate that always passes would be
/// the sort of quiet overclaim the rest of the crate keeps an eye out for.
///
/// ```
/// use proofcarry::statement::{InfinitelyMany, PROVED};
///
/// // the sentence we are following along with
/// let theorem = InfinitelyMany::<3>;
/// assert!(!theorem.is_proved());
/// assert!(!PROVED);
/// assert!(theorem.says().contains("for every bound"));
/// ```
pub struct InfinitelyMany<const REMAINDER: usize>;

impl<const REMAINDER: usize> InfinitelyMany<REMAINDER> {
    /// The sentence.
    pub const fn says(&self) -> &'static str {
        "for every bound there is a prime above it in this residue class"
    }

    /// Whether this crate proves it. It does not.
    pub const fn is_proved(&self) -> bool {
        false
    }

    /// What we prove instead: the same sentence, up to a bound.
    pub const fn restricted_to(&self, bound: usize) -> Restricted<REMAINDER> {
        Restricted { bound }
    }
}

/// The restriction we *do* establish: every bound below `bound` has its prime.
///
/// This is exactly [`crate::progression::ProgressesEverywhere`], named in the same vocabulary
/// as the theorem so the two can be compared side by side.
///
/// ```
/// use proofcarry::statement::InfinitelyMany;
///
/// let ours = InfinitelyMany::<1>.restricted_to(200);
/// assert_eq!(ours.bound(), 200);
/// assert!(ours.says().contains("below"));
/// ```
pub struct Restricted<const REMAINDER: usize> {
    bound: usize,
}

impl<const REMAINDER: usize> Restricted<REMAINDER> {
    /// The bound the search reached.
    pub const fn bound(&self) -> usize {
        self.bound
    }

    /// The sentence.
    pub const fn says(&self) -> &'static str {
        "every bound below this one has a prime above it in this residue class"
    }

    /// Whether this crate establishes it. It does.
    pub const fn is_proved(&self) -> bool {
        true
    }
}

impl<const REMAINDER: usize> Copy for Restricted<REMAINDER> {}
impl<const REMAINDER: usize> Clone for Restricted<REMAINDER> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Whether the theorem itself is proved here. It is not.
pub const PROVED: bool = false;

/// The two sentences, in plain words, for printing.
#[cfg(feature = "std")]
pub fn report() -> String {
    let mut out = String::new();
    for remainder in [1usize, 3] {
        out.push_str(&format!(
            "for every N there is a prime p > N with p = {remainder} mod 4   [not proved here]\n"
        ));
    }
    out
}
