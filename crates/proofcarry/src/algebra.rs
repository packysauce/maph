//! A fact that holds in **every** field, stated once, plus the check that the family is not a lie.
//!
//! The pattern asked about:
//!
//! ```text
//!   impl<F: Field> Inverses for F        one behaviour, every lawful member
//! ```
//!
//! which is exactly what a `where` clause is for, and it works. What it does **not** buy is what
//! people hope: it proves `Field => Inverses`, which is only as strong as the axioms are weak.
//!
//! # The two ways a family fact becomes vacuous
//!
//! **1. one member.** If exactly one type implements `Trait`, then `impl<T: Trait> ... for T` has
//! been proved about one object and is a generic in name only. [`TwoHonestMembers`] refuses to let
//! that pass quietly.
//!
//! **2. the axioms already say it.** If `Field` includes `INVERSES` as a required constant, then
//! `Field => Inverses` is a tautology and the generic impl has proved nothing but its own premise.
//! The defence is to keep the axioms to what genuinely distinguishes the family, and to make the
//! *conclusion* something computed: here, every law is demonstrated by **search over the whole
//! modulus**, in a `const` block, by the implementor itself.
//!
//! ```
//! use proofcarry::algebra::{Field, Field7, InversesExist, TwoHonestMembers};
//!
//! let _ = InversesExist::<Field7>::witness();
//! let _ = TwoHonestMembers::witness();
//! // the inverse is found, not looked up
//! assert_eq!(InversesExist::<Field7>::inverse_of(3), 5);
//! assert_eq!(Field7::MODULUS, 7);
//! ```

use core::marker::PhantomData;

/// The laws a field's residue arithmetic has to satisfy, each demonstrated by the implementor.
///
/// Nothing here is repeated per member: an implementor answers the same four questions by running
/// the same searches over its own modulus.
pub trait Field {
    /// The modulus. Prime, or the inverses will fail to exist and the witness will refuse.
    const MODULUS: usize;

    /// Does every nonzero residue have an inverse? Demonstrated by search.
    const INVERSES: bool;

    /// Does multiplication distribute over addition? Demonstrated on every triple.
    const DISTRIBUTES: bool;

    /// Is multiplication commutative? Demonstrated on every pair.
    const COMMUTATIVE: bool;
}

/// Addition and multiplication modulo a modulus, as `const fn`s the implementors run.
pub const fn add(a: usize, b: usize, modulus: usize) -> usize {
    (a + b) % modulus
}

/// Multiplication modulo a modulus.
pub const fn multiply(a: usize, b: usize, modulus: usize) -> usize {
    (a * b) % modulus
}

/// Search for the inverse of `a`, or report that there is none.
pub const fn find_inverse(a: usize, modulus: usize) -> Option<usize> {
    let mut candidate = 1usize;
    while candidate < modulus {
        if multiply(a, candidate, modulus) == 1 {
            return Some(candidate);
        }
        candidate += 1;
    }
    None
}

/// Does every nonzero residue have an inverse? A search, not a claim.
pub const fn every_nonzero_has_an_inverse(modulus: usize) -> bool {
    let mut a = 1usize;
    while a < modulus {
        if find_inverse(a, modulus).is_none() {
            return false;
        }
        a += 1;
    }
    true
}

/// Does multiplication distribute over addition, on every triple?
pub const fn distributes(modulus: usize) -> bool {
    let mut a = 0usize;
    while a < modulus {
        let mut b = 0usize;
        while b < modulus {
            let mut c = 0usize;
            while c < modulus {
                let left = multiply(a, add(b, c, modulus), modulus);
                let right = add(multiply(a, b, modulus), multiply(a, c, modulus), modulus);
                if left != right {
                    return false;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
    true
}

/// Is multiplication commutative, on every pair?
pub const fn commutative(modulus: usize) -> bool {
    let mut a = 0usize;
    while a < modulus {
        let mut b = 0usize;
        while b < modulus {
            if multiply(a, b, modulus) != multiply(b, a, modulus) {
                return false;
            }
            b += 1;
        }
        a += 1;
    }
    true
}

/// The field with seven elements.
pub struct Field7;

impl Field for Field7 {
    const MODULUS: usize = 7;
    const INVERSES: bool = every_nonzero_has_an_inverse(Self::MODULUS);
    const DISTRIBUTES: bool = distributes(Self::MODULUS);
    const COMMUTATIVE: bool = commutative(Self::MODULUS);
}

/// The field with five elements -- a different object, and the reason the generic fact is not about
/// one type.
pub struct Field5;

impl Field for Field5 {
    const MODULUS: usize = 5;
    const INVERSES: bool = every_nonzero_has_an_inverse(Self::MODULUS);
    const DISTRIBUTES: bool = distributes(Self::MODULUS);
    const COMMUTATIVE: bool = commutative(Self::MODULUS);
}

/// Six: multiplication is commutative and distributes, and two is not invertible. Not a field.
pub struct Ring6;

impl Field for Ring6 {
    const MODULUS: usize = 6;
    const INVERSES: bool = every_nonzero_has_an_inverse(Self::MODULUS);
    const DISTRIBUTES: bool = distributes(Self::MODULUS);
    const COMMUTATIVE: bool = commutative(Self::MODULUS);
}

/// The fact that holds in every field, stated once: **every nonzero element is invertible**.
///
/// ```
/// use proofcarry::algebra::{Field5, Field7, InversesExist};
///
/// let _ = InversesExist::<Field5>::witness();
/// let _ = InversesExist::<Field7>::witness();
/// assert_eq!(InversesExist::<Field7>::inverse_of(3), 5);   // 3 * 5 = 15 = 1 mod 7
/// assert_eq!(InversesExist::<Field5>::inverse_of(3), 2);   // 3 * 2 = 6 = 1 mod 5
/// ```
///
/// And the refusal, for the ring that is not a field:
///
/// ```compile_fail
/// use proofcarry::algebra::{InversesExist, Ring6};
///
/// // two has no inverse modulo six, so the law fails and the witness refuses
/// const BAD: InversesExist<Ring6> = InversesExist::<Ring6>::witness();
/// ```
pub struct InversesExist<F: Field>(PhantomData<F>);

impl<F: Field> InversesExist<F> {
    /// Hand over the law, or refuse.
    pub const fn witness() -> Self {
        assert!(F::MODULUS >= 2, "a field needs at least two elements");
        assert!(F::INVERSES, "a nonzero element has no inverse here");
        assert!(F::DISTRIBUTES, "multiplication does not distribute here");
        assert!(F::COMMUTATIVE, "multiplication does not commute here");
        Self(PhantomData)
    }

    /// The inverse of `a`, found by search -- written once, for every member of the family.
    pub const fn inverse_of(a: usize) -> usize {
        match find_inverse(a % F::MODULUS, F::MODULUS) {
            Some(inverse) => inverse,
            None => 0,
        }
    }

    /// The modulus this fact was proved for.
    pub const fn modulus() -> usize {
        F::MODULUS
    }
}

impl<F: Field> Copy for InversesExist<F> {}
impl<F: Field> Clone for InversesExist<F> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<F: Field> crate::claims::sealed::Sealed for InversesExist<F> {}
impl<F: Field> crate::claims::Claim for InversesExist<F> {}

/// The claim that the family has **more than one honest member**, which is what makes a generic fact
/// about it worth anything.
///
/// ```
/// use proofcarry::algebra::{Field, Field5, Field7, TwoHonestMembers};
///
/// let _ = TwoHonestMembers::witness();
/// assert_ne!(Field5::MODULUS, Field7::MODULUS);
/// assert_eq!(TwoHonestMembers::members(), 2);
/// ```
pub struct TwoHonestMembers;

impl TwoHonestMembers {
    /// How many lawful members this check knows about.
    pub const fn members() -> usize {
        let mut count = 0usize;
        if Field5::INVERSES && Field5::DISTRIBUTES && Field5::COMMUTATIVE {
            count += 1;
        }
        if Field7::INVERSES && Field7::DISTRIBUTES && Field7::COMMUTATIVE {
            count += 1;
        }
        count
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::members() >= 2,
            "a generic fact about one member is not a generic fact"
        );
        assert!(
            Field5::MODULUS != Field7::MODULUS,
            "the two members were the same object"
        );
        assert!(
            !Ring6::INVERSES,
            "the ring that is not a field passed the law, so the law is too weak"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "two different lawful members, and one member refused"
    }
}

impl Copy for TwoHonestMembers {}
impl Clone for TwoHonestMembers {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TwoHonestMembers {}
impl crate::claims::Claim for TwoHonestMembers {}
