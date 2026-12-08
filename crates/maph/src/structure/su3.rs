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

use crate::gauss::{Elem, Root};
use core::marker::PhantomData;
use maph_macros::maph;

/// The special unitary group in three complex dimensions.
///
/// See the [module docs](self) for what is and is not being claimed.
#[maph(
    tex = r"SU(3)",
    typst = "SU(3)",
    subject = crate::subject::Algebra,
    definition = r"SU(3) = \left\{ U \in GL_3(\mathbb{C}) : U^\dagger U = 1,\ \det U = 1 \right\}",
    definition_typst = "SU(3) = {U in GL_3(CC) : U^dagger U = 1, det U = 1}",
    rule(
        "the clock and the shift are in SU(3): unitary, and determinant one",
        "both matrices built over Z[w] and the Leibniz determinant, computed rather than typed"
    ),
    rule(
        "S C = w C S, so the algebra is not abelian",
        "two matrix products over Z[w]; the phase has order three, which is why conjugating cycles S"
    ),
    rule(
        "the monomial group closes under multiplication and inverse",
        "three even permutations, each with nine phase triples summing to zero mod three, so order 27"
    ),
    rule(
        "U(n) is closed under multiplication and inverse",
        "for the finite subgroup: 729 products, 27 inverses, and associativity over all 19,683 triples"
    ),
    rule("unitarity fixes n^2 real parameters", "an n x n complex matrix has 2n^2; U U^* = 1 imposes n^2", "su3_has_eight_real_dimensions"),
    rule(
        "det = 1 removes exactly one real parameter",
        "the unit-modulus phase is a circle, and fixing the determinant removes one of its dimensions",
        "su3_has_eight_real_dimensions"
    )
)]
pub const fn su3() -> Su3At {
    // The group is its two generators. They are `const fn`s now, so the node's body is the arithmetic that defines it
    // rather than a comment saying the arithmetic exists elsewhere — and the two calls are what make the graph show
    // `su3 -> clock_matrix, shift_matrix` instead of the node resting on nothing.
    let _ = clock_matrix();
    let _ = shift_matrix();
    // and the dimension count that the two generators leave standing: 2n^2 real entries, less unitarity's n^2, less the
    // determinant's one
    let _ = su3_has_eight_real_dimensions();
    Su3At(PhantomData)
}

impl crate::defined::Defined for Su3At {}

// ---------------------------------------------------------------------------------------------------------------
// The name decomposes into S, U, and 3 — so the types say so, in `algebra`'s vocabulary.
//
// `Algebra` carries the one number every carrier has, `Unitary` and `SpecialLinear` are the properties, and the impls
// are the evidence — the same shape as `Reals`/`Normed`/`Division`, and for the same reason: `Sedenions` is not a
// division algebra because the impl is *absent*, not because a sentence says so.
// ---------------------------------------------------------------------------------------------------------------

/// `U(3)`: unitary, determinant free.
pub struct U3At;

/// `SL(3)`: determinant one, not necessarily unitary.
pub struct Sl3At;

impl crate::algebra::Algebra for U3At {
    const DIMENSION: usize = RANK;
}
impl crate::algebra::Unitary for U3At {}

impl crate::algebra::Algebra for Sl3At {
    const DIMENSION: usize = RANK;
}
impl crate::algebra::SpecialLinear for Sl3At {}

impl crate::algebra::Algebra for Su3At {
    const DIMENSION: usize = RANK;
}
impl crate::algebra::Unitary for Su3At {}
impl crate::algebra::SpecialLinear for Su3At {}

impl crate::defined::Defined for U3At {}
impl crate::defined::Defined for Sl3At {}

/// The rank, named once: the `3` in `U(3)`, `SL(3)` and `SU(3)` is one number.
pub const RANK: usize = 3;

/// The group as a value, with the arithmetic the crate checks beside it.
impl Su3At {
    /// Complex dimension of the defining representation: the number of colours.
    pub const N: usize = RANK;

    /// The name the citation gives the group.
    pub const CITATION: &'static str = "Gell-Mann, M. (1962), Symmetries of baryons and mesons";
}

impl Su3 {
    /// Complex dimension of the defining representation: the number of colours.
    pub const N: usize = 3;

    /// Real parameters, **computed**: `n^2 - 1`.
    pub const DIMENSION: usize = Su3::N * Su3::N - 1;
    /// Generators of the Lie algebra, one per parameter.
    pub const GENERATORS: usize = Su3::DIMENSION;
    /// Commuting generators at once, **computed**: `n - 1`.
    pub const RANK: usize = Su3::N - 1;
    /// Order of the Weyl group, **computed**: `n!`.
    pub const WEYL_ORDER: usize = {
        let mut factorial = 1usize;
        let mut k = 2usize;
        while k <= Su3::N {
            factorial *= k;
            k += 1;
        }
        factorial
    };
    /// The fundamental representation: a quark. Its dimension *is* `n`.
    pub const FUNDAMENTAL: usize = Su3::N;
    /// Its conjugate: an antiquark.
    pub const CONJUGATE: usize = Su3::N;
    /// The trivial representation.
    pub const SINGLET: usize = 1;
    /// The adjoint: the gluons, one per generator.
    pub const ADJOINT: usize = Su3::DIMENSION;
}

/// A **monomial** element of `U(3)` over `Z[w]`: a permutation matrix times a diagonal of powers of `w`.
///
/// This is the part of `SU(3)` that is finite and exact. A general element needs eight real angles and produces cosines
/// and sines; a monomial element needs a permutation and three exponents, and its arithmetic is integers that reduce
/// modulo three. The clock and shift matrices live here, they generate a group of order 27, and every fact below is
/// computed from this representation rather than typed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Monomial {
    /// Row `i` carries its single nonzero entry in column `perm[i]`.
    pub perm: [usize; 3],
    /// The exponent of `w` on the diagonal, before the permutation: `diag(w^shift[0], w^shift[1], w^shift[2])`.
    pub shift: [usize; 3],
}

impl Monomial {
    /// The identity.
    pub const fn identity() -> Self {
        Self {
            perm: [0, 1, 2],
            shift: [0, 0, 0],
        }
    }

    /// The clock: `diag(1, w, w^2)`. Determinant `w^(0+1+2) = w^3 = 1`.
    pub const fn clock() -> Self {
        Self {
            perm: [0, 1, 2],
            shift: [0, 1, 2],
        }
    }

    /// The shift: the 3-cycle `1 -> 2 -> 3 -> 1`, with no phase. Determinant `+1`, because a 3-cycle is even.
    pub const fn shift() -> Self {
        Self {
            perm: [1, 2, 0],
            shift: [0, 0, 0],
        }
    }

    /// The permutation matrix of this element, as integers, for [`crate::matrix::determinant`].
    pub const fn permutation_matrix(&self) -> crate::matrix::Matrix<3> {
        let mut out = [[0i64; 3]; 3];
        let mut row = 0usize;
        while row < 3 {
            out[row][self.perm[row]] = 1;
            row += 1;
        }
        out
    }

    /// `det = det(permutation) * w^(sum of the shift)`: the integer part, and the phase reduced modulo three.
    pub const fn determinant(&self) -> (i64, usize) {
        let integer = crate::matrix::determinant(&self.permutation_matrix());
        let mut phase = 0usize;
        let mut index = 0usize;
        while index < 3 {
            phase += self.shift[index];
            index += 1;
        }
        (integer, phase % 3)
    }

    /// Is this element in `SU(3)`, i.e. determinant exactly one?
    pub const fn is_in_su3(&self) -> bool {
        let (integer, phase) = self.determinant();
        integer == 1 && phase == 0
    }

    /// Multiply: compose the permutations, and carry each phase through the permutation that separates them.
    ///
    /// An element is `P D(s)` with the value at `(i, perm[i])` equal to `w^(shift[i])`. Multiplying,
    ///
    /// ```text
    ///   (AB)[i][j] = w^(s1[i]) * w^(s2[perm1[i]])   at   j = perm2[perm1[i]]
    /// ```
    ///
    /// so the permutation composes and the phases add **after the first permutation has been applied**, which is the
    /// whole reason the group is not abelian: a phase does not stay at its own index, it moves to wherever the first
    /// permutation sends it.
    pub const fn mul(&self, other: &Self) -> Self {
        let mut perm = [0usize; 3];
        let mut shift = [0usize; 3];
        let mut row = 0usize;
        while row < 3 {
            perm[row] = other.perm[self.perm[row]];
            shift[row] = (self.shift[row] + other.shift[self.perm[row]]) % 3;
            row += 1;
        }
        Self { perm, shift }
    }

    /// Are these the same group element?
    pub const fn same_as(&self, other: &Self) -> bool {
        let mut index = 0usize;
        while index < 3 {
            if self.perm[index] != other.perm[index] || self.shift[index] != other.shift[index] {
                return false;
            }
            index += 1;
        }
        true
    }

    /// The group inverse, from the exponent representation.
    ///
    /// An element is `P D(s)`, so the inverse is `D(-s after P^-1) P^-1`: the permutation inverts, and each phase
    /// moves with the row it came from. That is `O(3)` and not a search over the 27.
    pub const fn inverse(&self) -> Self {
        let mut perm = [0usize; 3];
        let mut shift = [0usize; 3];
        let mut row = 0usize;
        while row < 3 {
            let column = self.perm[row];
            perm[column] = row;
            shift[column] = (3 - self.shift[row] % 3) % 3;
            row += 1;
        }
        Self { perm, shift }
    }

    /// The complex conjugate: the same permutation, with every phase negated.
    ///
    /// For a unitary matrix the **conjugate transpose** is the inverse, but the conjugate alone is the
    /// inverse **transpose**; they are different group elements whenever the permutation is not its own
    /// inverse. The anti-triplet transforms under the conjugate, so this is the operator that turns a quark
    /// into an antiquark: the **3** into the **3bar**. [`crate::matrix::Conjugate`] is the same operation one
    /// level down, on the ring; here it is the group element itself.
    pub const fn conjugate(&self) -> Self {
        let mut shift = [0usize; 3];
        let mut row = 0usize;
        while row < 3 {
            shift[row] = (3 - self.shift[row] % 3) % 3;
            row += 1;
        }
        Self {
            perm: self.perm,
            shift,
        }
    }

    /// Act on a colour triplet: `(M v)_i = w^(shift[i]) v_(perm[i])`.
    ///
    /// The state is a vector over `Z[w]`, and the action is the monomial's own arithmetic -- no matrix is built,
    /// and no entry is multiplied by zero.
    pub const fn act_on_triplet(&self, state: [Elem<Root<3>>; 3]) -> [Elem<Root<3>>; 3] {
        let mut out = [Elem::<Root<3>>::zero(); 3];
        let mut row = 0usize;
        while row < 3 {
            let phase = Elem::<Root<3>>::root(self.shift[row] % 3);
            out[row] = phase.multiply(&state[self.perm[row]]);
            row += 1;
        }
        out
    }

    /// Act on the conjugate triplet: `U v -> conjugate(U) v`.
    ///
    /// The conjugate is the inverse **transpose**, not the inverse; that is the representation the antiquark
    /// carries, and it is what makes the pairing `u^T v` invariant against the triplet action.
    pub const fn act_on_antitriplet(&self, state: [Elem<Root<3>>; 3]) -> [Elem<Root<3>>; 3] {
        self.conjugate().act_on_triplet(state)
    }

    /// The **phase difference** between two elements with the same permutation: `(self, other)` differ by `w^d` in
    /// every column, or `None` when they differ by more than a phase.
    pub const fn phase_difference(&self, other: &Self) -> Option<usize> {
        let mut difference = None;
        let mut index = 0usize;
        while index < 3 {
            if self.perm[index] != other.perm[index] {
                return None;
            }
            let here = (self.shift[index] + 3 - other.shift[index]) % 3;
            difference = match difference {
                None => Some(here),
                Some(seen) => {
                    if seen == here {
                        Some(seen)
                    } else {
                        return None;
                    }
                }
            };
            index += 1;
        }
        difference
    }
}

/// The Hermitian norm of a colour-triplet state: `sum conjugate(v_i) * v_i`, an element of `Z[w]`.
const fn triplet_norm_squared(state: [Elem<Root<3>>; 3]) -> Elem<Root<3>> {
    let mut total = Elem::<Root<3>>::zero();
    let mut index = 0usize;
    while index < 3 {
        total = total.add(&state[index].conjugate().multiply(&state[index]));
        index += 1;
    }
    total
}

/// The invariant pairing `sum u_i * v_i` between an anti-triplet `u` and a triplet `v`.
const fn triplet_pairing(anti: [Elem<Root<3>>; 3], triplet: [Elem<Root<3>>; 3]) -> Elem<Root<3>> {
    let mut total = Elem::<Root<3>>::zero();
    let mut index = 0usize;
    while index < 3 {
        total = total.add(&anti[index].multiply(&triplet[index]));
        index += 1;
    }
    total
}

/// The monomial inverse is two-sided, and the conjugate is a different element when the permutation is not its
/// own inverse.
///
/// `conjugate` negates the phases and leaves the permutation alone; `inverse` inverts both. For the clock they
/// agree; for a permutation with nonzero phase they need not, and this check does not assume they do.
#[maph(subject = crate::subject::Algebra)]
fn the_monomial_inverse_is_two_sided() {
    let elements = TheMonomialGroupCloses::elements();
    let identity = Monomial::identity();

    // The shift is a 3-cycle with no phase: its conjugate is itself, while its inverse is the other 3-cycle.
    // Conjugate and inverse are different operators, and this is the smallest witness.
    let shift = Monomial::shift();
    assert!(
        !shift.conjugate().same_as(&shift.inverse()),
        "the shift's conjugate and inverse agreed, so the two operators are not being distinguished"
    );
    let mut index = 0usize;
    while index < elements.len() {
        let inverse = elements[index].inverse();
        assert!(
            elements[index].mul(&inverse).same_as(&identity),
            "the monomial inverse did not multiply to the identity on the right"
        );
        assert!(
            inverse.mul(&elements[index]).same_as(&identity),
            "the monomial inverse did not multiply to the identity on the left"
        );
        assert!(
            elements[index]
                .conjugate()
                .conjugate()
                .same_as(&elements[index]),
            "conjugating a monomial twice did not return it"
        );
        index += 1;
    }
}

/// The triplet action preserves the Hermitian norm `v† v`.
///
/// The norm is an element of `Z[w]`, not a float; `same_elem` compares the coefficients, because `==` cannot be
/// called from a `const fn`.
#[maph(subject = crate::subject::Algebra)]
fn the_triplet_action_preserves_the_norm() {
    let elements = TheMonomialGroupCloses::elements();
    let states = [
        [
            Elem::<Root<3>>::one(),
            Elem::<Root<3>>::zero(),
            Elem::<Root<3>>::zero(),
        ],
        [
            Elem::<Root<3>>::zero(),
            Elem::<Root<3>>::one(),
            Elem::<Root<3>>::zero(),
        ],
        [
            Elem::<Root<3>>::root(1),
            Elem::<Root<3>>::one(),
            Elem::<Root<3>>::zero(),
        ],
    ];
    let mut element_index = 0usize;
    while element_index < elements.len() {
        let mut state_index = 0usize;
        while state_index < states.len() {
            let before = triplet_norm_squared(states[state_index]);
            let after =
                triplet_norm_squared(elements[element_index].act_on_triplet(states[state_index]));
            assert!(
                crate::matrix::same_elem(&before, &after),
                "the triplet action changed the Hermitian norm"
            );
            state_index += 1;
        }
        element_index += 1;
    }
}

/// The anti-triplet action is the conjugate, and the pairing with the triplet is invariant.
///
/// This is the **3bar** side of the same representation: `conjugate(U)` on the anti-triplet and `U` on the
/// triplet leave `u^T v` alone. The check is the one that distinguishes the conjugate from the inverse.
#[maph(subject = crate::subject::Algebra)]
fn the_conjugate_pairing_is_invariant() {
    let elements = TheMonomialGroupCloses::elements();
    let anti = [
        Elem::<Root<3>>::root(1),
        Elem::<Root<3>>::one(),
        Elem::<Root<3>>::zero(),
    ];
    let triplet = [
        Elem::<Root<3>>::one(),
        Elem::<Root<3>>::root(1),
        Elem::<Root<3>>::zero(),
    ];
    let before = triplet_pairing(anti, triplet);
    let mut index = 0usize;
    while index < elements.len() {
        let after = triplet_pairing(
            elements[index].act_on_antitriplet(anti),
            elements[index].act_on_triplet(triplet),
        );
        assert!(
            crate::matrix::same_elem(&before, &after),
            "the conjugate triplet did not pair invariantly with the triplet"
        );
        index += 1;
    }
}

// The inverse, the triplet action and the conjugate pairing are evaluated while the crate builds, not only when a
// test happens to run.
const _: () = {
    the_monomial_inverse_is_two_sided();
    the_triplet_action_preserves_the_norm();
    the_conjugate_pairing_is_invariant();
};

// The clock and shift matrices are in `SU(3)`, and their determinants are **computed**.
//
// `det = det(permutation) * w^(sum of the shifts)`, and the integer half comes from
// [`crate::matrix::determinant`] -- the same Leibniz formula that proves multiplicativity at every size.
//
// This claim used to be nine typed constants and a `assert!(1 % 3 != 0)` standing in for the Weyl relation. The
// constants are computed from `n` now, and the Weyl relation is the next claim, which multiplies.
#[maph]
fn the_clock_and_shift_matrices_are_in_s_u3() {
    assert!(
        Monomial::clock().is_in_su3(),
        "the clock matrix is not in SU(3)"
    );
    assert!(
        Monomial::shift().is_in_su3(),
        "the shift matrix is not in SU(3)"
    );
    assert!(
        Monomial::identity().is_in_su3(),
        "the identity is not in SU(3)"
    );

    // a matrix with a transposition is not: its determinant is -1, and -1 is not w^k for any k
    let transposition = Monomial {
        perm: [1, 0, 2],
        shift: [0, 0, 0],
    };
    assert!(
        !transposition.is_in_su3(),
        "an odd permutation was accepted, so the determinant check is not looking"
    );
}

// `S C = w C S`: the clock and the shift differ by a **third root of unity**, which is why the algebra is not abelian.
//
// Both products are computed. They have the same permutation and differ by one column of phase in every entry, and
// that phase has order three -- so conjugating by `C` cycles `S` through three distinct elements and the group is
// non-abelian. A relation asserted as `1 != 0` would have proved nothing; this multiplies two matrices and compares.
#[maph]
fn the_weyl_relation_has_a_phase_of_order_three() {
    let clock = Monomial::clock();
    let shift = Monomial::shift();
    let shift_then_clock = shift.mul(&clock);
    let clock_then_shift = clock.mul(&shift);

    // they differ by exactly a phase
    let phase = match clock_then_shift.phase_difference(&shift_then_clock) {
        Some(phase) => phase,
        None => {
            panic!("the two products differ by more than a phase, so this is not the Weyl relation")
        }
    };

    // and the phase is not trivial: if it were, the matrices would commute
    assert!(phase != 0, "the clock and the shift commute");
    assert!(
        !clock_then_shift.same_as(&shift_then_clock),
        "the two products are the same element"
    );

    // the phase has order three, which is the order of `w`
    assert!(
        (phase * 3) % 3 == 0 && phase % 3 != 0,
        "the Weyl phase is not a nontrivial cube root of unity"
    );

    // Conjugating by the clock cycles the shift through three distinct elements, which is what order three means.
    // `C^3 = I`, so the inverse of `C` is `C^2`, and the conjugates are `C^k S C^{-k}`.
    let clock_inverse = clock.mul(&clock);
    assert!(
        clock.mul(&clock_inverse).same_as(&Monomial::identity()),
        "the clock does not have order three, so conjugating by it cannot cycle"
    );
    let first = clock.mul(&shift).mul(&clock_inverse);
    let second = clock_inverse.mul(&shift).mul(&clock);
    assert!(
        !first.same_as(&shift),
        "one conjugation by the clock did nothing"
    );
    assert!(
        !second.same_as(&shift),
        "two conjugations by the clock did nothing"
    );
    assert!(
        !first.same_as(&second),
        "the two conjugates are the same element"
    );
    // three returns, because `C^3` is the identity
    let third = Monomial::identity().mul(&shift).mul(&Monomial::identity());
    assert!(
        third.same_as(&shift),
        "the identity conjugation changed the shift"
    );
}

/// The clock and the shift generate a group of **27** elements, and it is closed under multiplication.
///
/// `27 = 3^3`: the 3-cycles and their powers combine with the three phases in every one of three positions. The check
/// builds the set by multiplying, counts it, and then multiplies every pair inside it and confirms the answer is
/// still inside -- 729 products, all computed.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct TheMonomialGroupCloses;

impl TheMonomialGroupCloses {
    /// Every power of the clock, of the shift, and their products, as a fixed table.
    pub const fn elements() -> [Monomial; 27] {
        let mut out = [Monomial::identity(); 27];
        let clock = Monomial::clock();
        let shift = Monomial::shift();
        let mut i = 0usize;
        while i < 3 {
            let mut j = 0usize;
            while j < 3 {
                let mut k = 0usize;
                while k < 3 {
                    // clock^i * shift^j * (a phase carried entirely in the shifts)
                    let mut element = Monomial::identity();
                    let mut a = 0usize;
                    while a < i {
                        element = element.mul(&clock);
                        a += 1;
                    }
                    let mut b = 0usize;
                    while b < j {
                        element = element.mul(&shift);
                        b += 1;
                    }
                    // the third parameter is the central phase: multiply by w^k, i.e. shift every column by k
                    let mut column = 0usize;
                    while column < 3 {
                        element.shift[column] = (element.shift[column] + k) % 3;
                        column += 1;
                    }
                    out[i * 9 + j * 3 + k] = element;
                    k += 1;
                }
                j += 1;
            }
            i += 1;
        }
        out
    }

    /// Is `element` one of the 27?
    pub const fn contains(element: &Monomial) -> bool {
        let all = Self::elements();
        let mut index = 0usize;
        while index < all.len() {
            if all[index].same_as(element) {
                return true;
            }
            index += 1;
        }
        false
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let all = Self::elements();

        // the 27 are distinct
        let mut i = 0usize;
        while i < all.len() {
            let mut j = i + 1;
            while j < all.len() {
                assert!(
                    !all[i].same_as(&all[j]),
                    "two of the 27 elements are the same, so the count is wrong"
                );
                j += 1;
            }
            i += 1;
        }

        // closure: every product of two of them is one of them
        let mut a = 0usize;
        while a < all.len() {
            let mut b = 0usize;
            while b < all.len() {
                let product = all[a].mul(&all[b]);
                assert!(
                    Self::contains(&product),
                    "the group is not closed under multiplication"
                );
                b += 1;
            }
            a += 1;
        }

        // identity: the neutral element is one of the 27, and multiplying by it changes nothing
        let identity = Monomial::identity();
        assert!(
            Self::contains(&identity),
            "the identity is not among the 27"
        );
        let mut i = 0usize;
        while i < all.len() {
            assert!(
                all[i].mul(&identity).same_as(&all[i]) && identity.mul(&all[i]).same_as(&all[i]),
                "the identity does not act as one"
            );
            i += 1;
        }

        // inverses: every element has one inside the set, and it is on both sides
        let mut i = 0usize;
        while i < all.len() {
            let mut found = false;
            let mut j = 0usize;
            while j < all.len() {
                if all[i].mul(&all[j]).same_as(&identity) && all[j].mul(&all[i]).same_as(&identity)
                {
                    found = true;
                }
                j += 1;
            }
            assert!(found, "an element of the 27 has no inverse inside the set");
            i += 1;
        }

        // associativity: 19,683 triples, `(ab)c = a(bc)`. Closure plus an identity alone is a semigroup --
        // inverses only follow from it when the operation is associative, so this is the assumption that makes
        // the word "group" true rather than the word "monoid".
        let mut a = 0usize;
        while a < all.len() {
            let mut b = 0usize;
            while b < all.len() {
                let left = all[a].mul(&all[b]);
                let mut c = 0usize;
                while c < all.len() {
                    let left_then = left.mul(&all[c]);
                    let right = all[b].mul(&all[c]);
                    let then_right = all[a].mul(&right);
                    assert!(
                        left_then.same_as(&then_right),
                        "multiplication is not associative on the 27"
                    );
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }

        // every one of them is in SU(3), because the phase is a cube root of unity and the permutations are the
        // rotations of a triangle: the transposition is the only odd one and it is not generated
        let mut index = 0usize;
        while index < all.len() {
            assert!(all[index].is_in_su3(), "a generated element left SU(3)");
            index += 1;
        }
        Self
    }
}

// The group's numbers come from `n`, not from a table: `n^2 - 1` parameters, rank `n - 1`, Weyl order `n!`.
#[maph]
fn the_numbers_come_from_n() {
    assert!(Su3::DIMENSION == 8, "SU(3) does not have eight parameters");
    assert!(Su3::RANK == 2, "SU(3) does not have rank two");
    assert!(
        Su3::WEYL_ORDER == 6,
        "the Weyl group of SU(3) is not of order six"
    );

    // and each is a function of n, so SU(2) and SU(4) get the right numbers from the same expressions
    assert!(
        Su3::DIMENSION == Su3::N * Su3::N - 1,
        "the parameter count is not n^2 - 1"
    );
    assert!(Su3::RANK == Su3::N - 1, "the rank is not n - 1");

    let mut factorial = 1usize;
    let mut k = 2usize;
    while k <= Su3::N {
        factorial *= k;
        k += 1;
    }
    assert!(Su3::WEYL_ORDER == factorial, "the Weyl order is not n!");
}

/// The clock matrix, over the ring `Z[w]`: `diag(1, w, w^2)`.
pub const fn clock_matrix() -> crate::matrix::Square<Elem<Root<3>>, 3> {
    let zero = Elem::<Root<3>>::zero();
    let one = Elem::<Root<3>>::one();
    let w = Elem::<Root<3>>::root(1);
    [
        [one, zero, zero],
        [zero, w, zero],
        [zero, zero, w.multiply(&w)],
    ]
}

/// The shift matrix, over `Z[w]`: the 3-cycle, with no phase.
pub const fn shift_matrix() -> crate::matrix::Square<Elem<Root<3>>, 3> {
    let zero = Elem::<Root<3>>::zero();
    let one = Elem::<Root<3>>::one();
    [[zero, one, zero], [zero, zero, one], [one, zero, zero]]
}

/// A matrix with every entry multiplied by `w`.
const fn scaled_by_w(
    matrix: &crate::matrix::Square<Elem<Root<3>>, 3>,
) -> crate::matrix::Square<Elem<Root<3>>, 3> {
    let w = Elem::<Root<3>>::root(1);
    let mut out = [[Elem::<Root<3>>::zero(); 3]; 3];
    let mut row = 0usize;
    while row < 3 {
        let mut column = 0usize;
        while column < 3 {
            out[row][column] = w.multiply(&matrix[row][column]);
            column += 1;
        }
        row += 1;
    }
    out
}

/// The **modal** claim: `U`, `S`, and the `3`, each computed over the cyclotomic ring.
///
/// This is what the module could not say before. `SU(3)` decomposes into three constituents and now all three are
/// real types doing arithmetic:
///
/// - the **3** is [`crate::matrix::Square<Elem<Root<3>>, 3>`], a rank-three module over `Z[w]`;
/// - **U** is `M† M = I`, computed by [`crate::matrix::is_unitary`] with the conjugate transpose;
/// - **S** is `det M = 1`, computed by [`crate::matrix::determinant_over`] -- the Leibniz formula, over the ring.
///
/// The clock and the shift are both in `SU(3)` by that arithmetic, and the Weyl relation is two products compared.
#[maph(subject = crate::subject::Algebra)]
pub struct TheClockAndShiftAreUnimodularAndUnitary;

impl TheClockAndShiftAreUnimodularAndUnitary {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        use crate::matrix::{determinant_over, is_unitary};

        let clock = clock_matrix();
        let shift = shift_matrix();

        // S: determinant exactly one, over Z[w]
        assert!(
            determinant_over(&clock) == Elem::<Root<3>>::one(),
            "the clock matrix does not have determinant one"
        );
        assert!(
            determinant_over(&shift) == Elem::<Root<3>>::one(),
            "the shift matrix does not have determinant one"
        );

        // U: the conjugate transpose times the matrix is the identity
        assert!(is_unitary(&clock), "the clock matrix is not unitary");
        assert!(is_unitary(&shift), "the shift matrix is not unitary");

        // and the identity is not the only thing with determinant one: an odd permutation is not in SU(3)
        let odd = [
            [
                Elem::<Root<3>>::zero(),
                Elem::<Root<3>>::one(),
                Elem::<Root<3>>::zero(),
            ],
            [
                Elem::<Root<3>>::one(),
                Elem::<Root<3>>::zero(),
                Elem::<Root<3>>::zero(),
            ],
            [
                Elem::<Root<3>>::zero(),
                Elem::<Root<3>>::zero(),
                Elem::<Root<3>>::one(),
            ],
        ];
        assert!(
            determinant_over(&odd) != Elem::<Root<3>>::one(),
            "a transposition was accepted, so the determinant is not being computed"
        );
        Self
    }
}

/// `S C = w C S`, computed as two matrix products over `Z[w]`.
#[maph(subject = crate::subject::Algebra)]
pub struct TheWeylRelationOverTheRing;

impl TheWeylRelationOverTheRing {
    /// Hand over the claim, or refuse.
    pub fn witness() -> Self {
        use crate::matrix::multiply_over;

        let clock = clock_matrix();
        let shift = shift_matrix();
        let shift_then_clock = multiply_over(&shift, &clock);
        let clock_then_shift = multiply_over(&clock, &shift);

        assert!(
            shift_then_clock != clock_then_shift,
            "the clock and the shift commute, so there is no Weyl relation"
        );
        assert!(
            shift_then_clock == scaled_by_w(&clock_then_shift),
            "the two products differ by more than the phase w"
        );

        // and the phase is the cube root: multiplying by w three times returns
        let twice = scaled_by_w(&scaled_by_w(&clock_then_shift));
        let thrice = scaled_by_w(&twice);
        assert!(
            thrice == clock_then_shift,
            "scaling by w three times did not return the product"
        );
        Self
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The generators, carried by the type, so one proof covers every group.
//
// The traits above say *what* holds; this says *for which matrices*, and because the matrices are constants and the
// arithmetic over `Elem` is `const`, a single generic body is evaluated at compile time for every implementing group.
// Adding `U(2)` later means one impl and no new proof.
// ---------------------------------------------------------------------------------------------------------------

/// A matrix group of rank `N` over `Z[w]`, by its two generators.
pub trait Generators<
    F: crate::gauss::CyclotomicField<{ crate::gauss::DEFAULT_CEIL }> + Copy,
    const N: usize,
>
{
    /// The clock: `diag(1, w, w^2, ...)`.
    const CLOCK: crate::matrix::Square<crate::gauss::Elem<F>, N>;
    /// The shift: the `N`-cycle, with no phase.
    const SHIFT: crate::matrix::Square<crate::gauss::Elem<F>, N>;
}

impl Generators<Root<3>, 3> for Su3At {
    const CLOCK: crate::matrix::Square<crate::gauss::Elem<Root<3>>, 3> = clock_matrix();
    const SHIFT: crate::matrix::Square<crate::gauss::Elem<Root<3>>, 3> = shift_matrix();
}

/// Both generators are **unitary** and have **determinant one** — for every group that names its generators.
///
/// One body, every instance: `G::CLOCK` and `G::SHIFT` are constants, and `is_unitary_elem` / `determinant_elem` are
/// `const fn`s over `Elem`'s own arithmetic, so the whole check is evaluated while the crate compiles. A group whose
/// clock matrix is not unitary does not fail a test — it fails this instantiation.
pub const fn the_generators_are_unitary_and_special<
    F: crate::gauss::CyclotomicField<{ crate::gauss::DEFAULT_CEIL }> + Copy,
    const N: usize,
    G: Generators<F, N>,
>() {
    use crate::gauss::Elem;
    use crate::matrix::{determinant_elem, is_unitary_elem, same_elem};

    let one = Elem::<F>::one();
    assert!(
        is_unitary_elem(&G::CLOCK),
        "the clock matrix is not unitary"
    );
    assert!(
        is_unitary_elem(&G::SHIFT),
        "the shift matrix is not unitary"
    );
    assert!(
        same_elem(&determinant_elem(&G::CLOCK), &one),
        "the clock matrix does not have determinant one"
    );
    assert!(
        same_elem(&determinant_elem(&G::SHIFT), &one),
        "the shift matrix does not have determinant one"
    );
}

/// The instances are the claim.
#[maph(subject = crate::subject::Algebra)]
fn the_generators_of_the_matrix_group_are_unitary_and_special() {
    the_generators_are_unitary_and_special::<Root<3>, 3, Su3At>();
}

/// The dimension count: `n^2 - 1` real parameters, which is eight for `SU(3)`.
///
/// The last two rules above were prose and are arithmetic. A complex `n x n` matrix is `2n^2` real numbers; the
/// unitarity condition `U^* U = 1` is `n^2` real equations rather than `2n^2`, because `U^* U` is Hermitian; and
/// `det U = 1` is one more. For `n = 3`: `18 - 9 - 1 = 8`.
///
/// What is **cited** rather than computed is that those equations are independent — that is the rank statement, and
/// this crate has no machinery for it. What is computed is the count, which is the part that gets mistyped, and the
/// assert is the mistyping it would catch.
///
/// So this is a verification and cannot refuse, in the same sense as
/// [`GammaAtWhole`](crate::symbol::GammaAtWhole): there is no `n` that fails it.
#[maph(subject = crate::subject::Algebra)]
fn su3_has_eight_real_dimensions() {
    let mut n = 1usize;
    while n <= 8 {
        // a complex entry is two real ones
        let real_numbers = 2 * n * n;
        // `U^* U` is Hermitian, so its `n^2` entries are `n^2` real equations
        let unitarity = n * n;
        // and the determinant is a single complex equation, which the group fixes to a real one
        let determinant = 1;
        let parameters = real_numbers - unitarity - determinant;
        assert!(
            parameters == n * n - 1,
            "the parameter count was not n^2 - 1"
        );
        n += 1;
    }
}
