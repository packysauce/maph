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
//! [`refining_never_loses_a_zero`] evaluates the square at two resolutions and checks the count cannot *fall*, which
//! is the one-sided thing that is actually true: a coarse polygon walks past crossings and never invents one.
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
//! use maph::contour::{Complex, roots_inside, winding_image};
//!
//! // (z - 1 - i)(z + 1) has one root inside the square from the origin to eight, so the image
//! // winds once around zero
//! let roots = [Complex::new(1, 1), Complex::new(-1, 0)];
//! assert_eq!(roots_inside(&roots, 8), 1);
//! assert_eq!(winding_image(&roots, 8, 2), 1);
//! ```

pub use crate::unitary::Complex;
use maph_macros::maph;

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
/// use maph::contour::{square, winding_upto};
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
/// use maph::contour::{winding_of, Complex};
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
/// use maph::contour::{polynomial, Complex};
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
/// use maph::contour::{roots_inside, Complex};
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

/// Twice the cosine of the angle from `b` to `a`, times both moduli: positive exactly when the turn is under a
/// quarter turn each way, and a **half turn** total.
///
/// This is `Re(a * conj(b))`, so the test needs no transcendental function, no `pi`, and no rounding -- which is what
/// makes a sampling criterion a claim rather than an estimate.
pub const fn subtends_under_a_half_turn(a: Complex, b: Complex) -> bool {
    a.re * b.re + a.im * b.im > 0
}

/// Does every step of this polygon's image subtend less than a half turn about the origin?
///
/// The certificate [`the_half_turn_test_certifies_the_count`] consumes, and the criterion that says how fine a
/// polygon has to be: fine enough that no single step can walk past the far side.
pub const fn every_step_under_a_half_turn(roots: &[Complex], size: i64, step: i64) -> bool {
    let (image, live) = image_of(roots, size, step);
    if live < 2 {
        return false;
    }
    let mut index = 0usize;
    while index < live {
        if !subtends_under_a_half_turn(image[index], image[(index + 1) % live]) {
            return false;
        }
        index += 1;
    }
    true
}

/// Is this step's image **smaller than the value it starts from**: `|f(b) - f(a)|^2 < |f(a)|^2`?
///
/// This is the step criterion, and it is the mean value inequality written discretely rather than bounded. The
/// continuous form says a step `h` is fine when `h < min|f| / max|f'|`; here the change `|Δf|` is *measured* at the
/// two endpoints instead of bounded by a derivative, so the comparison is exact integer arithmetic and no bound on
/// `f'` has to be derived at all.
///
/// It implies [`subtends_under_a_half_turn`] by the law of cosines, and the algebra is one line: expanding
/// `|b - a|^2 < |a|^2` gives `|b|^2 < 2 Re(b * conj(a))`, and `|b|^2` is not negative, so the real part is positive.
pub const fn smaller_than_the_value(a: Complex, b: Complex) -> bool {
    let dr = b.re - a.re;
    let di = b.im - a.im;
    dr * dr + di * di < a.re * a.re + a.im * a.im
}

/// Does every step of this polygon's image shrink by less than the value it starts from?
///
/// The strictest of the three tests, and the one a caller can use to *choose* a step rather than check one: it is
/// exactly "the change is smaller than the thing being changed", measured.
pub const fn every_step_smaller_than_the_value(roots: &[Complex], size: i64, step: i64) -> bool {
    let (image, live) = image_of(roots, size, step);
    if live < 2 {
        return false;
    }
    let mut index = 0usize;
    while index < live {
        if !smaller_than_the_value(image[index], image[(index + 1) % live]) {
            return false;
        }
        index += 1;
    }
    true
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
/// use maph::contour::{winding_image, Complex};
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
/// The root sets the two computations are compared on.
///
/// The first four are the ones this claim was written with: small, comfortably inside the polygon's resolution, and
/// all of them agreeing with the coarse walk. The rest are the ones that **break the coarse walk** -- four roots
/// crowded inside a unit of each other, whose images a step of two walks straight past. A table that only holds the
/// first four is a table that cannot tell a correct algorithm from an under-sampled one, which is how
/// [`RefinementChangesNothing`] came to be believed.
pub const ROOT_SETS: [&[Complex]; 8] = [
    &[Complex::new(1, 1), Complex::new(-1, 0)],
    &[Complex::new(1, 2), Complex::new(2, 1), Complex::new(-3, -3)],
    // every root outside, so this loop winds not at all -- the case a table of interesting sets forgets
    &[Complex::new(-3, -3), Complex::new(9, 9)],
    &[Complex::new(3, 3), Complex::new(5, 2), Complex::new(9, 9)],
    &[Complex::new(2, 6), Complex::new(6, 2)],
    &[
        Complex::new(4, 4),
        Complex::new(2, 2),
        Complex::new(2, 3),
        Complex::new(1, 1),
    ],
    &[
        Complex::new(2, 2),
        Complex::new(2, 3),
        Complex::new(6, 6),
        Complex::new(1, 1),
    ],
    &[
        Complex::new(4, 4),
        Complex::new(2, 2),
        Complex::new(2, 3),
        Complex::new(6, 6),
        Complex::new(1, 1),
    ],
];

// The winding number is the number of roots inside, by two unrelated computations.
//
// ```
// use maph::contour::TheWindingNumberCountsTheZeros;
//
// let _ = TheWindingNumberCountsTheZeros::witness();
// ```
#[maph]
fn the_winding_number_counts_the_zeros() {
    let mut which = 0usize;
    let mut seen = [false; 7];
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let inside = roots_inside(roots, 8);
        let counted = winding_image(roots, 8, 1);
        assert!(
            counted == inside as i64,
            "the winding number disagreed with the count of roots"
        );
        seen[inside] = true;
        which += 1;
    }
    // the table has to contain more than one answer, or agreement proves nothing
    let mut represented = 0usize;
    let mut size = 0usize;
    while size < seen.len() {
        if seen[size] {
            represented += 1;
        }
        size += 1;
    }
    assert!(represented >= 4, "the table had too few distinct counts");
}

/// A polygon whose every step turns less than half a turn is fine enough: its winding is the count.
///
/// This is the **band**, stated as an inequality rather than as an empirical edge. The sampled image is a chord walk,
/// and a chord walk misses a crossing when one step jumps over the far side of the origin. Require that no step ever
/// does -- `Re(f(b) * conj(f(a))) > 0`, a half turn, computed in integers -- and the walk cannot have skipped one.
///
/// It is a certificate and not a characterisation, and that distinction is the claim below rather than a caveat: the
/// test is **sufficient**, and [`the_half_turn_test_is_also_necessary`] is the false converse kept as a fault.
///
/// ```
/// use maph::contour::{
///     every_step_under_a_half_turn, roots_inside, the_half_turn_test_certifies_the_count, winding_image,
///     ROOT_SETS,
/// };
///
/// // a comfortable set is certified at the fine resolution
/// assert!(every_step_under_a_half_turn(ROOT_SETS[0], 8, 1));
///
/// // a crowded one is not certified at **any** resolution this square can express -- and its count still comes out
/// // right, which is the gap the certificate exists to name: agreement is not evidence
/// let crowded = ROOT_SETS[5];
/// assert!(!every_step_under_a_half_turn(crowded, 8, 1));
/// assert!(winding_image(crowded, 8, 1) == roots_inside(crowded, 8) as i64);
///
/// assert!(the_half_turn_test_certifies_the_count());
/// ```
#[maph(
    subject = crate::subject::Analysis,
    fault("a walk that agrees is a walk that was certified", the_half_turn_test_is_also_necessary)
)]
pub fn the_half_turn_test_certifies_the_count() -> bool {
    let mut which = 0usize;
    let mut certified = 0usize;
    let mut uncertified = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut step = 1i64;
        while step <= 4 {
            if every_step_under_a_half_turn(roots, 8, step) {
                certified += 1;
                if winding_image(roots, 8, step) != roots_inside(roots, 8) as i64 {
                    return false;
                }
            } else {
                uncertified += 1;
            }
            step += 1;
        }
        which += 1;
    }
    // both sides of the test have to occur, or "the certificate implies the answer" is the answer being always true
    certified > 0 && uncertified > 0
}

/// The damaged sibling: a walk that agrees with the count must have been certified.
///
/// The converse fails, and it fails the way a converse about sampling always fails -- agreement can be luck. Some
/// walks step past a half turn and still come back with the right number, which is exactly why a count that merely
/// matches is not evidence and a certificate is.
/// The damaged sibling of the certificate: a walk that agrees with the count must have been certified.
///
/// The converse fails the way a converse about sampling always fails -- agreement can be luck. Some walks step past
/// a half turn and still come back with the right number, which is exactly why a count that merely matches is not
/// evidence and a certificate is.
pub fn the_half_turn_test_is_also_necessary() -> bool {
    let mut which = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut step = 1i64;
        while step <= 4 {
            let agrees = winding_image(roots, 8, step) == roots_inside(roots, 8) as i64;
            if agrees && !every_step_under_a_half_turn(roots, 8, step) {
                return false;
            }
            step += 1;
        }
        which += 1;
    }
    true
}

/// A step whose image shrinks by less than its value cannot subtend a half turn — the law of cosines, as arithmetic.
///
/// Three tests sit in a nest, and each one implies the next:
///
/// ```text
///   |Δf|^2 < |f|^2          the change is smaller than the value          this claim
///         ⟹  Re(f' * conj f) > 0     no step passes the far side           the certificate
///         ⟹  winding == count        the walk cannot have skipped one     the answer
/// ```
///
/// The first implication is the law of cosines: `|b - a|^2 < |a|^2` expands to `|b|^2 < 2 Re(b conj a)`, so the real
/// part is positive whatever `|b|` is. That is why a step criterion can be a *derivation* rather than a table of
/// resolutions that happened to work.
///
/// The converse fails at the middle step -- the half-turn test is weaker, so walks pass it that this one refuses --
/// and that is the fault below rather than a defect.
#[maph(
    subject = crate::subject::Analysis,
    fault("a walk the half-turn test accepts is a walk this one accepts", the_half_turn_test_is_also_necessary)
)]
pub fn the_cosine_law_gives_the_step_rule() -> bool {
    let mut which = 0usize;
    let mut strict = 0usize;
    let mut lenient = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut step = 1i64;
        while step <= 4 {
            if every_step_smaller_than_the_value(roots, 8, step) {
                strict += 1;
                if !every_step_under_a_half_turn(roots, 8, step) {
                    return false;
                }
            } else {
                lenient += 1;
            }
            step += 1;
        }
        which += 1;
    }
    // strictness has to be real: some walk must pass the weak test and fail the strong one
    strict > 0 && lenient > 0
}

/// The damaged sibling: the two step tests accept the same walks.
///
/// It agrees wherever the strong test holds -- and there it must, since the strong one is stronger -- and dies on the
/// walks the half-turn test accepts while the cosine law refuses. A fault that agrees on the easy half of its domain
/// and fails on the other is doing its job.
pub fn the_step_tests_accept_the_same_walks() -> bool {
    let mut which = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut step = 1i64;
        while step <= 4 {
            if every_step_under_a_half_turn(roots, 8, step)
                != every_step_smaller_than_the_value(roots, 8, step)
            {
                return false;
            }
            step += 1;
        }
        which += 1;
    }
    true
}

/// The turns **add** when the factors multiply, which is why a count is a sum.
///
/// `f = (z - r_1) ... (z - r_n)`, and a product of complex numbers adds its arguments: the winding of the product is
/// the sum of the windings of the factors. Each factor winds once if its root is inside and not at all if it is
/// outside, so the total is the number of roots inside -- which is the argument principle, stated as the arithmetic
/// of angles rather than as an integral of `f'/f`.
///
/// This is the mechanism [`the_winding_number_counts_the_zeros`] checks only the *outcome* of. Two computations of
/// the same count agreeing is a coincidence until the count is shown to decompose.
#[maph]
fn the_turns_add_when_the_factors_multiply() {
    let mut which = 0usize;
    let mut distinct = 0usize;
    let mut carried = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let whole = winding_image(roots, 8, 1);
        let mut sum = 0i64;
        let mut index = 0usize;
        while index < roots.len() {
            // one factor on its own: the image of `z - r`, a square shifted by the root
            sum += winding_image(&[roots[index]], 8, 1);
            index += 1;
        }
        assert!(
            whole == sum,
            "the product's winding was not the sum of its factors'"
        );
        if whole > 0 {
            distinct += 1;
        }
        if sum == 0 {
            carried += 1;
        }
        which += 1;
    }
    // the table has to contain loops that wind and loops that do not, or the sum proves nothing
    assert!(
        distinct > 0 && carried > 0,
        "every loop wound the same amount"
    );
}

/// A single factor winds **at most once**, and this survives a polygon too coarse for the product.
///
/// `z - r` is degree one: its image is the square translated, and a translated square encloses the origin once or
/// never. So the sampling that loses crossings for a degree-five product cannot lose one here -- which is the whole
/// difficulty in one line. The resolution a contour needs scales with the degree of what is being walked, and a
/// simple factor is the case that never needs care.
#[maph]
fn a_single_factor_winds_at_most_once() {
    let mut which = 0usize;
    let mut wound = 0usize;
    let mut missed = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut index = 0usize;
        while index < roots.len() {
            let inside = roots_inside(&[roots[index]], 8) as i64;
            // steps one **and** two: the coarse polygon is still exact for a single factor
            let mut step = 1i64;
            while step <= 2 {
                let counted = winding_image(&[roots[index]], 8, step);
                assert!(
                    counted == inside,
                    "a single factor wound differently from its root's position"
                );
                assert!(
                    counted == 0 || counted == 1,
                    "a single factor wound more than once"
                );
                step += 1;
            }
            if inside == 1 {
                wound += 1;
            } else {
                missed += 1;
            }
            index += 1;
        }
        which += 1;
    }
    assert!(
        wound > 0 && missed > 0,
        "every factor landed on the same side"
    );
}

/// A finer polygon on the same square never **loses** a zero.
///
/// This was `RefinementChangesNothing`, which asserted equality, and that was false: four roots crowded inside a unit
/// of each other have images so close that a step of two walks straight past their crossings, and the coarse count
/// came out at 2 where the fine count was 4. The claim passed because its witnesses were four comfortable sets --
/// the shape of a check that cannot fail.
///
/// What is true is one-sided. Refining a polygon can only **find** crossings, never invent one, so the coarse count is
/// at most the fine count -- and the shortfall is exactly what sampling missed. Equality is the special case nobody
/// should have assumed, and it is preserved here as the damaged sibling.
///
/// ```
/// use maph::contour::{refining_never_loses_a_zero, refinement_changes_nothing};
///
/// // the family includes sets the coarse walk undercounts, so the weak form holds and the strong one does not
/// assert!(refining_never_loses_a_zero(8));
/// assert!(!refinement_changes_nothing(8));
/// ```
#[maph(
    subject = crate::subject::Analysis,
    fault("refining a polygon never changed the count", refinement_changes_nothing)
)]
pub fn refining_never_loses_a_zero(size: usize) -> bool {
    let size = size as i64;
    let mut which = 0usize;
    let mut undercounted = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let coarse = winding_image(roots, size, 2);
        let fine = winding_image(roots, size, 1);
        if coarse > fine {
            return false;
        }
        if coarse < fine {
            undercounted += 1;
        }
        which += 1;
    }
    // and the claim has to be able to fail: some set must actually be undercounted, or "never exceeds" is vacuous
    undercounted > 0
}

/// The damaged sibling: refinement never **changed** the integer, so a coarse polygon is as good as a fine one.
///
/// It agrees on the four comfortable sets and dies on the crowded ones, which is the shape a fault should have: not
/// false everywhere, but false exactly where the sampling stopped being able to see.
pub fn refinement_changes_nothing(size: usize) -> bool {
    let size = size as i64;
    let mut which = 0usize;
    while which < ROOT_SETS.len() {
        if winding_image(ROOT_SETS[which], size, 2) != winding_image(ROOT_SETS[which], size, 1) {
            return false;
        }
        which += 1;
    }
    size > 0
}

/// Walking the image backwards gives the opposite integer.
///
/// ```
/// use maph::contour::ReversalFlipsTheSign;
///
/// let _ = ReversalFlipsTheSign::witness();
/// ```
#[maph(subject = crate::subject::Analysis, const_check = true)]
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
