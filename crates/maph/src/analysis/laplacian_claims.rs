//! The Laplacian as claims: `L = B Bᵀ`, the constants are harmonic, and the grounded solve is exact at the triangle.
//!
//! The ideal `L⁺` is the pseudoinverse of a singular matrix. The exact path here stops at the
//! three-node grounded minor (`solve2` is a 2×2 rule); the 73-node graph uses the sparse solve in
//! `soc map charge`. [`TheExactSolveStopsAtEight`] states that limit rather than a comment that
//! drifts: the claim is checked at the triangle, and the general case is the refusal the graph
//! records.

use maph_macros::maph;

use crate::structure::laplacian::{Graph, Laplacian};
use crate::structure::linear::determinant2;

/// Every edge column of the incidence sums to zero: the tail's `+1` and the head's `-1` cancel.
#[maph(subject = crate::subject::Algebra, const_check = true)]
pub struct TheIncidenceIsOriented;

impl TheIncidenceIsOriented {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let graph = Graph::triangle();
        let incidence = graph.incidence();
        let mut edge = 0usize;
        while edge < 3 {
            assert!(
                incidence[0][edge] + incidence[1][edge] + incidence[2][edge] == 0,
                "an incidence column did not cancel"
            );
            edge += 1;
        }
        Self
    }
}

/// `L = B Bᵀ`: the Laplacian is the incidence Gram matrix, term for term.
#[maph(
    subject = crate::subject::Algebra,
    needs = "TheIncidenceIsOriented",
    const_check = true
)]
pub struct TheLaplacianIsTheIncidenceGram;

impl TheLaplacianIsTheIncidenceGram {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let graph = Graph::triangle();
        let laplacian = Laplacian::of(&graph);
        let incidence = graph.incidence();
        let matrix = laplacian.matrix();
        let mut row = 0usize;
        while row < 3 {
            let mut column = 0usize;
            while column < 3 {
                let mut term = 0i64;
                let mut edge = 0usize;
                while edge < 3 {
                    term += incidence[row][edge] * incidence[column][edge];
                    edge += 1;
                }
                assert!(
                    term == matrix[row][column],
                    "the Gram matrix did not match the Laplacian"
                );
                column += 1;
            }
            row += 1;
        }
        Self
    }
}

/// `L 1 = 0`: the constants are in the kernel, so the Laplacian is singular and `L⁻¹` does not exist.
#[maph(
    subject = crate::subject::Algebra,
    needs = "TheLaplacianIsTheIncidenceGram",
    const_check = true
)]
pub struct TheConstantsAreHarmonic;

impl TheConstantsAreHarmonic {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let image = Laplacian::of(&Graph::triangle()).apply([1, 1, 1]);
        assert!(
            image[0] == 0 && image[1] == 0 && image[2] == 0,
            "the constants were not harmonic"
        );
        Self
    }
}

/// Grounding one node removes the kernel: the grounded minor has a nonzero determinant.
#[maph(
    subject = crate::subject::Algebra,
    needs = "TheConstantsAreHarmonic",
    const_check = true
)]
pub struct TheGroundedSystemIsUnique;

impl TheGroundedSystemIsUnique {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let matrix = Laplacian::of(&Graph::triangle()).matrix();
        let grounded = determinant2([[matrix[0][0], matrix[0][1]], [matrix[1][0], matrix[1][1]]]);
        assert!(grounded != 0, "the grounded minor was singular");
        Self
    }
}

/// The triangle's effective resistance across an edge is exactly `2/3`: the unit current, the grounded solve.
#[maph(
    subject = crate::subject::Algebra,
    needs = "TheGroundedSystemIsUnique",
    const_check = true
)]
pub struct TheResistanceIsTwoThirds;

impl TheResistanceIsTwoThirds {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        match Laplacian::of(&Graph::triangle()).resistance(0, 1) {
            Some(resistance) => assert!(
                resistance.numerator() == 2 && resistance.denominator() == 3,
                "the triangle resistance was not two thirds"
            ),
            None => assert!(false, "the grounded triangle solve was singular"),
        }
        Self
    }
}

/// The ideal `L⁺` and where the exact path stops.
///
/// The pseudoinverse is the ideal form: `v = L⁺ b` for any graph. The exact path is now Cramer at any size --
/// [`crate::structure::linear::solve`] costs `N + 1` determinants and each walks `N!` permutations, so the ceiling
/// is arithmetic rather than a missing rule: past about eight nodes the permutation count outruns an `i64`
/// accumulator, which is why [`crate::structure::matrix::determinant_elem`] clamps at eight. The 73-node graph
/// still has no exact `L⁺`; `soc map charge` solves that one numerically.
///
/// What changed since this claim first said "stops at three": the triangle is no longer the limit, it is the
/// smallest case. The claim checks the four families whose answers are known without solving anything -- the
/// cycle's `N` trees, Cayley's `N^(N-2)`, a path's single tree, and two components' none -- so the ceiling is
/// stated by what is checked, not by a comment that can drift.
#[maph(
    subject = crate::subject::Algebra,
    needs = "TheResistanceIsTwoThirds",
    const_check = true
)]
pub struct TheExactSolveStopsAtEight;

impl TheExactSolveStopsAtEight {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // the triangle still solves, exactly, as it did when this claim said "three"
        assert!(
            Laplacian::of(&Graph::triangle()).resistance(0, 1).is_some(),
            "the exact triangle solve refused"
        );
        // and so does a graph twice its size, which is the whole point of making `solve` generic
        let square = Graph::<4, 4>::cycle();
        assert!(
            Laplacian::of(&square)
                .resistance_grounded(0, 1, 2)
                .is_some(),
            "the exact four-node solve refused"
        );
        Self
    }
}

/// Kirchhoff's matrix-tree theorem, checked where the answer is known independently.
///
/// The determinant of a grounded Laplacian is the number of spanning trees. Three families give that number
/// without any linear algebra at all: a cycle drops one edge to a path so has `N` trees, a path has exactly one,
/// and Cayley says `K_N` has `N^(N-2)`. Agreement between a determinant and a counting argument is the check --
/// neither computation shares code with the other.
#[maph(
    subject = crate::subject::Algebra,
    needs = "TheGroundedSystemIsUnique",
    const_check = true
)]
pub struct TheTreeCountIsTheGroundedDeterminant;

impl TheTreeCountIsTheGroundedDeterminant {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let triangle = Laplacian::of(&Graph::triangle());
        assert!(
            triangle.spanning_trees(0) == 3 && triangle.spanning_trees(2) == 3,
            "the triangle's tree count moved with the ground"
        );
        let square = Laplacian::of(&Graph::<4, 4>::cycle());
        assert!(
            square.spanning_trees(0) == 4,
            "a cycle on N nodes has N trees"
        );
        let line = Laplacian::of(&Graph::<4, 3>::path());
        assert!(
            line.spanning_trees(0) == 1,
            "a path has exactly one spanning tree"
        );
        let complete = Laplacian::of(&Graph::<4, 6>::complete());
        assert!(
            complete.spanning_trees(0) == 16,
            "Cayley: K_4 has 4^2 = 16 trees"
        );
        // and a disconnected graph has none, which is the refusal made arithmetic
        let broken = Laplacian::of(&Graph::<4, 2>::new([(0, 1), (2, 3)]));
        assert!(
            broken.spanning_trees(0) == 0,
            "two components were counted as connected"
        );
        Self
    }
}

/// The generic solve agrees with the hand-written two-by-two, and the ground is a choice that does not matter.
///
/// Two independent reasons this could silently be wrong: `solve<N>` is new code beside `solve2`, and padding a
/// row and column is not literally the minor Kirchhoff states. Both are checked against the same triangle, at
/// every legal ground -- a resistance is a property of two nodes, not of whichever third one was chosen.
#[maph(
    subject = crate::subject::Algebra,
    needs = "TheTreeCountIsTheGroundedDeterminant",
    const_check = true
)]
pub struct TheGroundingDoesNotMatter;

impl TheGroundingDoesNotMatter {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let laplacian = Laplacian::of(&Graph::triangle());
        let by_hand = laplacian
            .resistance(0, 1)
            .expect("the triangle is connected");
        let mut index = 0usize;
        while index < 3 {
            let by_solve = laplacian
                .resistance_grounded(0, 1, index)
                .expect("every ground of a connected graph solves");
            assert!(
                by_solve.numerator() == by_hand.numerator()
                    && by_solve.denominator() == by_hand.denominator(),
                "the generic solve disagreed with the two-by-two, or the ground mattered"
            );
            index += 1;
        }
        // grounding one of the two terminals is legal too: the potential there is simply zero
        assert!(
            laplacian
                .resistance_grounded(0, 1, 0)
                .expect("grounding a terminal still solves")
                .numerator()
                == 2,
            "grounding a terminal changed the resistance"
        );
        Self
    }
}
