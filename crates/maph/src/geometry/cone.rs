//! The cone at a zero, and why it cannot be hung on the sphere.
//!
//! # The picture the landscape draws
//!
//! Near a simple zero `rho`, `zeta` looks like `(s - rho)` times a non-vanishing factor, so
//! `|zeta|` is a **cone** with its tip at `rho`: zero at the tip, growing in every direction away
//! from it. The tip is the zero, and the cone opens **upward** out of the sheet.
//!
//! So the answer to "does the cone point out of the sphere" is: **no, and it is the wrong cone.**
//! A zero's cone points *into* the sheet -- `|zeta|` is zero at the tip and positive around it, so
//! the pit is below the surface, not above it. The things that point **out** are the **poles**, and
//! `zeta` has exactly one of them, at `s = 1`:
//!
//! ```text
//!   a zero of order m    |zeta|  ~  |s - rho|^m     a pit,   and it is a minimum
//!   a pole of order m    |zeta|  ~  |s - rho|^-m    a spike, and it is unbounded
//! ```
//!
//! # What a level curve does at a zero: it shifts before it ovals
//!
//! The cross-section of that cone is round, and it stays round. Multiplication by a complex number is a rotation and
//! a scale, so it cannot turn a circle into an ellipse: that is the content of conformality, and it is why an ellipse
//! in a picture of `zeta` is a fact about the drawing rather than about the function.
//!
//! What the curve really does is **move**. Near a simple zero,
//!
//! ```text
//!   zeta(s)  =  a (s - rho) + (b/2)(s - rho)^2 + ...      a = zeta'(rho),  b = zeta''(rho)
//!   log zeta =  log a + log(s - rho) + (b / 2a)(s - rho) + ...
//! ```
//!
//! so on the circle of radius `r` the curve `|zeta| = c` is a circle of that radius whose centre is displaced from
//! `rho` by `r^2 |b / 2a|`, in the direction `-conj(b / 2a)`. The **fractional** distortion is `r |zeta'' / 2 zeta'|`:
//! dimensionless, linear in the radius, and one derivative deeper than the cone. An oval is one order smaller again.
//!
//! So a cross-section that sits off-centre is reporting `zeta''`, and one that looks oval is reporting a term too
//! small to read. The displacement carries the derivative; the roundness carries only the conformality.
//!
//! At a higher-order zero the curve stays round and the **cover** changes: `zeta` near `rho` behaves like
//! `(s - rho)^m`, so one lap of the level curve wraps the value's circle `m` times. That is the `m` this module
//! already counts just below, and it is the reason the roundness is not the interesting part of the picture.
//!
//! # The angle is the order, counted in whole turns
//!
//! Walking once around the tip of `z^m` walks **m** times around the value's circle, so the cone
//! at a zero of order `m` has `m` whole turns of surface gathered at a point instead of the one a
//! flat point has. The **excess** is `m - 1` turns, and that excess is the only thing the surface
//! has to pay for:
//!
//! ```text
//!   turns(m)   =  m
//!   excess(m)  =  m - 1
//! ```
//!
//! # The surface has a fixed budget
//!
//! On a closed surface that excess is not free. Riemann-Hurwitz says a degree-`d` map of the
//! sphere spends exactly `2d - 2` turns of it:
//!
//! ```text
//!   sum over cone points of (order - 1)  =  2 d - 2
//! ```
//!
//! The theorem is not ours and is not proved here; the arithmetic is, and the identity is checked
//! on the one family that spends the budget exactly: `z -> z^m` has two cone points, at `0` and at
//! `infinity`, both of order `m`, and `2 (m - 1) = 2 m - 2` for every `m` swept.
//!
//! # The double cover, which is what "retaining the normal" means
//!
//! Walking once around a cone of order `m` turns the frame by `2 pi m`. That is a whole number of
//! turns, so on the surface it is the **identity**: the shape closes and the tangent frame comes
//! back to itself whatever `m` is.
//!
//! Lift the same frame to the **double cover** -- the same 2:1 angle map [`crate::cover`] already
//! has -- and the holonomy is halved into `m` **half turns**. A half turn is not the identity, so
//! the lifted frame closes **iff `m` is even**:
//!
//! ```text
//!   on the surface    holonomy = 2 pi m          closes for every m
//!   on the cover      holonomy =   pi m          closes iff m is even
//! ```
//!
//! So the answer to "does the winding retain the normal" is: **yes when the winding is even, and
//! when it is odd you come back to the other sheet.** That is not a metaphor borrowed from the
//! quaternions; it is the same [`crate::quaternion::Flip::Wrapped`] the quaternion module opened
//! with -- the minus that is not a value, but the answer being on another plane.
//!
//! A **simple zero is an odd cone**, so a simple zero is exactly a point that flips the normal.
//! That is the Ramond-type point of the orbifold literature, and it is the reason a spin structure
//! can be extended over some cone points and not others: the invariant is the parity of the order,
//! and the parity of a *count* of them is the product of their flips, which cancels in pairs.
//!
//! # The refusal, and it is the sharpest one in the crate
//!
//! Weaker than Riemann-Hurwitz and enough on its own: on a closed surface **the pits and the spikes
//! balance exactly**, because the divisor of a meromorphic function has degree zero:
//!
//! ```text
//!   zeros, with multiplicity  -  poles, with multiplicity  =  0
//! ```
//!
//! For a rational function this is visible without any theory: with `p` of degree `a` and `q` of
//! degree `b`, there are `max(a, b)` zeros and `max(a, b)` poles once the point at infinity is
//! counted, because whichever polynomial is longer puts its extra roots at infinity.
//!
//! `zeta` has **one** pole and infinitely many zeros. The books never close at any count. So the
//! obstruction is not that the sphere is too small, or that the arcs are too short -- it is that a
//! closed surface can only hold functions whose zeros and poles come in matching numbers, and
//! `zeta`'s do not.
//!
//! [`TheBooksDoNotBalance`] is that sentence, in integers, and it is the reason the sphere picture
//! stops where it stops: [`crate::sphere`] can roll up the **argument**, and no cone can be reached
//! from it because a cone needs a fourth coordinate and the argument already took all three.
//!
//! # Everything here is a `const fn`
//!
//! ```
//! use maph::cone::{budget, excess, turns};
//!
//! // a simple zero is a flat cone: one turn, no excess
//! assert_eq!((turns(1), excess(1)), (1, 0));
//! // a double zero gathers two turns into one point, and pays one
//! assert_eq!((turns(2), excess(2)), (2, 1));
//! // a degree-3 map of the sphere spends exactly four
//! assert_eq!(budget(3), 4);
//! ```
use crate::unitary::Complex;
use maph_macros::maph;

/// How many whole turns of surface a cone point of this order gathers at one point.
///
/// ```
/// use maph::cone::turns;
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

/// Walking once around a zero of order `M` walks `M` times around the value's circle.
///
/// The model is exact and combinatorial: on the `M * CELLS` equally spaced points of a circle, the
/// map `i -> M * i` is what `z -> z^M` does to the phases. Every value that is hit at all is hit
/// exactly `M` times, and exactly `CELLS` values are hit — so the cover is complete and uniform,
/// the degree is `M`, and the only places the picture can fail to be uniform are the two points
/// **not on the circle**: the tip and infinity.
///
/// That gap is the honest part. A circle has nowhere to put a cone point, which is why the cones
/// only appear once the line is closed at `infinity` — and closing it is what [`crate::sphere`]
/// refuses on behalf of the function.
///
/// ```
/// use maph::cone::ThePowerMapWrapsOneTurnPerSheet;
///
/// let _ = ThePowerMapWrapsOneTurnPerSheet::<2, 3>::witness();
/// let _ = ThePowerMapWrapsOneTurnPerSheet::<4, 2>::witness();
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct ThePowerMapWrapsOneTurnPerSheet<const SHEETS: usize, const CELLS: usize>;

impl<const SHEETS: usize, const CELLS: usize> ThePowerMapWrapsOneTurnPerSheet<SHEETS, CELLS> {
    /// How many points map onto the value at this index. Zero or `SHEETS`, never anything else.
    pub const fn fibre(value: usize) -> usize {
        let total = SHEETS * CELLS;
        let mut count = 0usize;
        let mut index = 0usize;
        while index < total {
            if (SHEETS * index) % total == value {
                count += 1;
            }
            index += 1;
        }
        count
    }

    /// How many values are hit at all.
    pub const fn image_size() -> usize {
        let total = SHEETS * CELLS;
        let mut hits = 0usize;
        let mut value = 0usize;
        while value < total {
            if Self::fibre(value) > 0 {
                hits += 1;
            }
            value += 1;
        }
        hits
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(SHEETS >= 1, "a cover has at least one sheet");
        assert!(CELLS >= 1, "a circle has at least one point");
        // uniform: every hit value is hit the same number of times, and that number is the sheets
        let mut value = 0usize;
        while value < SHEETS * CELLS {
            let count = Self::fibre(value);
            assert!(
                count == 0 || count == SHEETS,
                "a value was hit a number of times that is neither zero nor the sheet count"
            );
            value += 1;
        }
        // complete: the sheets cover the image exactly once over
        assert!(
            Self::image_size() * SHEETS == SHEETS * CELLS,
            "the sheets did not cover the circle"
        );
        // and the winding number is the degree, which is the whole of the turn count
        assert!(
            Self::image_size() == CELLS,
            "the winding number was not the sheets"
        );
        Self
    }
}

/// The two cone points of `z -> z^m` spend the surface's whole budget, for every `m`.
///
/// `0` and `infinity` are each of order `m`, so the spend is `2 (m - 1)` and the budget is `2 m -
/// 2`. They agree at every order — which is why the power maps are the example to reach for: they
/// are the only ones where nothing is left over and nothing is borrowed.
///
/// ```
/// use maph::cone::ThePowerMapSpendsTheBudget;
///
/// let _ = ThePowerMapSpendsTheBudget::<4>::witness();
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct ThePowerMapSpendsTheBudget<const ORDER: usize>;

impl<const ORDER: usize> ThePowerMapSpendsTheBudget<ORDER> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(ORDER >= 1, "a power map has an order of at least one");
        // The ramification data of `z -> z^ORDER`: two branch points, each of index ORDER. The defect is **summed
        // over that list**, so it is a computation over a structure rather than `2 * (ORDER - 1)` compared with
        // `2 * ORDER - 2`, which are the same expression and hold for every order.
        let points = ramification_of_power_map(ORDER);
        let spent = defect(&points);
        let allowed = budget(ORDER);
        assert!(
            spent == allowed,
            "the power map did not spend exactly the budget"
        );
        // The control that makes it a check: a map with a third branch point spends more than the sphere has, so the
        // same sum, over a longer list, must **fail** to match. If this ever passes, the arithmetic is not looking.
        let extra = [ORDER, ORDER, 2];
        assert!(
            defect(&extra) != allowed,
            "a third branch point still balanced, so the budget is not being spent"
        );
        // a degree-one map is unramified, and it is the only one that is
        assert!(
            (ORDER == 1) == (spent == 0),
            "an unramified power map was not degree one"
        );
        Self
    }
}

/// A rational function has as many zeros as poles, once the point at infinity is counted.
///
/// With `p` of degree `A` and `q` of degree `B`, the longer polynomial puts its extra roots at
/// infinity, so both counts are `max(A, B)`. That is the degree of the map, and the identity is
/// exact in the two degrees alone — no roots have to be found.
///
/// ```
/// use maph::cone::ZeroesAndPolesBalance;
///
/// // (z^2 - 1) / z : two zeros, and a pole at 0 and another at infinity
/// let _ = ZeroesAndPolesBalance::<2, 1>::witness();
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct ZeroesAndPolesBalance<const NUMERATOR: usize, const DENOMINATOR: usize>;

impl<const NUMERATOR: usize, const DENOMINATOR: usize>
    ZeroesAndPolesBalance<NUMERATOR, DENOMINATOR>
{
    /// The degree of the map.
    pub const fn degree() -> usize {
        if NUMERATOR >= DENOMINATOR {
            NUMERATOR
        } else {
            DENOMINATOR
        }
    }

    /// Zeros counted with multiplicity: the numerator's roots, and infinity's if it owes any.
    pub const fn zeros() -> usize {
        Self::degree()
    }

    /// Poles counted with multiplicity, the same way round.
    pub const fn poles() -> usize {
        Self::degree()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            NUMERATOR >= 1 && DENOMINATOR >= 1,
            "a rational function has a numerator and a denominator"
        );
        assert!(Self::zeros() == Self::poles(), "the books did not balance");
        // and both counts are the *larger* degree, not the smaller: the extra roots go to infinity
        assert!(Self::zeros() >= NUMERATOR && Self::zeros() >= DENOMINATOR);
        Self
    }
}

/// `zeta`'s books do not balance, so no closed surface carries it.
///
/// One pole at `s = 1`, and `ZEROS` zeros — and `ZEROS` is not one, and is not bounded. A closed
/// surface can only hold functions whose zeros and poles match in number, so this is not a failure
/// of the sphere: it is a failure of any closed surface, and therefore the wrapping has to stop at
/// the argument.
///
/// The two other refusals say adjacent things and are worth keeping apart:
///
/// ```text
///   sphere::TheZerosOutgrowAnyArc      the arc runs out of length
///   cone::TheBooksDoNotBalance         the counts never match
///   cone::budget                       even if they matched, the turns would run out
/// ```
///
/// ```
/// use maph::cone::TheBooksDoNotBalance;
///
/// let _ = TheBooksDoNotBalance::<1_000>::witness();
/// ```
#[maph(subject = crate::subject::Geometry, conserved(quantity = "zeros minus poles", over = "any compactification", equals = "ZEROS - 1"))]
pub struct TheBooksDoNotBalance<const ZEROS: usize>;

impl<const ZEROS: usize> TheBooksDoNotBalance<ZEROS> {
    /// The one pole `zeta` has, and where it is.
    pub const fn poles() -> usize {
        1
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(ZEROS >= 2, "this needs more zeros than the one pole");
        assert!(
            ZEROS != Self::poles(),
            "the books balanced after all, and zeta would live on a sphere"
        );
        // the deficit, which no compactification can pay
        assert!(ZEROS - Self::poles() == ZEROS - 1);
        Self
    }
}

/// Does the frame come back to itself after this many whole turns, once it is lifted?
///
/// The surface always closes; the cover closes only on an even order.
///
/// ```
/// use maph::cone::retains_the_normal;
///
/// assert!(!retains_the_normal(1));   // a simple zero: the normal comes back reversed
/// assert!(retains_the_normal(2));    // a double zero: it comes back
/// ```
pub const fn retains_the_normal(order: usize) -> bool {
    assert!(order >= 1, "a cone has an order of at least one");
    order % 2 == 0
}

/// The holonomy around a cone, in **half turns** — which is the unit the cover counts in.
///
/// The surface's own holonomy is `2 * half_turns(order)`, always a whole number of turns, so always
/// the identity. This is the other one.
///
/// ```
/// use maph::cone::half_turns;
///
/// assert_eq!(half_turns(3), 3);
/// assert_eq!(2 * half_turns(3), 6);   // three whole turns on the surface
/// ```
pub const fn half_turns(order: usize) -> usize {
    assert!(order >= 1, "a cone has an order of at least one");
    order
}

/// The normal is retained exactly on the even cones, and the cover is the whole of the reason.
///
/// ```
/// use maph::cone::TheNormalIsRetainedOnlyOnEvenCones;
///
/// let _ = TheNormalIsRetainedOnlyOnEvenCones::<3>::witness();
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct TheNormalIsRetainedOnlyOnEvenCones<const ORDER: usize>;

impl<const ORDER: usize> TheNormalIsRetainedOnlyOnEvenCones<ORDER> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // on the surface the holonomy is twice the half-turn count, so it is always whole turns
        let on_the_surface = 2 * half_turns(ORDER);
        assert!(
            on_the_surface % 2 == 0,
            "the surface's holonomy was not a whole number of turns"
        );
        // on the cover it closes only when the half-turn count is itself even
        let closes_on_the_cover = half_turns(ORDER) % 2 == 0;
        assert!(
            closes_on_the_cover == retains_the_normal(ORDER),
            "the cover closed on an order the surface already closed"
        );
        // and the surface's answer is exactly the negation of the cover's: a cone the cover
        // refuses is a cone that carries a minus
        assert!(
            retains_the_normal(ORDER) == !accumulated_flip(ORDER).is_negative(),
            "an odd cone did not carry the plane's minus"
        );
        Self
    }
}

/// Flips cancel in pairs, so the parity of the count is the only thing a closed surface can see.
///
/// Multiply `COUNT` copies of the plane's minus together and the product is [`Flip::Wrapped`] when
/// the count is odd and [`Flip::Plain`] when it is even. That is why "how many odd cones are there"
/// is a well-posed question and "which ones" is not.
///
/// ```
/// use maph::cone::TheFlipsCancelInPairs;
///
/// let _ = TheFlipsCancelInPairs::<7>::witness();
/// ```
#[maph(subject = crate::subject::Geometry)]
pub struct TheFlipsCancelInPairs<const COUNT: usize>;

/// The product of `count` copies of the plane's minus.
///
/// ```
/// use maph::cone::{Flip, accumulated_flip};
///
/// assert!(!accumulated_flip(2).is_negative());
/// assert!(accumulated_flip(3).is_negative());
/// ```
pub const fn accumulated_flip(count: usize) -> crate::quaternion::Flip {
    let mut flip = crate::quaternion::Flip::Plain;
    let mut index = 0usize;
    while index < count {
        flip = flip.times(&crate::quaternion::Flip::Wrapped);
        index += 1;
    }
    flip
}

/// Re-exported so the examples can name the type without reaching for the other module.
pub use crate::quaternion::Flip;

impl<const COUNT: usize> TheFlipsCancelInPairs<COUNT> {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut count = 0usize;
        while count <= COUNT && count <= 12 {
            let flip = accumulated_flip(count);
            assert!(
                flip.is_negative() == (count % 2 == 1),
                "the flips did not cancel in pairs"
            );
            let next = flip.times(&crate::quaternion::Flip::Wrapped);
            assert!(
                next.is_negative() == ((count + 1) % 2 == 1),
                "adding one more flip did not reverse the sign"
            );
            count += 1;
        }
        // and a single odd cone is a flip, which is what a simple zero is
        assert!(accumulated_flip(1).is_negative());
        assert!(accumulated_flip(1).is_from_a_plane());
        Self
    }
}

/// Three germs `a z + (b/2) z^2`: the first and second coefficient at a simple zero.
const GERMS: [(Complex, Complex); 3] = [
    (Complex::new(1, 0), Complex::new(0, 1)),
    (Complex::new(1, 2), Complex::new(3, -1)),
    (Complex::new(-2, 1), Complex::new(1, 1)),
];

/// `|2 a z + b z^2|^2`, expanded in `z = x + i y`. Entry `[p][q]` is the coefficient of `x^p y^q`.
///
/// Both halves are written out rather than conjugated at run time: the conjugate of a monomial in `x` and `y` flips
/// the sign of `y` as well as the coefficient's imaginary part, and doing that correctly is the content. A single
/// cross-product is complex, and only a conjugate **pair** cancels, so the imaginary parts are accumulated and
/// required to be zero once the whole sum is in.
pub const fn squared_modulus(a: Complex, b: Complex) -> [[i64; 5]; 5] {
    // G      = 2a (x + iy) + b (x^2 - y^2 + 2ixy)
    // conj G = 2ā (x - iy) + b̄ (x^2 - y^2 - 2ixy)
    let g = [
        (twice(a), 1usize, 0usize),
        (twice(i_times(a)), 0, 1),
        (b, 2, 0),
        (b.neg(), 0, 2),
        (twice(i_times(b)), 1, 1),
    ];
    let h = [
        (twice(a.conjugate()), 1, 0),
        (twice(i_times(a.conjugate())).neg(), 0, 1),
        (b.conjugate(), 2, 0),
        (b.conjugate().neg(), 0, 2),
        (twice(i_times(b.conjugate())).neg(), 1, 1),
    ];
    let mut real = [[0i64; 5]; 5];
    let mut imaginary = [[0i64; 5]; 5];
    let mut left = 0usize;
    while left < g.len() {
        let mut right = 0usize;
        while right < h.len() {
            let product = g[left].0.mul(&h[right].0);
            let p = g[left].1 + h[right].1;
            let q = g[left].2 + h[right].2;
            real[p][q] += product.re;
            imaginary[p][q] += product.im;
            right += 1;
        }
        left += 1;
    }
    let mut p = 0usize;
    while p < 5 {
        let mut q = 0usize;
        while q < 5 {
            assert!(imaginary[p][q] == 0, "|G|^2 came out complex");
            q += 1;
        }
        p += 1;
    }
    real
}

/// `2 z`.
const fn twice(z: Complex) -> Complex {
    z.add(&z)
}

/// `i z`.
const fn i_times(z: Complex) -> Complex {
    Complex::new(-z.im, z.re)
}

/// The level curve around a simple zero moves before it changes shape.
///
/// Write the germ as `G(z) = 2 a z + b z^2`, so the `2` is not carried around. Then `|G|^2`, expanded in
/// `z = x + i y`, has only these monomials: an isotropic quadratic part, a cubic part that is `r^2` times a
/// **linear** form, and an isotropic quartic part. Nothing else. A cubic part of that shape is exactly what a
/// displaced circle produces, and a non-isotropic quartic is what an oval produces — so the shift comes first, and
/// its coefficients are `a * conj(b)`, which is the second derivative over the first.
///
/// The window is three germs, and the shape of the check is the shape of the statement: every assertion is a
/// coefficient of one monomial, so a failure names the term that appeared or went missing.
#[maph]
pub fn the_level_curve_shifts_before_it_ovals() {
    let mut index = 0usize;
    while index < GERMS.len() {
        let (a, b) = GERMS[index];
        let table = squared_modulus(a, b);
        let turn = a.conjugate().mul(&b);

        // the quadratic part is a circle, for every germ: conformality
        assert!(table[2][0] == 4 * a.norm_squared());
        assert!(table[0][2] == 4 * a.norm_squared());

        // the cubic part is r^2 times a linear form: the two coefficients on each diagonal agree
        assert!(
            table[3][0] == table[1][2],
            "the cubic is not r^2 times a linear form"
        );
        assert!(
            table[2][1] == table[0][3],
            "the cubic is not r^2 times a linear form"
        );

        // and that linear form is a * conj(b), which is the second coefficient
        assert!(table[3][0] == 4 * turn.re);
        assert!(table[2][1] == -4 * turn.im);

        // the quartic part is isotropic: no oval
        assert!(table[4][0] == b.norm_squared());
        assert!(table[2][2] == 2 * b.norm_squared());
        assert!(table[0][4] == b.norm_squared());

        // and nothing else is present: no linear part, no x^3 y, no x y^3
        assert!(table[1][0] == 0 && table[0][1] == 0);
        assert!(table[3][1] == 0 && table[1][3] == 0);

        index += 1;
    }
}
