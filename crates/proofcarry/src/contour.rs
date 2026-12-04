//! The contour integral, counted -- and the argument principle as an integer identity.
//!
//! # What the integral actually says
//!
//! ```text
//!   (1 / 2 pi i) * closed integral of  f'/f   =   (zeros inside)  -  (poles inside)
//! ```
//!
//! The left side is a complex number that happens to be a **whole number**: it is the number of times the image
//! curve goes round the origin. For a polynomial there are no poles, so the statement is that a winding number
//! equals a count of roots -- two integers, computed by two unrelated means and compared.
//!
//! # Why this is exact here
//!
//! ```text
//!   the count of roots      read off the roots themselves
//!   the winding number      signed crossings of a ray by the image polygon
//! ```
//!
//! [`TheWindingNumberCountsTheZeros`] compares them for polynomials whose roots are known by construction, on a
//! square that no root sits on. Nothing is approximated and no contour is chosen cleverly: the square is a
//! square, and the roots are where they are.
//!
//! # What is not free, and is checked
//!
//! [`RefinementChangesNothing`] evaluates the square at twice the resolution and gets the same integer.
//! [`ReversalFlipsTheSign`] checks the orientation half, because a sign error there is invisible in every
//! symmetric example.
//!
//! But the refinement is stable only **once the polygon is fine enough**, and a test found the edge of that
//! window: at four corners per side a chord is a straight line between two points of the image curve, and the
//! chord can cut across the very thing being counted. Then the polygon winds zero times around a region that
//! holds two roots. So a polygon is an approximation to the curve and the argument principle is about the curve
//! -- the same lesson as `explicit`'s band, in a different coordinate system.
//!
//! ```
//! use proofcarry::contour::{Complex, roots_inside, winding_image};
//!
//! // (z - 1 - i)(z + 1) has one root inside the square from the origin to eight, so the image
//! // winds once around zero
//! let roots = [Complex::new(1, 1), Complex::new(-1, 0)];
//! assert_eq!(roots_inside(&roots, 8), 1);
//! assert_eq!(winding_image(&roots, 8, 2), 1);
//! ```

pub use crate::unitary::Complex;

/// How many vertices the largest polygon here can hold.
pub const CAPACITY: usize = 48;

/// The square from the origin to `(size, size)`, walked counter-clockwise and sampled every `step`, closed by
/// repeating the first vertex. Hands back the vertices and how many of them are live.
pub const fn square(size: i64, step: i64) -> ([Complex; CAPACITY], usize) {
    let mut out = [Complex::zero(); CAPACITY];
    let mut count = 0usize;
    let mut along = 0i64;
    // bottom edge, rightward
    while along < size && count < CAPACITY {
        out[count] = Complex::new(along, 0);
        count += 1;
        along += step;
    }
    along = 0;
    // right edge, upward
    while along < size && count < CAPACITY {
        out[count] = Complex::new(size, along);
        count += 1;
        along += step;
    }
    along = 0;
    // top edge, leftward
    while along < size && count < CAPACITY {
        out[count] = Complex::new(size - along, size);
        count += 1;
        along += step;
    }
    along = 0;
    // left edge, downward
    while along < size && count < CAPACITY {
        out[count] = Complex::new(0, size - along);
        count += 1;
        along += step;
    }
    if count < CAPACITY {
        out[count] = out[0];
        count += 1;
    }
    (out, count)
}

/// The number of times a closed polygon goes round the origin, from its vertices and how many are live.
///
/// ```
/// use proofcarry::contour::{square, winding_upto};
///
/// // four sides of one step, closed by repeating the first vertex
/// let (vertices, live) = square(4, 4);
/// assert_eq!(live, 5);
/// // the square itself goes round the origin; its image under a polynomial is what that is used for
/// assert_eq!((vertices[1].re, vertices[1].im), (4, 0));
/// ```
pub const fn winding_upto(points: &[Complex; CAPACITY], live: usize) -> i64 {
    let mut total = 0i64;
    let mut index = 0usize;
    while index + 1 < live && index + 1 < CAPACITY {
        let a = points[index];
        let b = points[index + 1];
        total += crossing(a, b);
        index += 1;
    }
    total
}

/// One edge's contribution to the winding number: signed crossings of the positive real ray.
const fn crossing(a: Complex, b: Complex) -> i64 {
    let rise = b.im - a.im;
    // the crossing point's x, multiplied through by `rise`; at a crossing `rise` is never zero
    let numerator = a.re * rise - (b.re - a.re) * a.im;
    if a.im <= 0 && b.im > 0 {
        // upward, so `rise` is positive and a positive numerator is a crossing to the right of the origin
        if numerator > 0 {
            return 1;
        }
    } else if a.im > 0 && b.im <= 0 {
        // downward, so `rise` is negative and the inequality flips
        if numerator < 0 {
            return -1;
        }
    }
    0
}

/// The same count for a slice, for callers that build their own polygon.
///
/// ```
/// use proofcarry::contour::{winding_of, Complex};
///
/// // a square that does not sit on the ray, so every crossing is unambiguous
/// let lap = [
///     Complex::new(1, 1),
///     Complex::new(-1, 1),
///     Complex::new(-1, -1),
///     Complex::new(1, -1),
///     Complex::new(1, 1),
/// ];
/// assert_eq!(winding_of(&lap), 1);
/// // and the same walk read backwards goes the other way
/// let reversed: Vec<_> = lap.iter().rev().copied().collect();
/// assert_eq!(winding_of(&reversed), -1);
/// ```
pub fn winding_of(points: &[Complex]) -> i64 {
    let mut total = 0i64;
    for pair in points.windows(2) {
        total += crossing(pair[0], pair[1]);
    }
    total
}

/// A polynomial given by its roots, evaluated at a point: the product of `z - root`.
///
/// ```
/// use proofcarry::contour::{polynomial, Complex};
///
/// // (z - 1)(z + 1) at 3 is 8
/// let roots = [Complex::new(1, 0), Complex::new(-1, 0)];
/// assert_eq!(polynomial(&roots, Complex::new(3, 0)).re, 8);
/// ```
pub const fn polynomial(roots: &[Complex], at: Complex) -> Complex {
    let mut total = Complex::one();
    let mut index = 0usize;
    while index < roots.len() {
        total = total.mul(&at.sub(&roots[index]));
        index += 1;
    }
    total
}

/// How many of the roots lie strictly inside the open square from the origin.
///
/// ```
/// use proofcarry::contour::{roots_inside, Complex};
///
/// let roots = [Complex::new(1, 1), Complex::new(7, 7), Complex::new(9, 9)];
/// assert_eq!(roots_inside(&roots, 8), 2);
/// ```
pub const fn roots_inside(roots: &[Complex], size: i64) -> usize {
    let mut count = 0usize;
    let mut index = 0usize;
    while index < roots.len() {
        let root = roots[index];
        if root.re > 0 && root.re < size && root.im > 0 && root.im < size {
            count += 1;
        }
        index += 1;
    }
    count
}

/// The image of the square's boundary under the polynomial, and how many vertices are live.
pub const fn image_of(roots: &[Complex], size: i64, step: i64) -> ([Complex; CAPACITY], usize) {
    let (boundary, live) = square(size, step);
    let mut out = [Complex::zero(); CAPACITY];
    let mut index = 0usize;
    while index < live && index < CAPACITY {
        out[index] = polynomial(roots, boundary[index]);
        index += 1;
    }
    (out, live)
}

/// The winding number of the image curve.
///
/// ```
/// use proofcarry::contour::{winding_image, Complex};
///
/// // no roots inside the square, so the image never goes round the origin
/// let roots = [Complex::new(-5, -5)];
/// assert_eq!(winding_image(&roots, 8, 2), 0);
/// ```
pub const fn winding_image(roots: &[Complex], size: i64, step: i64) -> i64 {
    let (image, live) = image_of(roots, size, step);
    winding_upto(&image, live)
}

/// The same walk, read backwards.
pub const fn winding_image_reversed(roots: &[Complex], size: i64, step: i64) -> i64 {
    let (image, live) = image_of(roots, size, step);
    let mut backwards = [Complex::zero(); CAPACITY];
    let mut index = 0usize;
    while index < live && index < CAPACITY {
        backwards[index] = image[live - 1 - index];
        index += 1;
    }
    if live < CAPACITY {
        backwards[live] = backwards[0];
    }
    winding_upto(&backwards, live)
}

/// Roots for the claims: small enough that every image coordinate stays a plain integer.
pub const ROOT_SETS: [&[Complex]; 4] = [
    &[Complex::new(1, 1), Complex::new(-1, 0)],
    &[Complex::new(1, 2), Complex::new(2, 1), Complex::new(-3, -3)],
    &[Complex::new(3, 3), Complex::new(5, 2), Complex::new(9, 9)],
    &[Complex::new(2, 6), Complex::new(6, 2)],
];

/// The winding number is the number of roots inside, by two unrelated computations.
///
/// ```
/// use proofcarry::contour::TheWindingNumberCountsTheZeros;
///
/// let _ = TheWindingNumberCountsTheZeros::witness();
/// ```
pub struct TheWindingNumberCountsTheZeros;

impl TheWindingNumberCountsTheZeros {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut counts = [0usize; 4];
        while which < ROOT_SETS.len() {
            let roots = ROOT_SETS[which];
            let inside = roots_inside(roots, 8);
            let counted = winding_image(roots, 8, 1);
            assert!(
                counted == inside as i64,
                "the winding number disagreed with the count of roots"
            );
            counts[which] = inside;
            which += 1;
        }
        // the table has to contain more than one answer, or agreement proves nothing
        assert!(
            counts[0] != counts[1] || counts[0] != counts[3],
            "every root set had the same count"
        );
        Self
    }
}

/// A finer polygon on the same square gives the same integer.
///
/// ```
/// use proofcarry::contour::RefinementChangesNothing;
///
/// let _ = RefinementChangesNothing::witness();
/// ```
pub struct RefinementChangesNothing;

impl RefinementChangesNothing {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut live = 0usize;
        while which < ROOT_SETS.len() {
            let roots = ROOT_SETS[which];
            // step two first, then one: the same curve at twice the resolution, both fine enough to follow it
            let coarse = winding_image(roots, 8, 2);
            let fine = winding_image(roots, 8, 1);
            assert!(
                coarse == fine,
                "refining the polygon changed the winding number"
            );
            if fine != 0 {
                live += 1;
            }
            which += 1;
        }
        assert!(live > 0, "no root set had a winding at all");
        Self
    }
}

/// Walking the image backwards gives the opposite integer.
///
/// ```
/// use proofcarry::contour::ReversalFlipsTheSign;
///
/// let _ = ReversalFlipsTheSign::witness();
/// ```
pub struct ReversalFlipsTheSign;

impl ReversalFlipsTheSign {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut which = 0usize;
        let mut flipped = 0usize;
        while which < ROOT_SETS.len() {
            let roots = ROOT_SETS[which];
            let forward = winding_image(roots, 8, 2);
            let backward = winding_image_reversed(roots, 8, 2);
            assert!(
                backward == -forward,
                "reversing the walk did not flip the winding number"
            );
            if forward != 0 {
                flipped += 1;
            }
            which += 1;
        }
        assert!(flipped > 0, "nothing had a winding to flip");
        Self
    }
}

impl Copy for TheWindingNumberCountsTheZeros {}
impl Clone for TheWindingNumberCountsTheZeros {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheWindingNumberCountsTheZeros {}
impl crate::claims::Claim for TheWindingNumberCountsTheZeros {}

impl Copy for RefinementChangesNothing {}
impl Clone for RefinementChangesNothing {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for RefinementChangesNothing {}
impl crate::claims::Claim for RefinementChangesNothing {}

impl Copy for ReversalFlipsTheSign {}
impl Clone for ReversalFlipsTheSign {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for ReversalFlipsTheSign {}
impl crate::claims::Claim for ReversalFlipsTheSign {}
