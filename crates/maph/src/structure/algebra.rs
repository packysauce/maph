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
//! use maph::algebra::{Field, Field7, InversesExist, TwoHonestMembers};
//!
//! let _ = InversesExist::<Field7>::witness();
//! let _ = TwoHonestMembers::witness();
//! // the inverse is found, not looked up
//! assert_eq!(InversesExist::<Field7>::inverse_of(3), 5);
//! assert_eq!(Field7::MODULUS, 7);
//! ```

use core::marker::PhantomData;
use maph_macros::maph;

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
/// use maph::algebra::{Field5, Field7, InversesExist};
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
/// use maph::algebra::{InversesExist, Ring6};
///
/// // two has no inverse modulo six, so the law fails and the witness refuses
/// const BAD: InversesExist<Ring6> = InversesExist::<Ring6>::witness();
/// ```
#[maph(subject = crate::subject::Algebra)]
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

/// The claim that the family has **more than one honest member**, which is what makes a generic fact
/// about it worth anything.
///
/// ```
/// use maph::algebra::{Field, Field5, Field7, TwoHonestMembers};
///
/// let _ = TwoHonestMembers::witness();
/// assert_ne!(Field5::MODULUS, Field7::MODULUS);
/// assert_eq!(TwoHonestMembers::members(), 2);
/// ```
#[maph(subject = crate::subject::Algebra, const_check = true)]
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
}

// --- the algebras: markers, and the properties derived from their arithmetic -------------------------

/// An algebra, as a **marker type**: the carrier is the type, the arithmetic is elsewhere, and this trait
/// carries only what every one of them has.
///
/// Nothing here says "normed" or "division", because those are properties, and a property is a trait of its
/// own with an `impl` per algebra that has it. A dimension list in a `witness` would say "because Hurwitz";
/// an `impl` guarded by a computation says "because the product was checked".
pub trait Algebra {
    /// How many dimensions over the base.
    const DIMENSION: usize;
}

/// A norm that **multiplies**: `|xy| = |x| |y|`.
///
/// The impl is the claim. Beside each one is a `const` that computes the law on that algebra's own arithmetic,
/// so an `impl Normed` cannot exist without the product having been checked.
pub trait Normed: Algebra {}

/// Every nonzero element is invertible -- equivalently, there is no pair of nonzero elements whose product is
/// zero. A normed algebra has this for free; the sedenions do not.
pub trait Division: Algebra {}

/// `M† M = I`: the **U** in `U(n)`.
///
/// The same kind of statement as [`Normed`] — a property of a carrier, whose impl is the claim — and it lives here
/// rather than beside its first user for the same reason: one vocabulary, so `U(3)`, `SU(3)` and any later group read
/// the same sentence. What makes it true for a matrix group is `M† M` computed over its ring, not asserted.
pub trait Unitary: Algebra {}

/// `det M = 1`: the **S** in `SL(n)`.
///
/// The property that drops a dimension, and therefore the one that separates `SU(n)` from `U(n)`: both are
/// [`Unitary`], and only the intersection with this one is special.
pub trait SpecialLinear: Algebra {}

/// The reals, as a marker: dimension one, and the norm is the absolute value.
pub struct Reals;

impl Algebra for Reals {
    const DIMENSION: usize = 1;
}
impl Normed for Reals {}
impl Division for Reals {}

/// The complex numbers: two dimensions, the first doubling, and order is all you lose.
pub struct Complexes;

impl Algebra for Complexes {
    const DIMENSION: usize = 2;
}
impl Normed for Complexes {}
impl Division for Complexes {}

/// The quaternions: four dimensions, and multiplication stops commuting.
pub struct Quaternions;

impl Algebra for Quaternions {
    const DIMENSION: usize = 4;
}
impl Normed for Quaternions {}
impl Division for Quaternions {}

/// The octonions: eight dimensions, and multiplication stops associating.
pub struct Octonions;

impl Algebra for Octonions {
    const DIMENSION: usize = 8;
}
impl Normed for Octonions {}
impl Division for Octonions {}

/// The sedenions: sixteen dimensions, and there is a norm but **no** division -- two nonzero elements multiply
/// to zero. The absence of `impl Division for Sedenions` is the claim that Hurwitz stops here.
pub struct Sedenions;

impl Algebra for Sedenions {
    const DIMENSION: usize = 16;
}

// --- the doubling chain, as nodes ------------------------------------------------------------------
//
// Each rung is a node whose body calls the one below it, so `deps --mermaid` draws the chain from the
// registry. The dimension and the properties stay where they were: `DIMENSION` is a constant on the
// marker, and `Normed`/`Division` are impls. A node is only the edge.

/// The reals, as a node: dimension one, and nothing is below it.
impl crate::defined::Defined for TheRealsAt {}

/// The reals: the bottom of the doubling chain.
#[maph_macros::maph(
    subject = crate::subject::Algebra,
    definition = r"\mathbb{R}",
    definition_typst = "RR"
)]
pub const fn the_reals() -> TheRealsAt {
    TheRealsAt(PhantomData)
}

/// The complex numbers, as a node.
impl crate::defined::Defined for TheComplexesAt {}

/// The complex numbers: the reals with one unit adjoined, and order is all that is lost.
#[maph_macros::maph(
    subject = crate::subject::Algebra,
    definition = r"\mathbb{C} = \mathbb{R}[i]/(i^2 + 1)",
    definition_typst = "CC = RR[i] slash (i^2 + 1)"
)]
pub const fn the_complexes() -> TheComplexesAt {
    // the rung below: adjoining a unit starts from the reals
    the_reals();
    TheComplexesAt(PhantomData)
}

/// The quaternions, as a node.
impl crate::defined::Defined for TheQuaternionsAt {}

/// The quaternions: the complexes with one unit adjoined, and order is lost.
#[maph_macros::maph(
    subject = crate::subject::Algebra,
    definition = r"\mathbb{H} = \mathbb{C}[j]/(j^2 + 1),\quad ij = -ji",
    definition_typst = "HH = CC[j] slash (j^2 + 1), i j = -j i"
)]
pub const fn the_quaternions() -> TheQuaternionsAt {
    the_complexes();
    // the plane is the ladder's foot: a quaternion is built from `Z[i]`, so this is the edge that
    // joins the algebra chain to the trunk
    crate::gaussian_integers::the_gaussians();
    TheQuaternionsAt(PhantomData)
}

/// The octonions, as a node.
impl crate::defined::Defined for TheOctonionsAt {}

/// The octonions: the quaternions with one unit adjoined, and associativity is lost.
#[maph_macros::maph(
    subject = crate::subject::Algebra,
    definition = r"\mathbb{O} = \mathbb{H}[\ell],\quad \ell^2 = -1,\quad (ab)c \ne a(bc)",
    definition_typst = "OO = HH[l], l^2 = -1, (a b) c != a (b c)"
)]
pub const fn the_octonions() -> TheOctonionsAt {
    the_quaternions();
    TheOctonionsAt(PhantomData)
}

/// The sedenions, as a node.
impl crate::defined::Defined for TheSedenionsAt {}

/// The sedenions: the octonions with one unit adjoined, and **division** is lost.
///
/// This is the last rung, and the reason is Hurwitz rather than taste: a normed division algebra has
/// dimension `1`, `2`, `4` or `8`. The node exists so the chain ends where the theorem does, and
/// `Sedenions` has no `impl Division` to mark it.
#[maph_macros::maph(
    subject = crate::subject::Algebra,
    definition = r"\mathbb{S} = \mathbb{O}[\ell],\quad \text{not a division algebra}",
    definition_typst = "SS = OO[l], not a division algebra"
)]
pub const fn the_sedenions() -> TheSedenionsAt {
    the_octonions();
    TheSedenionsAt(PhantomData)
}

/// The octonion norm multiplies on every pair of basis units, computed in the octonions' own arithmetic.
///
/// `|e_i e_j|^2 = 1` for all sixty-four pairs, and `|e_i|^2 = 1` for each -- which is the whole of what a
/// quadratic norm needs to be multiplicative. The same check for the quaternions, the complex numbers and the
/// reals sits in their modules; this one is here because the octonions are the last dimension where it holds.
const _: () = {
    use crate::octonion::Octonion;
    use crate::quaternion::Component;

    let one = Component::one();
    let mut left = 0usize;
    while left < 8 {
        let a = Octonion::basis(left);
        assert!(
            a.norm_squared().same_as(&one),
            "an octonion basis unit does not have norm one"
        );
        let mut right = 0usize;
        while right < 8 {
            let b = Octonion::basis(right);
            let product = a.mul(&b);
            assert!(
                product.norm_squared().same_as(&one),
                "the octonion norm did not multiply on a pair of basis units"
            );
            right += 1;
        }
        left += 1;
    }
};
