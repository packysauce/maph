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
//! [`the_winding_number_counts_the_zeros`] compares them for polynomials whose roots are known by construction, on a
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
//! use maph::contour::{Complex, Polygon, roots_inside};
//!
//! // (z - 1 - i)(z + 1) has one root inside the square from the origin to eight, so the image
//! // winds once around zero
//! let roots = [Complex::new(1, 1), Complex::new(-1, 0)];
//! assert_eq!(roots_inside(&roots, 8), 1);
//! // seventeen vertices is eight steps of two a side, plus the closing repeat
//! let walk = Polygon::<17>::of(8, 2);
//! assert_eq!(walk.image_of(&roots).winding(), 1);
//! ```

pub use crate::unitary::Complex;
use maph_macros::maph;

/// A square from the origin to `(size, size)`, walked counter-clockwise, sampled every `step`, closed by repeating
/// the first vertex. The number of vertices is the **type**, so a walk that does not fit is a build error rather than
/// a silently shorter loop.
///
/// ```
/// use maph::contour::{Complex, Polygon};
///
/// // eight steps of one a side: thirty-two vertices and the closing repeat
/// let fine = Polygon::<33>::of(8, 1);
/// assert_eq!(fine.live(), 33);
/// // the same square sampled every two: half as many
/// let coarse = Polygon::<17>::of(8, 2);
/// assert_eq!(coarse.live(), 17);
/// // and the polygon itself goes round the origin once
/// assert_eq!(fine.winding(), 1);
/// ```
///
/// This replaces `square(size, step) -> ([Complex; CAPACITY], usize)`, which had a silent ceiling: a thirteen-point
/// square sampled every step needs fifty-three vertices, and the old function quietly stopped at forty-eight. That is
/// the shape of a check that cannot fail, which is why the parameter became a type -- and the ceiling is now a build
/// error rather than a shorter walk:
///
/// ```compile_fail
/// use maph::contour::Polygon;
/// // a square to thirteen needs fifty-three vertices at step one, and this type has seventeen
/// const TOO_SMALL: Polygon<17> = Polygon::<17>::of(13, 1);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Polygon<const POINTS: usize> {
    vertices: [Complex; POINTS],
    live: usize,
}

impl<const POINTS: usize> Polygon<POINTS> {
    /// The walk, refusing a polygon too small to hold it.
    ///
    /// The refusal is an `assert!` in a `const fn`, so it lands at the call site -- and because this is the only
    /// constructor, there is no way to hold a truncated walk.
    pub const fn of(size: i64, step: i64) -> Self {
        assert!(size > 0, "a polygon needs a size");
        assert!(step > 0, "a polygon needs a positive step");
        // four edges of `ceil(size / step)` points, then the closing repeat
        let per_side = (size + step - 1) / step;
        let needed = 4 * per_side as usize + 1;
        assert!(
            needed <= POINTS,
            "the polygon needs more vertices than its type has"
        );
        let mut out = [Complex::zero(); POINTS];
        let mut count = 0usize;
        let mut along = 0i64;
        // bottom edge, rightward
        while along < size && count < POINTS {
            out[count] = Complex::new(along, 0);
            count += 1;
            along += step;
        }
        along = 0;
        // right edge, upward
        while along < size && count < POINTS {
            out[count] = Complex::new(size, along);
            count += 1;
            along += step;
        }
        along = 0;
        // top edge, leftward
        while along < size && count < POINTS {
            out[count] = Complex::new(size - along, size);
            count += 1;
            along += step;
        }
        along = 0;
        // left edge, downward
        while along < size && count < POINTS {
            out[count] = Complex::new(0, size - along);
            count += 1;
            along += step;
        }
        // close the walk: the last vertex is the first again
        out[count] = out[0];
        count += 1;
        Self {
            vertices: out,
            live: count,
        }
    }

    /// The vertices, including the closing repeat.
    pub const fn vertices(&self) -> &[Complex; POINTS] {
        &self.vertices
    }

    /// How many vertices are live, the closing repeat included.
    pub const fn live(&self) -> usize {
        self.live
    }

    /// The same walk with its closing repeat **dropped**, so it is open.
    ///
    /// The control for anything that needs a closed curve: the same points, one fewer, and every telescoping argument
    /// stops working.
    pub const fn opened(&self) -> Self {
        let mut out = [Complex::zero(); POINTS];
        let mut index = 0usize;
        while index + 1 < self.live {
            out[index] = self.vertices[index];
            index += 1;
        }
        Self {
            vertices: out,
            live: self.live - 1,
        }
    }

    /// The number of times the walk goes round the origin.
    pub const fn winding(&self) -> i64 {
        let mut total = 0i64;
        let mut index = 0usize;
        // the walk is already closed, so the last vertex is not paired with a wrap
        while index + 1 < self.live {
            total += crossing(self.vertices[index], self.vertices[index + 1]);
            index += 1;
        }
        total
    }

    /// The image of the walk under a polynomial, and the same live count.
    pub const fn image_of(&self, roots: &[Complex]) -> Image<POINTS> {
        let mut out = [Complex::zero(); POINTS];
        let mut index = 0usize;
        while index < self.live {
            out[index] = polynomial(roots, self.vertices[index]);
            index += 1;
        }
        Image {
            vertices: out,
            live: self.live,
        }
    }
}

/// The image of a walk under a polynomial: same type-level length, same live count, its own winding.
#[derive(Clone, Copy, Debug)]
pub struct Image<const POINTS: usize> {
    vertices: [Complex; POINTS],
    live: usize,
}

impl<const POINTS: usize> Image<POINTS> {
    /// The vertices, including the closing pair.
    pub const fn vertices(&self) -> &[Complex; POINTS] {
        &self.vertices
    }

    /// How many vertices are live.
    pub const fn live(&self) -> usize {
        self.live
    }

    /// `sum over k of w_k (z_{k+1} - z_k)`, the sampled `integral of f dz` along the walk.
    ///
    /// The winding counts crossings and nothing else, which is why it sees a **pole's order** and never its
    /// coefficient: `f/|f|` factors the map through the circle and the constant is destroyed. The moment keeps what the
    /// crossing count throws away -- the magnitudes -- and a winding cannot be recovered from it, nor a coefficient from
    /// the winding. Two accumulators, two invariants.
    ///
    /// For a polynomial this is exact in integers: the values are integers and so are the steps.
    pub const fn moment(&self, walk: &Polygon<POINTS>) -> (i128, i128) {
        let mut real = 0i128;
        let mut imaginary = 0i128;
        let mut index = 0usize;
        // the walk and the image have the same length, so the step comes from the walk
        while index + 1 < self.live && index + 1 < walk.live {
            let here = walk.vertices[index];
            let next = walk.vertices[index + 1];
            let step = Complex::new(next.re - here.re, next.im - here.im);
            let value = self.vertices[index];
            real += value.re as i128 * step.re as i128 - value.im as i128 * step.im as i128;
            imaginary += value.re as i128 * step.im as i128 + value.im as i128 * step.re as i128;
            index += 1;
        }
        (real, imaginary)
    }

    /// The number of times the image goes round the origin.
    pub const fn winding(&self) -> i64 {
        let mut total = 0i64;
        let mut index = 0usize;
        while index + 1 < self.live {
            total += crossing(self.vertices[index], self.vertices[index + 1]);
            index += 1;
        }
        total
    }

    /// The same walk reversed.
    pub const fn reversed(&self) -> Self {
        let mut out = [Complex::zero(); POINTS];
        let mut index = 0usize;
        while index < self.live {
            out[index] = self.vertices[self.live - 1 - index];
            index += 1;
        }
        Self {
            vertices: out,
            live: self.live,
        }
    }

    /// Does every step subtend less than a half turn about the origin?
    pub const fn every_step_under_a_half_turn(&self) -> bool {
        if self.live < 2 {
            return false;
        }
        let mut index = 0usize;
        while index + 1 < self.live {
            if !subtends_under_a_half_turn(self.vertices[index], self.vertices[index + 1]) {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Does every step shrink by less than the value it starts from?
    pub const fn every_step_smaller_than_the_value(&self) -> bool {
        if self.live < 2 {
            return false;
        }
        let mut index = 0usize;
        while index + 1 < self.live {
            if !smaller_than_the_value(self.vertices[index], self.vertices[index + 1]) {
                return false;
            }
            index += 1;
        }
        true
    }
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

/// The image of a walk under a polynomial, for a caller that has already built the walk.
///
/// The one-argument form of [`Polygon::image_of`], kept because a claim often wants the image and nothing else.
pub const fn winding_image<const POINTS: usize>(roots: &[Complex], size: i64, step: i64) -> i64 {
    Polygon::<POINTS>::of(size, step).image_of(roots).winding()
}

/// The same walk reversed: the winding number flips sign.
pub const fn winding_image_reversed<const POINTS: usize>(
    roots: &[Complex],
    size: i64,
    step: i64,
) -> i64 {
    Polygon::<POINTS>::of(size, step)
        .image_of(roots)
        .reversed()
        .winding()
}

/// The image of the square's boundary under the polynomial, as a value with its own winding.
pub const fn image_of<const POINTS: usize>(
    roots: &[Complex],
    size: i64,
    step: i64,
) -> Image<POINTS> {
    Polygon::<POINTS>::of(size, step).image_of(roots)
}

/// Does every step of this walk's image subtend less than a half turn about the origin?
pub const fn every_step_under_a_half_turn<const POINTS: usize>(
    roots: &[Complex],
    size: i64,
    step: i64,
) -> bool {
    Polygon::<POINTS>::of(size, step)
        .image_of(roots)
        .every_step_under_a_half_turn()
}

/// Does every step of this walk's image shrink by less than the value it starts from?
pub const fn every_step_smaller_than_the_value<const POINTS: usize>(
    roots: &[Complex],
    size: i64,
    step: i64,
) -> bool {
    Polygon::<POINTS>::of(size, step)
        .image_of(roots)
        .every_step_smaller_than_the_value()
}

/// The winding number of the image curve.
///
/// ```
/// use maph::contour::{winding_image, Complex};
///
/// // no roots inside the square, so the image never goes round the origin
/// let roots = [Complex::new(-5, -5)];
/// assert_eq!(winding_image::<17>(&roots, 8, 2), 0);
/// ```
///
/// The vertices a square from the origin to eight needs at its finest step: `4 * 8 + 1`.
///
/// The claims sample that square at steps one to four, so they all declare this count and let the step vary at
/// runtime. A polygon of `POINTS` vertices refuses any walk that needs more, which is why the number is a type here
/// and an asserted constant at each call.
pub const FINE_POINTS: usize = 33;

/// The image's winding on the claims' square, at a step.
const fn wound(roots: &[Complex], step: i64) -> i64 {
    winding_image::<FINE_POINTS>(roots, 8, step)
}

/// The half-turn certificate on the claims' square, at a step.
const fn certified(roots: &[Complex], step: i64) -> bool {
    every_step_under_a_half_turn::<FINE_POINTS>(roots, 8, step)
}

/// The cosine-law certificate on the claims' square, at a step.
const fn strict(roots: &[Complex], step: i64) -> bool {
    every_step_smaller_than_the_value::<FINE_POINTS>(roots, 8, step)
}

/// Roots for the claims: small enough that every image coordinate stays a plain integer.
/// The root sets the two computations are compared on.
///
/// The first four are the ones this claim was written with: small, comfortably inside the polygon's resolution, and
/// all of them agreeing with the coarse walk. The rest are the ones that **break the coarse walk** -- four roots
/// crowded inside a unit of each other, whose images a step of two walks straight past. A table that only holds the
/// first four is a table that cannot tell a correct algorithm from an under-sampled one, which is how the equality
/// claim `refinement_changes_nothing` came to be believed.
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

// The winding number is the number of roots inside, by two unrelated computations: `roots_inside` inspects the
// roots' positions, and `wound` walks the image curve and counts crossings. This used to carry a `//` fence naming a
// `TheWindingNumberCountsTheZeros` witness that had already been converted to the `#[maph] fn` below -- a dead
// comment shaped exactly like a doctest.
#[maph]
pub fn the_winding_number_counts_the_zeros() {
    let mut which = 0usize;
    let mut seen = [false; 7];
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let inside = roots_inside(roots, 8);
        let counted = wound(roots, 1);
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
/// assert!(every_step_under_a_half_turn::<33>(ROOT_SETS[0], 8, 1));
///
/// // a crowded one is not certified at **any** resolution this square can express -- and its count still comes out
/// // right, which is the gap the certificate exists to name: agreement is not evidence
/// let crowded = ROOT_SETS[5];
/// assert!(!every_step_under_a_half_turn::<33>(crowded, 8, 1));
/// assert!(winding_image::<33>(crowded, 8, 1) == roots_inside(crowded, 8) as i64);
///
/// assert!(the_half_turn_test_certifies_the_count());
/// ```
#[maph(
    subject = crate::subject::Analysis,
    fault("a walk that agrees is a walk that was certified", the_half_turn_test_is_also_necessary)
)]
pub fn the_half_turn_test_certifies_the_count() -> bool {
    let mut which = 0usize;
    let mut certified_walks = 0usize;
    let mut uncertified = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut step = 1i64;
        while step <= 4 {
            if certified(roots, step) {
                certified_walks += 1;
                if wound(roots, step) != roots_inside(roots, 8) as i64 {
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
    certified_walks > 0 && uncertified > 0
}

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
            let agrees = wound(roots, step) == roots_inside(roots, 8) as i64;
            if agrees && !certified(roots, step) {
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
    let mut strict_count = 0usize;
    let mut lenient = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut step = 1i64;
        while step <= 4 {
            if strict(roots, step) {
                strict_count += 1;
                if !certified(roots, step) {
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
    strict_count > 0 && lenient > 0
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
            if certified(roots, step) != strict(roots, step) {
                return false;
            }
            step += 1;
        }
        which += 1;
    }
    true
}

/// A closed walk's moment against the constant is zero: the steps telescope.
///
/// `f = 1` makes `w_k = 1` for every vertex, so the moment is `sum over k of (z_{k+1} - z_k)` -- a telescoping sum
/// that vanishes exactly, in integers, for any closed walk. That is the base case the moment accumulator has to pass
/// before it can be believed, and it is the one case where the answer is known without a limit.
///
/// The closure is what does it: an **open** walk of the same points gives the total displacement instead of zero, and
/// the claim asserts that too, so dropping the closing repeat cannot pass.
///
/// Two things this is not. It is not Cauchy's theorem -- that needs a limit, and this is one sampled walk. And it is
/// not a test of the *winding*, which for `f = 1` is zero as well: the two accumulators agree on the constant
/// precisely because a constant has no pole to count and no coefficient to lose.
#[maph(subject = crate::subject::Picture)]
fn a_closed_walk_telescopes_against_the_constant() {
    let mut which = 0usize;
    let mut closed_zero = 0usize;
    let mut open_moved = 0usize;
    while which < ROOT_SETS.len() {
        // the walk does not depend on the roots here: the polynomial is the constant one, and the walk is the point
        let walk = Polygon::<FINE_POINTS>::of(8, 1);
        let image = walk.image_of(&[]);
        let (real, imaginary) = image.moment(&walk);
        assert!(
            real == 0 && imaginary == 0,
            "a closed walk did not telescope against the constant"
        );
        closed_zero += 1;
        // the open walk: the same points with the closing repeat dropped, which must not telescope
        let open = walk.opened();
        let open_image = open.image_of(&[]);
        let (open_real, open_imaginary) = open_image.moment(&open);
        if open_real != 0 || open_imaginary != 0 {
            open_moved += 1;
        }
        which += 1;
    }
    assert!(
        closed_zero == ROOT_SETS.len(),
        "the closed walks were skipped"
    );
    assert!(
        open_moved == ROOT_SETS.len(),
        "an open walk telescoped too, so the closure is not what was tested"
    );
}

/// The integer grid is this contour's **skirt**: no amount of room certifies a root that sits on the walk.
///
/// The skirt claim elsewhere in this crate is that a chart's room grows like `log t` while the zeros need
/// `log t + log log t`, so the shortfall is not a constant a bigger chart absorbs. The contour has the same shape, and
/// it is measurable:
///
/// ```text
///   room     4 * size / step + 1 vertices, and step >= 1 because the walk is on the integer grid
///   demand   enough that no step turns past the far side of the origin
///   short    a root within a step of the walk makes the turn arbitrarily sharp, at any size
/// ```
///
/// Growing the square adds vertices **linearly** and does not touch the demand, because the demand is set by the
/// walk's distance to the nearest root and the walk always passes within `step` of the roots near it. So the
/// certificate never holds for a crowded set, at any size -- and the *count* is right at every size anyway.
///
/// That last clause is the whole point, and it is the skirt's lesson in another coordinate system: **the number is
/// right and the picture cannot show it.** A count that agrees is not evidence; a certificate is, and here the
/// certificate cannot be bought.
#[maph]
fn the_integer_grid_is_the_contour_s_skirt() {
    let mut which = 5usize;
    let mut refuted = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut size = 8i64;
        while size <= 24 {
            // ninety-seven vertices is what a square to twenty-four needs at step one; a smaller square uses fewer
            let image = Polygon::<97>::of(size, 1).image_of(roots);
            assert!(
                !image.every_step_under_a_half_turn(),
                "a crowded set was certified, so the shortfall is closable after all"
            );
            assert!(
                image.winding() == roots_inside(roots, size) as i64,
                "the count itself moved with the size, which is a different problem"
            );
            refuted += 1;
            size += 2;
        }
        which += 1;
    }
    // and the comfortable sets are certified, so the refusal above is about crowding and not about the test
    assert!(
        Polygon::<33>::of(8, 1)
            .image_of(ROOT_SETS[0])
            .every_step_under_a_half_turn(),
        "the certificate refused a set it used to accept"
    );
    assert!(refuted >= 18, "the sizes were not walked");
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
        let whole = wound(roots, 1);
        let mut sum = 0i64;
        let mut index = 0usize;
        while index < roots.len() {
            // one factor on its own: the image of `z - r`, a square shifted by the root
            sum += wound(&[roots[index]], 1);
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
    let mut winding_factors = 0usize;
    let mut missed = 0usize;
    while which < ROOT_SETS.len() {
        let roots = ROOT_SETS[which];
        let mut index = 0usize;
        while index < roots.len() {
            let inside = roots_inside(&[roots[index]], 8) as i64;
            // steps one **and** two: the coarse polygon is still exact for a single factor
            let mut step = 1i64;
            while step <= 2 {
                let counted = wound(&[roots[index]], step);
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
                winding_factors += 1;
            } else {
                missed += 1;
            }
            index += 1;
        }
        which += 1;
    }
    assert!(
        winding_factors > 0 && missed > 0,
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
        let coarse = winding_image::<FINE_POINTS>(roots, size, 2);
        let fine = winding_image::<FINE_POINTS>(roots, size, 1);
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
        if winding_image::<FINE_POINTS>(ROOT_SETS[which], size, 2)
            != winding_image::<FINE_POINTS>(ROOT_SETS[which], size, 1)
        {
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
            let forward = wound(roots, 2);
            let backward = winding_image_reversed::<FINE_POINTS>(roots, 8, 2);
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
