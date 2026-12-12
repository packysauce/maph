//! The Riemann–Hurwitz bookkeeping: what a ramified map of the sphere has to spend.
//!
//! This is arithmetic over a **list of integers** — how many sheets meet over each branch point — and it lived in
//! `geometry::cone` because the cone is the picture of it. `analysis` was reaching up into `geometry` for four
//! functions that never touch a shape, which is the same finding as `Frac` in `lemniscate`: the file's name was older
//! than its contents.
//!
//! ```text
//!   excess(m)      = m - 1                    the turns one branch point spends
//!   defect(points) = sum of excess            what a whole list spends
//!   budget(d)      = 2d - 2                   what a degree-d map has to spend
//! ```
//!
//! `geometry::cone` keeps the claims about `|zeta|` being a cone at a zero, and re-exports these, so
//! `crate::cone::budget` still resolves.

/// The turns a cone point has, which is its multiplicity: a simple zero gathers one turn.
///
/// ```
/// use maph::ramification::turns;
///
/// assert_eq!(turns(1), 1);
/// assert_eq!(turns(7), 7);
/// ```
pub const fn turns(multiplicity: usize) -> usize {
    assert!(multiplicity >= 1, "a cone has an order of at least one");
    multiplicity
}

/// The turns a cone point spends out of the surface's budget: `order - 1`.
///
/// ```
/// use maph::cone::excess;
///
/// assert_eq!(excess(1), 0);   // flat
/// assert_eq!(excess(4), 3);   // four turns gathered, three of them new
/// ```
pub const fn excess(multiplicity: usize) -> usize {
    turns(multiplicity) - 1
}

/// The defect a list of cone points spends: `sum of (index - 1)`.
///
/// This is the second half of Riemann–Hurwitz, and it is a **sum over a structure** rather than an expression. The
/// list is the ramification data of a specific map: which points of the target are branch points, and how many sheets
/// meet over each. For `z -> z^d` on the sphere the list is `[(0, d), (infinity, d)]` and the defect is `2d - 2`.
///
/// A third branch point would spend more than the budget allows, which is the check's whole point: the sum is walked,
/// so an over-spent list is a refusal and not a tautology.
pub const fn defect(points: &[usize]) -> usize {
    let mut total = 0usize;
    let mut index = 0usize;
    while index < points.len() {
        total += excess(points[index]);
        index += 1;
    }
    total
}

/// The ramification of `z -> z^d` on the sphere: two branch points, each of index `d`.
///
/// The sphere sampled as data rather than as an expression: `[0, infinity]`. A **double cover** is the `d = 2` case,
/// and its two branch points are exactly the ones [`crate::cover::DoubleCover`] does *not* have on the circle -- which
/// is why that cover cannot refuse and this one can.
pub const fn ramification_of_power_map(degree: usize) -> [usize; 2] {
    [degree, degree]
}

/// What a degree-`d` map of the sphere has to spend: `2d - 2`.
///
/// ```
/// use maph::cone::budget;
///
/// assert_eq!(budget(1), 0);    // a one-to-one map of the sphere is unramified
/// assert_eq!(budget(2), 2);    // z -> z^2 has two cone points
/// assert_eq!(budget(5), 8);
/// ```
pub const fn budget(degree: usize) -> usize {
    assert!(
        degree >= 1,
        "a map of the sphere has a degree of at least one"
    );
    2 * degree - 2
}
