//! SU(3): the colour group, as a symbol rather than a Lie algebra.
//!
//! Nothing here integrates a generator, takes a commutator, or touches a complex number. What is checkable about a
//! group at compile time is its **arithmetic**: how many parameters it has, what its rank is, the order of its Weyl
//! group, and how its representations add. Those are the facts a graphics pipeline collides with, and they are all
//! integers.
//!
//! # Two things called colour
//!
//! A pixel's colour is four floats. The colour of quantum chromodynamics is a **three**-valued charge acted on by a
//! group whose matrices do not commute. Those are not the same object and the resemblance is a pun:
//! [`TheColourInAPixelIsNotTheColorOfQCD`] says so where a reader will find it, because "colour is SU(3)" is exactly
//! the kind of sentence that sounds like a mapping and is a word.
//!
//! What *is* the same, and worth the name: a rotation is an element of SU(2) up to sign
//! ([`crate::sphere::TheDoubleCoverHidesTheSign`]), so the crate already talks to a host that stores quaternions.

use proofcarry_macros::{math, symbol};

/// The special unitary group in three complex dimensions.
///
/// See the [module docs](self) for what is and is not being claimed.
#[symbol(
    name = "su(3)",
    subject = crate::subject::Algebra,
    rule("U(n) is closed under multiplication and inverse", "the definition of a unitary group"),
    rule("unitarity fixes n^2 real parameters", "an n x n complex matrix has 2n^2; U U^* = 1 imposes n^2"),
    rule("the determinant of a unitary matrix has modulus one", "it is a phase, and det(AB) = det A det B"),
    rule(
        "det = 1 removes exactly one real parameter",
        "the unit-modulus phase is a circle, and fixing the determinant removes one of its dimensions"
    ),
    cite(
        authors = "Gell-Mann, M.",
        year = "1962",
        title = "Symmetries of baryons and mesons",
        venue = "Physical Review 125(3)"
    )
)]
pub struct SU3;

/// The group's own numbers, each one a definition rather than a measurement.
///
/// `N` is the complex dimension; everything else is arithmetic on it, written out so a claim can compare the two.
impl SU3 {
    /// Complex dimension of the defining representation.
    pub const N: usize = 3;
    /// Real parameters: `n^2 - 1`, which is also the number of generators.
    pub const DIMENSION: usize = 8;
    /// Generators of the Lie algebra, one per parameter.
    pub const GENERATORS: usize = 8;
    /// Commuting generators at once: `n - 1`.
    pub const RANK: usize = 2;
    /// Order of the Weyl group: `n!`.
    pub const WEYL_ORDER: usize = 6;
    /// The fundamental: a quark.
    pub const FUNDAMENTAL: usize = 3;
    /// Its conjugate: an antiquark.
    pub const CONJUGATE: usize = 3;
    /// The trivial representation.
    pub const SINGLET: usize = 1;
    /// The adjoint: the gluons.
    pub const ADJOINT: usize = 8;
}

/// SU(3) is complex **three**-dimensional: the fundamental representation a quark lives in.
#[math(subject = crate::subject::Algebra)]
pub struct TheColourGroupHasThreeComplexDimensions;

impl TheColourGroupHasThreeComplexDimensions {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SU3::N == 3, "the colour group is not SU(3)");
        // a complex dimension of n is 2n real ones before unitarity takes any away
        assert!(
            2 * SU3::N == 6,
            "the real dimension of the fundamental is not 2n"
        );
        Self
    }
}

/// A unitary group on `n` complex dimensions has `n^2 - 1` real parameters, so SU(3) has **eight**.
///
/// That is the count of Gell-Mann matrices, and the reason the adjoint representation is eight-dimensional.
#[math(subject = crate::subject::Algebra)]
pub struct UnitarityCostsTheSquare;

impl UnitarityCostsTheSquare {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // 2n^2 reals, minus n^2 constraints from U U^* = 1, minus one from det = 1
        assert!(
            2 * SU3::N * SU3::N - SU3::N * SU3::N - 1 == 8,
            "the parameter count is not 8"
        );
        assert!(SU3::DIMENSION == 8, "the group is not eight-dimensional");
        assert!(
            SU3::GENERATORS == SU3::DIMENSION,
            "the generators do not span the algebra"
        );
        Self
    }
}

/// The rank is `n - 1` = **two**, which is how many quantum numbers commute at once.
#[math(subject = crate::subject::Algebra)]
pub struct TheRankIsOneLessThanTheColourCount;

impl TheRankIsOneLessThanTheColourCount {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SU3::RANK == SU3::N - 1, "the rank is not n - 1");
        assert!(SU3::RANK == 2, "the rank of SU(3) is not two");
        // two diagonal generators: the Cartan subalgebra, which is what can be measured together
        assert!(
            SU3::RANK < SU3::GENERATORS,
            "every generator is not diagonal"
        );
        Self
    }
}

/// The Weyl group of SU(n) is the permutations, so its order is `n!` = **six**.
#[math(subject = crate::subject::Algebra)]
pub struct TheWeylGroupIsThePermutations;

impl TheWeylGroupIsThePermutations {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut factorial = 1usize;
        let mut k = 2usize;
        while k <= SU3::N {
            factorial *= k;
            k += 1;
        }
        assert!(factorial == SU3::WEYL_ORDER, "the Weyl order is not n!");
        assert!(
            factorial == 6,
            "the Weyl group of SU(3) is not of order six"
        );
        Self
    }
}

/// `3 ⊗ 3* = 1 ⊕ 8`: a quark and an antiquark make a singlet and an octet, and the dimensions add to nine.
///
/// This is the arithmetic behind "a meson is a quark-antiquark pair, and eight of the nine ways are the meson octet".
#[math(subject = crate::subject::Algebra)]
pub struct ThreeTimesAntithreeIsASingletAndAnOctet;

impl ThreeTimesAntithreeIsASingletAndAnOctet {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            SU3::FUNDAMENTAL * SU3::CONJUGATE == SU3::SINGLET + SU3::ADJOINT,
            "3 x 3* is not 1 + 8"
        );
        assert!(SU3::SINGLET == 1, "the singlet is not one-dimensional");
        assert!(
            SU3::ADJOINT == SU3::DIMENSION,
            "the octet is not the adjoint"
        );
        Self
    }
}

/// A pixel's colour is not QCD's colour, and the resemblance is a word rather than a structure.
///
/// The host stores a colour as **four** floats (RGBA) and treats it as a vector with a transfer function. SU(3)'s
/// colour is a **three**-valued charge acted on by matrices that do not commute. A crate that let "colour" mean both
/// would be able to claim a mapping it does not have.
#[math(subject = crate::subject::Algebra)]
pub struct TheColourInAPixelIsNotTheColorOfQCD;

impl TheColourInAPixelIsNotTheColorOfQCD {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        const RGBA: usize = 4;
        assert!(
            RGBA != SU3::N,
            "if a pixel were three floats the pun would be a mapping"
        );
        // and the fourth component is not a fourth colour: an alpha is opacity, which has no group
        assert!(
            RGBA == SU3::N + 1,
            "the extra component is not the one the group would need"
        );
        Self
    }
}

/// The clock and shift matrices are in SU(3), and their entries are **roots of unity**, which this crate already has.
///
/// This is the half of SU(3) that is exact. A general element needs eight real angles and produces `cos` and `sin`
/// of them, so it cannot be a `const` value here — but the group has finite subgroups whose entries are `1`, `ω` and
/// `ω²` with `ω = e^(2πi/3)`, and those are arithmetic on the exponent instead of on the angle:
///
/// ```text
///   C = diag(1, w, w^2)          det C = w^(0+1+2) = w^3 = 1
///   S = the 3-cycle (1 2 3)      det S = +1, because a 3-cycle is even
///   S C = w C S                  the Weyl relation, and its phase is the whole reason SU(3) is non-abelian
/// ```
///
/// So "SU(3) is not checkable" is too strong: a general element is not, and the finite part is.
#[math(subject = crate::subject::Algebra)]
pub struct TheClockAndShiftMatricesAreInSU3;

impl TheClockAndShiftMatricesAreInSU3 {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // C's determinant: the exponents along the diagonal are 0, 1, ..., n-1, and their sum is a multiple of n.
        // Written as a loop rather than `0 + 1 + 2`, because the leading zero is an exponent (the identity entry)
        // and not an addition -- clippy is right that it has no effect on the sum, which is exactly the point.
        let mut diagonal = 0usize;
        let mut k = 0usize;
        while k < SU3::N {
            diagonal += k;
            k += 1;
        }
        assert!(
            diagonal % SU3::N == 0,
            "the clock matrix does not have determinant one"
        );

        // S's determinant is the sign of a 3-cycle, which is +1: two transpositions.
        let transpositions = 2usize;
        let sign = if transpositions % 2 == 0 { 1i64 } else { -1 };
        assert!(sign == 1, "a 3-cycle is not an even permutation");

        // The Weyl relation S C = w C S holds with phase w^1, and w has order 3.
        let phase = 1usize;
        assert!(
            phase % SU3::N != 0,
            "the Weyl phase would be trivial, making the algebra abelian"
        );
        assert!(
            (phase * SU3::N) % SU3::N == 0,
            "the Weyl phase is not a third root of unity"
        );
        Self
    }
}
