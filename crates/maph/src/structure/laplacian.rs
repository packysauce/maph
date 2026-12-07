//! The graph Laplacian, as a matrix before it is an inverse.
//!
//! `L = B Bᵀ` is the whole object. The constants are in its kernel, so it is singular and
//! `L v = b` has no unique solution until one node is grounded or the mean is fixed. The
//! ideal `L⁺` is therefore not a call to an inverse; the grounded solve is what the exact
//! [`crate::structure::linear::solve`] does, at any number of nodes.
//!
//! The const matrices are [`crate::structure::matrix::Matrix`]. The grounding is done by padding rather than by
//! deleting a row and a column: every array here stays at size `N`, so there is no `N - 1` to express in types,
//! and the padded determinant *is* the spanning-tree count by Kirchhoff's matrix-tree theorem. That is why
//! `None` from [`Laplacian::resistance`] means "disconnected" and not "the arithmetic gave up".

use crate::lemniscate::Frac;
use crate::structure::linear::{solve, solve2};
use crate::structure::matrix::{self, Matrix};

/// A graph with `N` nodes and `E` edges, as a table of `(tail, head)` pairs held inline.
///
/// The edges are stored by value, the way [`Matrix`] stores its entries: a `const fn` cannot hand out a
/// `'static` reference to something it built (there is no const `Box::leak`), so an owning array is the only
/// shape that lets `cycle()` and `complete()` construct a graph at all. It also means a graph is `Copy`, which
/// a reference-to-a-table never was.
#[derive(Clone, Copy, Debug)]
pub struct Graph<const N: usize, const E: usize> {
    edges: [(usize, usize); E],
}

impl Graph<3, 3> {
    /// The triangle: one node per corner, one edge per side.
    pub const fn triangle() -> Self {
        Self {
            edges: [(0, 1), (1, 2), (2, 0)],
        }
    }
}

impl<const N: usize, const E: usize> Graph<N, E> {
    /// A graph from an explicit edge table, for the cases the named families do not cover.
    pub const fn new(edges: [(usize, usize); E]) -> Self {
        Self { edges }
    }

    /// The cycle on `N` nodes, which needs exactly `N` edges -- checked here rather than in the type, because
    /// `{ N * (N - 1) / 2 }` in a parameter position is refused ("generic parameters may not be used in const
    /// operations", README "sharp edges"). A wrong count is a panic at build time, not a silent truncation.
    pub const fn cycle() -> Self {
        assert!(E == N, "a cycle on N nodes has N edges");
        let mut edges = [(0usize, 0usize); E];
        let mut index = 0usize;
        while index < E {
            edges[index] = (index, (index + 1) % N);
            index += 1;
        }
        Self { edges }
    }

    /// The complete graph on `N` nodes, needing `binom(N, 2)` edges.
    pub const fn complete() -> Self {
        assert!(E == N * (N - 1) / 2, "K_N has binom(N,2) edges");
        let mut edges = [(0usize, 0usize); E];
        let mut slot = 0usize;
        let mut left = 0usize;
        while left < N {
            let mut right = left + 1;
            while right < N {
                edges[slot] = (left, right);
                slot += 1;
                right += 1;
            }
            left += 1;
        }
        Self { edges }
    }

    /// The path on `N` nodes: `N - 1` edges in a line, so asking for a different count is a refusal.
    pub const fn path() -> Self {
        assert!(E + 1 == N, "a path on N nodes has N-1 edges");
        let mut edges = [(0usize, 0usize); E];
        let mut index = 0usize;
        while index < E {
            edges[index] = (index, index + 1);
            index += 1;
        }
        Self { edges }
    }
}

impl<const N: usize, const E: usize> Graph<N, E> {
    /// The edges, as `(tail, head)` pairs.
    pub const fn edges(&self) -> &[(usize, usize); E] {
        &self.edges
    }

    /// The incidence `B`: one row per node, one column per edge, `+1` at the tail and `-1` at the head.
    pub const fn incidence(&self) -> [[i64; E]; N] {
        let mut incidence = [[0i64; E]; N];
        let mut edge = 0usize;
        while edge < E {
            let (tail, head) = self.edges[edge];
            incidence[tail][edge] = 1;
            incidence[head][edge] = -1;
            edge += 1;
        }
        incidence
    }
}

/// `L = B Bᵀ`: the incidence Gram matrix. Singular, with the constants in its kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Laplacian<const N: usize> {
    matrix: Matrix<N>,
}

impl<const N: usize> Laplacian<N> {
    /// The Laplacian of a graph: `B Bᵀ`, assembled edge by edge.
    ///
    /// An edge `(u, v)` contributes the rank-one `b bᵀ` with `b[u] = 1` and `b[v] = -1`, so the
    /// whole matrix costs `O(E)` and the dense incidence is never built. The incidence is still the
    /// certificate: [`crate::analysis::laplacian_claims::the_laplacian_is_the_incidence_gram`] checks that
    /// this shortcut is the same matrix on the triangle.
    pub const fn of<const E: usize>(graph: &Graph<N, E>) -> Self {
        let mut matrix = [[0i64; N]; N];
        let mut edge = 0usize;
        while edge < E {
            let (tail, head) = graph.edges[edge];
            matrix[tail][tail] += 1;
            matrix[head][head] += 1;
            matrix[tail][head] -= 1;
            matrix[head][tail] -= 1;
            edge += 1;
        }
        Self { matrix }
    }

    /// The matrix itself.
    pub const fn matrix(&self) -> Matrix<N> {
        self.matrix
    }

    /// `L v`, the Laplacian applied to a vector.
    pub const fn apply(&self, vector: [i64; N]) -> [i64; N] {
        let mut out = [0i64; N];
        let mut row = 0usize;
        while row < N {
            let mut column = 0usize;
            let mut term = 0i64;
            while column < N {
                term += self.matrix[row][column] * vector[column];
                column += 1;
            }
            out[row] = term;
            row += 1;
        }
        out
    }

    /// The grounded system as a nonsingular matrix: row `ground` becomes `e_ground`, its column becomes zero.
    ///
    /// Deleting the row and column would give an `(N - 1) x (N - 1)` minor, which is what Kirchhoff states and
    /// what a paper proves. Padding instead keeps every array at size `N` -- no `N - 1` to spell in types -- and
    /// costs nothing: the determinant of the padded matrix equals that of the deleted minor, because expanding
    /// along the ground's row leaves exactly one nonzero entry. So this returns the tree count, not something
    /// merely proportional to it.
    pub const fn grounded(&self, ground: usize) -> Matrix<N> {
        let mut padded = self.matrix;
        let mut index = 0usize;
        while index < N {
            padded[ground][index] = 0;
            padded[index][ground] = 0;
            index += 1;
        }
        padded[ground][ground] = 1;
        padded
    }

    /// The effective resistance between two nodes, with a third node held at zero volts.
    ///
    /// Unit current enters at `from` and leaves at `to`; the answer is the potential difference. `None` when the
    /// grounded system is singular, which by the matrix-tree theorem means the graph has no spanning tree -- so
    /// the refusal names a property of the graph rather than a limit of the arithmetic.
    pub const fn resistance_grounded(&self, from: usize, to: usize, ground: usize) -> Option<Frac> {
        if from == to {
            return Some(Frac::zero());
        }
        let system = self.grounded(ground);
        // the right-hand side lives in the same padded coordinates: the ground injects nothing
        let mut current = [0i64; N];
        current[from] = 1;
        current[to] = -1;
        current[ground] = 0;
        match solve(system, current) {
            Some(potential) => Some(potential[from].sub(&potential[to])),
            None => None,
        }
    }

    /// The number of spanning trees, as the determinant of any grounded form.
    ///
    /// Kirchhoff's matrix-tree theorem, stated as a method rather than a paragraph: the value is independent of
    /// which node is grounded, and a graph with none returns zero.
    pub const fn spanning_trees(&self, ground: usize) -> i64 {
        matrix::determinant(&self.grounded(ground))
    }
}

impl Laplacian<3> {
    /// The effective resistance between two distinct nodes of a three-node graph, with the third grounded.
    ///
    /// Kept as the exact `solve2` on the reduced minor, because it is the certificate that the generic
    /// [`Laplacian::resistance_grounded`] agrees with the old hand-written two-by-two: same triangle, same
    /// `2/3`, two different programs.
    pub const fn resistance(&self, from: usize, to: usize) -> Option<Frac> {
        let matrix = self.matrix;
        let reduced = [
            [matrix[from][from], matrix[from][to]],
            [matrix[to][from], matrix[to][to]],
        ];
        match solve2(reduced, [1, -1]) {
            Some(potential) => Some(potential[0].sub(&potential[1])),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::linear::determinant2;

    #[test]
    fn the_triangle_laplacian_annihilates_the_constants() {
        let graph = Graph::triangle();
        let laplacian = Laplacian::of(&graph);
        assert_eq!(laplacian.apply([1, 1, 1]), [0, 0, 0]);
    }

    #[test]
    fn the_triangle_laplacian_is_the_incidence_gram() {
        let graph = Graph::triangle();
        let laplacian = Laplacian::of(&graph);
        assert_eq!(laplacian.matrix(), [[2, -1, -1], [-1, 2, -1], [-1, -1, 2]]);
        let incidence = graph.incidence();
        let mut product = [[0i64; 3]; 3];
        let mut row = 0usize;
        while row < 3 {
            let mut column = 0usize;
            while column < 3 {
                let mut edge = 0usize;
                while edge < 3 {
                    product[row][column] += incidence[row][edge] * incidence[column][edge];
                    edge += 1;
                }
                column += 1;
            }
            row += 1;
        }
        assert_eq!(product, laplacian.matrix());
    }

    #[test]
    fn the_grounded_minor_is_nonsingular() {
        let matrix = Laplacian::of(&Graph::triangle()).matrix();
        assert_eq!(
            determinant2([[matrix[0][0], matrix[0][1]], [matrix[1][0], matrix[1][1]]]),
            3
        );
    }

    #[test]
    fn the_triangle_resistance_is_two_thirds() {
        let laplacian = Laplacian::of(&Graph::triangle());
        let resistance = laplacian.resistance(0, 1).expect("a connected triangle");
        assert_eq!((resistance.numerator(), resistance.denominator()), (2, 3));
    }
}
