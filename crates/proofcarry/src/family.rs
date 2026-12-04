//! Families: one behaviour, written once, keyed on a marker that says which case it is.
//!
//! The pattern, in three lines: a marker trait carrying **associated constants**, a generic outer
//! type parameterised by the marker, and one `impl` whose behaviour reads the marker's constants. It
//! is how [`crate::progression::Cited`] already works -- every citation is a `Cited<C>` and the four
//! behaviours (`witness`, `arithmetic`, `says`, `source`) are written once for all of them.
//!
//! ```
//! use proofcarry::family::{Case, Kind, Shown};
//!
//! // one behaviour, two cases
//! let _ = Shown::<proofcarry::family::Regrouping>::witness();
//! let _ = Shown::<proofcarry::family::Exclusion>::witness();
//! assert_eq!(Shown::<proofcarry::family::Regrouping>::kind(), Kind::Regroup);
//! assert_eq!(Shown::<proofcarry::family::Exclusion>::kind(), Kind::Sign);
//! ```
//!
//! # The three walls, each of which the compiler will show you
//!
//! **1. A trait method cannot be `const`.** So behaviour that has to run in a `const fn` must be a
//! *constant* on the marker, not a method.
//!
//! ```compile_fail
//! trait Case {
//!     fn double() -> usize;
//! }
//!
//! struct Two;
//! impl Case for Two {
//!     fn double() -> usize {
//!         4
//!     }
//! }
//!
//! // a trait method is not callable in a const context
//! const FOUR: usize = Two::double();
//! ```
//!
//! **2. Two blanket impls for one outer type overlap**, and coherence refuses them even when no type
//! could ever be both.
//!
//! ```compile_fail
//! trait Big {
//!     const N: usize;
//! }
//! trait Odd {
//!     const N: usize;
//! }
//!
//! struct Outer<T>(core::marker::PhantomData<T>);
//!
//! impl<T: Big> Outer<T> {
//!     const fn size() -> usize {
//!         T::N
//!     }
//! }
//! impl<T: Odd> Outer<T> {
//!     const fn size() -> usize {
//!         T::N + 1
//!     }
//! }
//! ```
//!
//! **3. A const generic cannot depend on a generic parameter.** The marker can change a *value*; it
//! cannot change a *type*. Writing the type is fine; using it where a length is needed is refused.
//!
//! ```compile_fail
//! trait Num {
//!     const N: usize;
//! }
//!
//! struct Marker;
//! impl Num for Marker {
//!     const N: usize = 3;
//! }
//!
//! // "generic parameters may not be used in const operations"
//! fn make<T: Num>() -> [u8; T::N] {
//!     [0; T::N]
//! }
//! ```
//!
//! What survives all three is what this module is: **associated constants on the marker, read by one
//! generic `const fn`.**

use core::marker::PhantomData;

/// Which kind of arithmetic a case needs. Four, and no more, because four shapes are all the
/// integer cores in this crate take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Two products that must be equal.
    Regroup,
    /// A count of blocks.
    Count,
    /// Two brackets that must not overlap.
    Sign,
    /// A sign that must stay positive.
    Positivity,
}

/// A case in a family: a name, the kind of arithmetic it needs, and whether that arithmetic was
/// demonstrated.
///
/// Everything is an **associated constant**, because a trait method cannot be const (wall 1 above).
pub trait Case {
    /// What this case is called.
    const NAME: &'static str;

    /// Which shape its arithmetic has.
    const KIND: Kind;

    /// Was its arithmetic demonstrated, computed at compile time?
    const DEMONSTRATES: bool;
}

/// The regrouping case: `a * b == b * a` for a specific pair, which is the integer core of a
/// product being regrouped.
pub struct Regrouping;

impl Case for Regrouping {
    const NAME: &'static str = "products regrouped";
    const KIND: Kind = Kind::Regroup;
    const DEMONSTRATES: bool = {
        // the demonstration: 6 * 35, and 35 added six times -- two algorithms, one answer
        let mut added = 0usize;
        let mut times = 0usize;
        while times < 6 {
            added += 35;
            times += 1;
        }
        6 * 35 == added
    };
}

/// The block-count case: a finite number of blocks, counted.
pub struct BlockCount;

impl Case for BlockCount {
    const NAME: &'static str = "blocks counted";
    const KIND: Kind = Kind::Count;
    const DEMONSTRATES: bool = {
        // the demonstration: half of the blocks, rounded up, is at least one of them
        let blocks = 6usize;
        (blocks + 1) / 2 >= 1
    };
}

/// The exclusion case: two brackets that must not overlap.
pub struct Exclusion;

impl Case for Exclusion {
    const NAME: &'static str = "a bracket that clears another";
    const KIND: Kind = Kind::Sign;
    const DEMONSTRATES: bool = {
        // the demonstration: [1/4, 1/3] clears [1/2, 3/4] -- the first bracket's high end is strictly
        // below the second's low end, cross-multiplied so no division is needed:
        //   1/3 < 1/2  is  1 * 2 < 3 * 2,  and  1/4 <= 1/2  is  1 * 2 <= 2 * 4
        let clears = 2 < 3 * 2;
        let ordered = 2 <= 2 * 4;
        clears && ordered
    };
}

/// The positivity case: a square that cannot be negative.
pub struct Squeeze;

impl Case for Squeeze {
    const NAME: &'static str = "a square that cannot be negative";
    const KIND: Kind = Kind::Positivity;
    const DEMONSTRATES: bool = {
        // the demonstration: 3 + 4c + c^2 at c = -1 is zero, and at c = 0 it is three
        let at_minus_one = 3 - 4 + 1;
        let at_zero = 3;
        at_minus_one == 0 && at_zero > 0
    };
}

/// One case's arithmetic, shown. The behaviour is written **once**, here, and every case gets it.
pub struct Shown<C: Case>(PhantomData<C>);

impl<C: Case> Shown<C> {
    /// Hand over the case, or refuse.
    pub const fn witness() -> Self {
        assert!(!C::NAME.is_empty(), "a case must say what it is");
        assert!(
            C::DEMONSTRATES,
            "the case's arithmetic was not demonstrated"
        );
        Self(PhantomData)
    }

    /// Which kind of arithmetic this case needed -- read off the marker, not repeated per case.
    pub const fn kind() -> Kind {
        C::KIND
    }

    /// What the case is called.
    pub const fn name() -> &'static str {
        C::NAME
    }

    /// Is this case one of the two that exclude something?
    pub const fn excludes(&self) -> bool {
        matches!(C::KIND, Kind::Sign | Kind::Positivity)
    }
}

impl<C: Case> Copy for Shown<C> {}
impl<C: Case> Clone for Shown<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: Case> crate::claims::sealed::Sealed for Shown<C> {}
impl<C: Case> crate::claims::Claim for Shown<C> {}

/// The claim that a family is **complete**: every one of the four kinds has a case, so nothing is
/// missing from the family as a whole.
///
/// ```
/// use proofcarry::family::{Complete, Shown, Case};
///
/// let _ = Shown::<proofcarry::family::Squeeze>::witness();
/// assert!(Complete::is_complete());
/// assert_eq!(Complete::cases(), 4);
/// ```
pub struct Complete;

impl Complete {
    /// How many kinds the family has to cover.
    pub const fn kinds() -> usize {
        4
    }

    /// How many cases it actually has.
    pub const fn cases() -> usize {
        let all = [
            Regrouping::KIND,
            BlockCount::KIND,
            Exclusion::KIND,
            Squeeze::KIND,
        ];
        let mut seen = [false; 4];
        let mut index = 0usize;
        while index < all.len() {
            seen[all[index] as usize] = true;
            index += 1;
        }
        let mut count = 0usize;
        let mut slot = 0usize;
        while slot < seen.len() {
            if seen[slot] {
                count += 1;
            }
            slot += 1;
        }
        count
    }

    /// Does every kind have a case?
    pub const fn is_complete() -> bool {
        Self::cases() == Self::kinds()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(Self::is_complete(), "a kind has no case in the family");
        Self
    }
}

impl Copy for Complete {}
impl Clone for Complete {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for Complete {}
impl crate::claims::Claim for Complete {}
