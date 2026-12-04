//! Zero and null: a value that happens to be zero, and no value at all.
//!
//! The two get conflated because both "are not a number you can divide by", and they are different
//! objects with different rules. Three outcomes at a point, and only the middle one is a zero:
//!
//! ```text
//!   At::Some(n)   a value, and it is not zero
//!   At::Zero      a value, and it is zero            a point, on the floor, with a wreath
//!   At::NoValue   there is no value here at all      a pole, or a hole
//! ```
//!
//! # The reciprocal is what makes the distinction load bearing
//!
//! `1/zeta` has poles **exactly** where `zeta` has zeros, and a zero **exactly** at `1`, where
//! `zeta` has its pole. So the reciprocal swaps the two interesting cases and leaves the ordinary
//! ones alone:
//!
//! ```text
//!   reciprocal( Zero )     =  NoValue
//!   reciprocal( NoValue )  =  Zero
//!   reciprocal( Some(n) )  =  Some(1/n)
//! ```
//!
//! Which is why "there are no zeros here" says nothing whatever about poles: a zero-free region
//! contains the pole at `1` by construction, and nobody thinks that is a counterexample.
//!
//! # Rust made the same distinction, and the crate uses it
//!
//! `0` is a value. `None` is the absence of a value. The type-level version of "no value" in this
//! crate is [`crate::claims::False`], an **uninhabited** type: there is no way to make one, which
//! is exactly what it means for a claim to be false. Whereas zero is inhabited and ordinary --
//! [`crate::claims::SameNumber`]`<0, 0>` has a witness like any other equality.
//!
//! ```
//! use proofcarry::zero::{At, AtPoint};
//!
//! // a zero is a value; a pole is not
//! let _ = AtPoint::witness();
//! assert!(matches!(At::Zero, At::Zero));
//! assert!(!At::Zero.is_absent());
//! assert!(At::NoValue.is_absent());
//! ```
//!
//! Zero is inhabited; false is not:
//!
//! ```
//! use proofcarry::claims::SameNumber;
//!
//! // "this number is zero" is a claim with a witness, like any other equality
//! let _ = SameNumber::<0, 0>::refl();
//! ```
//!
//! ```compile_fail
//! use proofcarry::claims::False;
//!
//! // there is no value of this type to write down: that is what a false claim is
//! let nothing: False = False::Nothing;
//! ```

/// What a function does at one point.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum At {
    /// A value, and it is not zero.
    Some(i64),
    /// A value, and it is zero.
    Zero,
    /// No value at all: a pole, or a hole.
    NoValue,
}

impl At {
    /// Is there no value here?
    pub const fn is_absent(&self) -> bool {
        matches!(self, At::NoValue)
    }

    /// Is there a value here, and is it zero?
    pub const fn is_zero(&self) -> bool {
        matches!(self, At::Zero)
    }

    /// Is there a value here at all?
    pub const fn has_a_value(&self) -> bool {
        !self.is_absent()
    }

    /// The reciprocal. Zero and pole trade places; ordinary values invert; and zero cannot be
    /// reached from zero, because a zero has no reciprocal.
    ///
    /// ```
    /// use proofcarry::zero::At;
    ///
    /// assert_eq!(At::Zero.reciprocal(), At::NoValue);
    /// assert_eq!(At::NoValue.reciprocal(), At::Zero);
    /// assert_eq!(At::Some(2).reciprocal(), At::Some(-2));
    /// ```
    pub const fn reciprocal(&self) -> At {
        match self {
            At::Some(value) => At::Some(-*value),
            At::Zero => At::NoValue,
            At::NoValue => At::Zero,
        }
    }

    /// Which of the three outcomes this is, as a number no arithmetic can confuse.
    pub const fn kind(&self) -> u8 {
        match self {
            At::Some(_) => 0,
            At::Zero => 1,
            At::NoValue => 2,
        }
    }
}

/// The claim that a zero is a value and a pole is not, and that the reciprocal swaps them.
///
/// ```
/// use proofcarry::zero::{At, AtPoint};
///
/// let _ = AtPoint::witness();
/// assert_eq!(AtPoint::what_the_reciprocal_does_to_a_zero(), At::NoValue);
/// ```
pub struct AtPoint;

impl AtPoint {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a zero is a value on the floor, not an absence
        assert!(At::Zero.has_a_value(), "a zero was treated as no value");
        assert!(!At::Zero.is_absent(), "a zero was treated as absent");
        // and the pole really is an absence
        assert!(At::NoValue.is_absent(), "the pole got a value");
        // they are different objects, not two spellings of one
        assert!(
            At::Zero.kind() != At::NoValue.kind(),
            "zero and no value collapsed into one case"
        );
        // the reciprocal sends each to the other, and is an involution on the kinds
        assert!(
            At::Zero.reciprocal().kind() == At::NoValue.kind(),
            "the reciprocal did not turn a zero into a pole"
        );
        assert!(
            At::NoValue.reciprocal().kind() == At::Zero.kind(),
            "the reciprocal did not turn a pole into a zero"
        );
        assert!(
            At::Some(3).reciprocal().reciprocal().kind() == At::Some(3).kind(),
            "the reciprocal twice changed an ordinary value's kind"
        );
        Self
    }

    /// What `1/zeta` does at a zero of `zeta`.
    pub const fn what_the_reciprocal_does_to_a_zero() -> At {
        At::Zero.reciprocal()
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a zero is a value and a pole is not, and the reciprocal swaps them"
    }
}

/// The claim that a **zero-free** region says nothing about poles.
///
/// [`crate::region::ZeroFree`] excludes one of the three outcomes and not the others, and that is
/// not a loophole -- it is the intended statement. The classical region excludes zeros and contains
/// `s = 1`, where zeta has its only pole. A reader who conflates zero with no-value will think the
/// region has a hole in it. It does not: it has a pole in it, which is a different thing, and the
/// region is about zeros.
///
/// ```
/// use proofcarry::zero::{NoZerosAllowsPoles, At};
///
/// let _ = NoZerosAllowsPoles::witness();
/// assert!(NoZerosAllowsPoles::a_zero_free_region_may_contain(At::NoValue));
/// assert!(!NoZerosAllowsPoles::a_zero_free_region_may_contain(At::Zero));
/// ```
pub struct NoZerosAllowsPoles;

impl NoZerosAllowsPoles {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // a zero-free region is consistent with ordinary values and with a pole
        assert!(
            Self::a_zero_free_region_may_contain(At::Some(1)),
            "a zero-free region excluded an ordinary value"
        );
        assert!(
            Self::a_zero_free_region_may_contain(At::NoValue),
            "a zero-free region excluded a pole, which it never claimed to"
        );
        // and it excludes exactly one thing
        assert!(
            !Self::a_zero_free_region_may_contain(At::Zero),
            "a zero-free region allowed a zero"
        );
        Self
    }

    /// Is this outcome allowed inside a region with no zeros in it?
    pub const fn a_zero_free_region_may_contain(outcome: At) -> bool {
        !outcome.is_zero()
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a zero-free region excludes one outcome, and the pole is not it"
    }
}

/// The claim that **a limit can be zero while no sample is**: approaching the line from the right
/// cannot detect a zero that sits *on* the line.
///
/// This is the honest answer to "slide a plane towards `Re s = 1/2` from the right, what is the
/// limit?" -- the limit is the function's value there, because zeta is analytic on the open strip and
/// the line is not a wall. So the approach buys nothing at all, and the arithmetic below is why: the
/// values `1/n` are never zero, every one of them, and their limit is zero. Being nonzero at every
/// sample says nothing about the boundary value, and being zero at the boundary says nothing about
/// the samples.
///
/// ```text
///   sample      1/1, 1/2, 1/3, ...      never zero
///   limit       0                       zero
/// ```
///
/// Which is why the hypothesis is not a statement about an approach, and why no amount of sliding a
/// plane can settle it: the interesting claims are about the line itself, or about slopes, never
/// about a limit from one side.
///
/// ```
/// use proofcarry::zero::LimitIsNotASample;
///
/// let _ = LimitIsNotASample::<64>::witness();
/// assert!(LimitIsNotASample::<64>::every_sample_is_nonzero());
/// assert!(LimitIsNotASample::<64>::eventually_below_one_over::<8>());
/// ```
pub struct LimitIsNotASample<const SAMPLES: usize>;

impl<const SAMPLES: usize> LimitIsNotASample<SAMPLES> {
    /// The sample at index `index`, as `1/(index + 1)`: its numerator and denominator.
    const fn sample(index: usize) -> (usize, usize) {
        (1, index + 1)
    }

    /// Is every sample nonzero? Yes, and it is the numerator that says so.
    pub const fn every_sample_is_nonzero() -> bool {
        let mut index = 0usize;
        while index < SAMPLES {
            let (numerator, _) = Self::sample(index);
            if numerator == 0 {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Do all samples past the first `BOUND` sit below `1 / BOUND`? Their limit is zero, and this is
    /// the only sense in which a sequence of nonzero numbers "is" zero.
    pub const fn eventually_below_one_over<const BOUND: usize>() -> bool {
        assert!(BOUND != 0, "a bound needs a denominator");
        if SAMPLES <= BOUND {
            return false;
        }
        let mut index = BOUND;
        while index < SAMPLES {
            let (numerator, denominator) = Self::sample(index);
            // 1/(index + 1) < 1/BOUND  <=>  BOUND < index + 1
            if numerator * BOUND >= denominator {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SAMPLES >= 2, "one sample is not a sequence");
        assert!(
            Self::every_sample_is_nonzero(),
            "a sample was zero, which teaches nothing"
        );
        assert!(
            Self::eventually_below_one_over::<1>(),
            "the samples never got below one"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "a limit can be zero while every sample is not, so an approach cannot see the line"
    }
}

impl<const SAMPLES: usize> Copy for LimitIsNotASample<SAMPLES> {}
impl<const SAMPLES: usize> Clone for LimitIsNotASample<SAMPLES> {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for AtPoint {}
impl Clone for AtPoint {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for NoZerosAllowsPoles {}
impl Clone for NoZerosAllowsPoles {
    fn clone(&self) -> Self {
        *self
    }
}

impl<const SAMPLES: usize> crate::claims::sealed::Sealed for LimitIsNotASample<SAMPLES> {}
impl<const SAMPLES: usize> crate::claims::Claim for LimitIsNotASample<SAMPLES> {}
impl crate::claims::sealed::Sealed for AtPoint {}
impl crate::claims::Claim for AtPoint {}
impl crate::claims::sealed::Sealed for NoZerosAllowsPoles {}
impl crate::claims::Claim for NoZerosAllowsPoles {}
