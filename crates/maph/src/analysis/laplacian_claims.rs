//! The Laplacian as claims: `L = B Bᵀ`, `L 1 = 0`, Kirchhoff's tree count, and the resistance at the triangle.
//!
//! Seven statements, each a computation on the same three objects, and each one **calls** the one below it: the
//! columns cancel, so the Gram form holds; the Gram form holds, so the constants are in the kernel; the kernel is one
//! dimensional, so grounding a node removes it; a grounded Laplacian is nonsingular, so the resistance is defined; and
//! a nonsingular minor is a determinant, which Kirchhoff counts trees with. There is no premise list — the dependency
//! is a call the compiler evaluates, and `carry deps` reads it off the body.

use maph_macros::maph;

use crate::structure::laplacian::{Graph, Laplacian};
use crate::structure::linear::determinant2;

/// Every incidence column sums to zero: each edge sends `+1` out of its tail and `-1` out of its head, and the two
/// cancel.
///
/// This is what "oriented" means as arithmetic, and it is the step that makes `L 1 = 0` follow from `L = B Bᵀ`
/// instead of resting on a second argument.
#[maph(subject = crate::subject::Algebra)]
fn every_incidence_column_sums_to_zero() {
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
}

/// `L = B Bᵀ`: the Laplacian is the incidence Gram matrix, term for term.
#[maph(subject = crate::subject::Algebra)]
fn the_laplacian_is_the_incidence_gram() {
    // the Gram form is what an oriented incidence *is*: the columns cancel, so the rows pair up through the edges
    let _ = every_incidence_column_sums_to_zero();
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
}

/// `L 1 = 0`: the constants lie in the kernel, so the Laplacian is singular and `L⁻¹` does not exist.
///
/// It follows from the two claims above — `Bᵀ 1` is the column sums, which are zero — so the body asks for them
/// rather than asserting the conclusion on its own.
#[maph(subject = crate::subject::Algebra)]
fn the_constants_lie_in_the_kernel() {
    let _ = the_laplacian_is_the_incidence_gram();
    let image = Laplacian::of(&Graph::triangle()).apply([1, 1, 1]);
    assert!(
        image[0] == 0 && image[1] == 0 && image[2] == 0,
        "the constants were not in the kernel"
    );
}

/// Grounding one node removes the kernel: the grounded minor has a nonzero determinant.
#[maph(subject = crate::subject::Algebra)]
fn grounding_one_node_removes_the_kernel() {
    // a kernel is a whole subspace; deleting its coordinate is what makes the minor invertible
    let _ = the_constants_lie_in_the_kernel();
    let matrix = Laplacian::of(&Graph::triangle()).matrix();
    let grounded = determinant2([[matrix[0][0], matrix[0][1]], [matrix[1][0], matrix[1][1]]]);
    assert!(grounded != 0, "the grounded minor was singular");
}

/// The triangle's effective resistance across an edge is exactly `2/3`: the unit current, the grounded solve.
#[maph(subject = crate::subject::Algebra)]
fn the_triangle_resistance_is_two_thirds() {
    let _ = grounding_one_node_removes_the_kernel();
    match Laplacian::of(&Graph::triangle()).resistance(0, 1) {
        Some(resistance) => assert!(
            resistance.numerator() == 2 && resistance.denominator() == 3,
            "the triangle resistance was not two thirds"
        ),
        None => assert!(false, "the grounded triangle solve was singular"),
    }
}

/// The exact solve reaches past the triangle: a four-node cycle grounds and solves where the two-by-two cannot.
///
/// The pseudoinverse is the ideal form, `v = L⁺ b` for any graph. The exact path is Cramer at any size —
/// [`crate::structure::linear::solve`] costs `N + 1` determinants and each walks `N!` permutations, so the ceiling is
/// arithmetic rather than a missing rule. This claim is the smallest case where that general path is exercised, named
/// for what it checks rather than for the ceiling it used to state: "stops at three" was a comment that drifted, and
/// "stops at eight" was a bound about `determinant_elem`'s accumulator, not about this solve.
#[maph(subject = crate::subject::Algebra)]
fn the_exact_solve_reaches_the_four_cycle() {
    let _ = the_triangle_resistance_is_two_thirds();
    // the triangle solves exactly, and so does a graph twice its size
    assert!(
        Laplacian::of(&Graph::triangle()).resistance(0, 1).is_some(),
        "the exact triangle solve refused"
    );
    let square = Graph::<4, 4>::cycle();
    assert!(
        Laplacian::of(&square)
            .resistance_grounded(0, 1, 2)
            .is_some(),
        "the exact four-node solve refused"
    );
}

/// Kirchhoff's matrix-tree theorem: the grounded determinant counts spanning trees, checked where the count is known
/// without any linear algebra.
///
/// Three families give the number independently — a cycle drops one edge and so has `N` trees, a path has exactly one,
/// and Cayley says `K_N` has `N^(N-2)`. Agreement between a determinant and a counting argument is the check, and
/// neither computation shares code with the other.
#[maph(subject = crate::subject::Algebra)]
fn the_grounded_determinant_counts_spanning_trees() {
    let _ = grounding_one_node_removes_the_kernel();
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
}

/// The resistance is a property of two nodes, not of whichever third one was chosen as the ground.
///
/// Two independent things could silently be wrong here: `solve<N>` is new code beside `solve2`, and padding a row and a
/// column is not literally the minor Kirchhoff states. Both are checked against the same triangle at every legal
/// ground.
#[maph(subject = crate::subject::Algebra)]
fn the_resistance_does_not_depend_on_the_ground() {
    let _ = the_grounded_determinant_counts_spanning_trees();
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
}
