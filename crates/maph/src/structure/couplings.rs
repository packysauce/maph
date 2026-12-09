//! A deliberately silly coupling lookup over the eight SI labels.
//!
//! The **matrix is the input**. The determinant is derived from it (by fraction-free Bareiss elimination), the pair
//! coupling is derived from it, and the labels are a decoration. Nothing here carries a determinant as a type
//! parameter: a tweak to one entry changes the determinant, and the new value comes out of the same function.

use core::marker::PhantomData;

use crate::defined::Defined;
use crate::matrix::{Matrix, determinant_bareiss, multiply};
use maph_macros::maph;

/// Text equality, because `==` on `&str` is not const.
const fn same_text(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0usize;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

/// The SI labels, as a function rather than a global constant. The first seven are the base units; the eighth is the
/// radian, kept as a label rather than a dimension.
pub const fn units<const N: usize>() -> [&'static str; N] {
    let labels = [
        "second", "metre", "kilogram", "ampere", "kelvin", "mole", "candela", "radian",
    ];
    let mut out = [""; N];
    let mut index = 0usize;
    while index < N && index < labels.len() {
        out[index] = labels[index];
        index += 1;
    }
    out
}

/// The standard lookup: a unit upper triangle, the diagonal `2, 3, 7, 1, ...`, and a unit lower triangle. The two
/// triangular factors have determinant one, so the determinant of the dense product is the diagonal product.
const fn standard_table<const N: usize>() -> Matrix<N> {
    let mut upper = [[0i64; N]; N];
    let mut diagonal = [[0i64; N]; N];
    let mut lower = [[0i64; N]; N];
    let mut index = 0usize;
    while index < N {
        diagonal[index][index] = if index == 0 {
            2
        } else if index == 1 {
            3
        } else if index == 2 {
            7
        } else {
            1
        };
        let mut column = 0usize;
        while column < N {
            if column >= index {
                upper[index][column] = 1;
            }
            if column <= index {
                lower[index][column] = 1;
            }
            column += 1;
        }
        index += 1;
    }
    multiply(&multiply(&upper, &diagonal), &lower)
}

/// An `N x N` universe. The table is the whole state; every other quantity is a function of it.
pub struct Universe<const N: usize> {
    table: Matrix<N>,
}

impl<const N: usize> Universe<N> {
    /// A universe from its table.
    pub const fn new(table: Matrix<N>) -> Self {
        Self { table }
    }

    /// The table itself.
    pub const fn table(&self) -> Matrix<N> {
        self.table
    }

    /// The coupling of two units, by index.
    pub const fn coupling(&self, left: usize, right: usize) -> i64 {
        self.table[left][right]
    }

    /// The determinant, derived from the table.
    ///
    /// ```
    /// use maph::structure::couplings::Universe;
    ///
    /// let standard = Universe::<8>::standard();
    /// assert_eq!(standard.determinant(), 42);
    ///
    /// // a tweak to the matrix changes the derived value; the type does not carry it
    /// let mut table = standard.table();
    /// table.swap(0, 1);
    /// let tweaked = Universe::<8>::new(table);
    /// assert_eq!(tweaked.determinant(), -42);
    /// ```
    pub const fn determinant(&self) -> i64 {
        determinant_bareiss(&self.table)
    }

    /// The labels.
    pub const fn units() -> [&'static str; N] {
        units::<N>()
    }

    /// The standard universe: the matrix above, and whatever determinant it happens to have.
    pub const fn standard() -> Self {
        Self::new(standard_table::<N>())
    }
}

/// A universe built from its table. The operator accepts any matrix; the determinant is derived, not demanded.
///
/// ```
/// use maph::structure::couplings::{Universe, si_couplings};
///
/// const _: () = { let _ = si_couplings::<8>(Universe::<8>::standard().table()); };
/// ```
#[maph(
    subject = crate::subject::UnitsPhysics,
    tex = r"\operatorname{SiCouplings}(M) = \det M",
    typst = "SiCouplings(M)",
    definition = r"\operatorname{SiCouplings}(M) = \det M"
)]
pub const fn si_couplings<const N: usize>(table: Matrix<N>) -> SiCouplingsAt<N> {
    let universe = Universe::<N>::new(table);
    // the determinant is an output; computing it is the operator's whole job
    let _ = universe.determinant();
    SiCouplingsAt(PhantomData)
}

impl<const N: usize> Defined for SiCouplingsAt<N> {}

/// The standard table's determinant is forty-two, and the labels are the SI ones.
///
/// The determinant is **derived**: swap two rows of the same table and the function below returns `-42` instead.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_si_couplings_have_a_determinant_of_forty_two() {
    let universe = Universe::<8>::standard();
    let determinant = universe.determinant();
    assert!(determinant == 42, "the standard coupling determinant moved");
    assert!(
        determinant * 137 != 1,
        "the determinant was the universal coupling constant"
    );
    let labels = Universe::<8>::units();
    assert!(
        same_text(labels[0], "second") && same_text(labels[7], "radian"),
        "the SI labels moved"
    );
    let _ = si_couplings::<8>(universe.table());
}
