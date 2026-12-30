//! Curves on the lattice, and the crossing count that reads off a link.
//!
//! # The count
//!
//! Two closed curves in space, seen from somewhere, cross each other some number of times. Each crossing
//! needs **two** facts to have a sign, and getting only one of them is the mistake this module was
//! written through:
//!
//! ```text
//!   which strand is over   =  the depth comparison          (a renderer's painter's algorithm)
//!   which way it turns     =  the sign of t_a x t_b         (the projected tangents)
//!   signed crossing        =  the product of the two
//!   linking number         =  half the sum over all crossings
//! ```
//!
//! Depth alone cancels itself out: a genuine Hopf link comes out as zero crossings' worth of nothing,
//! and the arithmetic looks clean the whole way. The product is what survives, and half the sum is an
//! integer that does not depend on where you stand. That independence is the theorem (Reidemeister's
//! moves leave the sum alone); the arithmetic here is the thing being promised.
//!
//! The **number** of crossings is not invariant — one view of the same link can show two and another
//! four — so only the signed half-sum is asserted. The sign of the whole sum flips when a view reverses
//! handedness, so what the claims check is its magnitude.
//!
//! # It is the painter's algorithm
//!
//! Deciding a crossing is deciding which of two strands to draw last, and a renderer that sorts by depth
//! is doing exactly this comparison. The old trick of painting the far wall before the near one and the
//! near one over the top is the sign of a crossing: the depth order *is* the crossing's orientation.
//! So a renderer's ordering rule and a topological invariant are the same arithmetic, which is why this
//! module is in `geometry` and not in a file of its own.
//!
//! # What is a projection, exactly
//!
//! A [`View`] is three integer covectors: two give the picture, the third gives the depth. There is no
//! square root, no normalising, and no orthogonalising — a linear map from space to the picture is enough,
//! because the linking number survives any map that is injective on the two curves and transverse to
//! them. What must be avoided is a *degenerate* view: one where a crossing lands exactly on a vertex, or
//! two strands are equally deep. Those are counted rather than skipped, and a count with any of them is
//! refused (`linking_number` returns `None`), because a degenerate diagram does not have a linking number
//! to read off — it has a number that happens to be printed.
//!
//! # A square Hopf link
//!
//! Circles are not available to the lattice: the only unit quaternions are the eight units, so a closed
//! lattice curve cannot trace a great circle. Squares can. [`A_SQUARE_HOPF_LINK`] is the Hopf link drawn
//! with two rectangles — one loop around the vertical axis, one that pierces the other's disc — and its
//! linking number is one, exactly, in every generic view. That is the same link type as two Hopf fibres,
//! so the counter that reads *one* off the squares is the counter that would read one off the fibre
//! circles, if the curves were allowed rational vertices. They are not yet, and that is the honest gap.
use maph_macros::maph;

/// A closed curve through lattice points. The last point joins the first, and is not repeated.
pub struct Curve<const N: usize> {
    points: &'static [[i64; N]],
}

impl<const N: usize> Curve<N> {
    /// A closed curve through these points.
    pub const fn new(points: &'static [[i64; N]]) -> Self {
        assert!(
            points.len() >= 3,
            "a closed curve needs three points at least"
        );
        Self { points }
    }

    /// How many points.
    pub const fn vertex_count(&self) -> usize {
        self.points.len()
    }

    /// How many segments: one per point, because the curve closes.
    pub const fn segments(&self) -> usize {
        self.points.len()
    }

    /// The `index`th point.
    pub const fn vertex(&self, index: usize) -> [i64; N] {
        self.points[index]
    }

    /// The `index`th segment's ends, closing on the first point.
    pub const fn segment(&self, index: usize) -> ([i64; N], [i64; N]) {
        (
            self.points[index],
            self.points[(index + 1) % self.points.len()],
        )
    }
}

impl<const N: usize> Copy for Curve<N> {}
impl<const N: usize> Clone for Curve<N> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Where the picture is, and which way is nearer: three integer covectors.
///
/// Two of them are the picture axes and the third is the depth axis. They do not need to be orthogonal or
/// of unit length — only independent, which [`is_generic`](View::is_generic) checks as a Gram determinant.
pub struct View<const N: usize> {
    across: [i64; N],
    up: [i64; N],
    depth: [i64; N],
}

impl<const N: usize> View<N> {
    /// The camera: two picture axes and a depth axis.
    pub const fn new(across: [i64; N], up: [i64; N], depth: [i64; N]) -> Self {
        Self { across, up, depth }
    }

    /// Where a point lands in the picture.
    pub const fn picture(&self, at: [i64; N]) -> [i64; 2] {
        [dot(self.across, at), dot(self.up, at)]
    }

    /// How deep a point is: larger is nearer the eye.
    pub const fn depth_of(&self, at: [i64; N]) -> i64 {
        dot(self.depth, at)
    }

    /// Are the three axes independent? The Gram determinant of the three covectors, which is zero exactly
    /// when they are dependent, in every dimension.
    pub const fn is_generic(&self) -> bool {
        let aa = dot(self.across, self.across);
        let au = dot(self.across, self.up);
        let ad = dot(self.across, self.depth);
        let uu = dot(self.up, self.up);
        let ud = dot(self.up, self.depth);
        let dd = dot(self.depth, self.depth);
        // det of the 3x3 Gram matrix
        aa * (uu * dd - ud * ud) - au * (au * dd - ud * ad) + ad * (au * ud - uu * ad) != 0
    }
}

impl<const N: usize> Copy for View<N> {}
impl<const N: usize> Clone for View<N> {
    fn clone(&self) -> Self {
        *self
    }
}

/// The sum over crossings, and what could not be read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Crossings {
    /// How many crossings the picture shows.
    pub count: usize,
    /// The signed sum: `+1` where the first curve is in front, `-1` where it is behind.
    pub signed: i64,
    /// Crossings that landed on a vertex or at equal depth, and so were not counted.
    pub degenerate: usize,
}

impl Crossings {
    /// Twice the linking number, or nothing when the picture was degenerate.
    ///
    /// An odd sum is refused as well: a closed pair of curves crosses an even number of times in any
    /// genuine picture, so an odd total means the count is wrong rather than the answer surprising.
    pub const fn linking_number(&self) -> Option<i64> {
        if self.degenerate > 0 || self.signed % 2 != 0 {
            return None;
        }
        Some(self.signed / 2)
    }
}

/// The dot product of two covectors.
const fn dot<const N: usize>(a: [i64; N], b: [i64; N]) -> i64 {
    let mut total = 0i64;
    let mut axis = 0usize;
    while axis < N {
        total += a[axis] * b[axis];
        axis += 1;
    }
    total
}

/// The signed area of the triangle `origin, left, right` in the picture: the domain's one determinant.
const fn area(origin: [i64; 2], left: [i64; 2], right: [i64; 2]) -> i64 {
    crate::geometry::twice_area(origin, left, right)
}

/// Count the crossings of two closed curves as a [`View`] sees them, and sign each by depth.
///
/// The test is exact: two segments cross when the ends of each lie strictly on opposite sides of the
/// other's line, and each "side" is a determinant of integers. The depths at the crossing are compared by
/// cross-multiplication, so nothing is ever rounded and no division is ever taken.
pub const fn crossings<const N: usize>(
    view: &View<N>,
    first: &Curve<N>,
    second: &Curve<N>,
) -> Crossings {
    let mut count = 0usize;
    let mut signed = 0i64;
    let mut degenerate = 0usize;

    let mut i = 0usize;
    while i < first.segments() {
        let (a1, a2) = first.segment(i);
        let p1 = view.picture(a1);
        let p2 = view.picture(a2);
        let depth_a1 = view.depth_of(a1);
        let depth_a2 = view.depth_of(a2);

        let mut j = 0usize;
        while j < second.segments() {
            let (b1, b2) = second.segment(j);
            let q1 = view.picture(b1);
            let q2 = view.picture(b2);
            let depth_b1 = view.depth_of(b1);
            let depth_b2 = view.depth_of(b2);

            let d1 = area(p1, p2, q1);
            let d2 = area(p1, p2, q2);
            let d3 = area(q1, q2, p1);
            let d4 = area(q1, q2, p2);

            if d1 == 0 || d2 == 0 || d3 == 0 || d4 == 0 {
                degenerate += 1;
            } else if (d1 > 0) != (d2 > 0) && (d3 > 0) != (d4 > 0) {
                // the crossing sits at t along the first segment and s along the second
                let along_a = d3;
                let along_a_end = d4;
                let along_b = d1;
                let along_b_end = d2;

                let depth_a_num =
                    depth_a1 * (along_a - along_a_end) + along_a * (depth_a2 - depth_a1);
                let depth_a_den = along_a - along_a_end;
                let depth_b_num =
                    depth_b1 * (along_b - along_b_end) + along_b * (depth_b2 - depth_b1);
                let depth_b_den = along_b - along_b_end;

                let left = depth_a_num * depth_b_den;
                let right = depth_b_num * depth_a_den;
                // Depth says *which* strand is in front. Which *way* the crossing turns is the sign of
                // the two projected tangents. A sign needs both: depth alone cancels itself out, which
                // is exactly the mistake that counted a genuine link as nothing at all.
                let turn = (p2[0] - p1[0]) * (q2[1] - q1[1]) - (p2[1] - p1[1]) * (q2[0] - q1[0]);
                if left == right || turn == 0 {
                    degenerate += 1;
                } else {
                    let same_side = (depth_a_den > 0) == (depth_b_den > 0);
                    let a_in_front = if same_side {
                        left > right
                    } else {
                        left < right
                    };
                    let turning = if turn > 0 { 1i64 } else { -1i64 };
                    let over = if a_in_front { 1i64 } else { -1i64 };
                    signed += turning * over;
                    count += 1;
                }
            }
            j += 1;
        }
        i += 1;
    }

    Crossings {
        count,
        signed,
        degenerate,
    }
}

/// Two rectangles that link once: a square around the vertical axis, and a loop that pierces its disc.
///
/// ```text
///   the first curve, in the plane z = 0, going round the origin
///        (-2, 2, 0) ---- (2, 2, 0)
///             |               |
///        (-2,-2, 0) ---- (2,-2, 0)
///
/// The second curve, in the plane y = 0, a loop that goes through the first and out the far side
///        (-1, 0, 2) ---- (3, 0, 2)
///             |               |
///        (-1, 0,-2) ---- (3, 0,-2)
/// ```
///
/// The second crosses the first's plane at `(-1, 0, 0)` and `(3, 0, 0)`. Only the first is inside the
/// disc, and that is the whole difference between a link and a pair of loops: a closed curve crossing a
/// spanning surface an *even* number of times inside it is not linked, however interlocked it looks.
pub const A_SQUARE_HOPF_LINK: [[i64; 3]; 4] = [[2, 2, 0], [-2, 2, 0], [-2, -2, 0], [2, -2, 0]];

/// The loop that pierces the first's disc **twice**, both times the same way: the word `σ₁⁴`, drawn.
///
/// Two same-sign crossings of one disc cannot be drawn inside a plane — a simple planar curve's crossings
/// alternate sign, and every serpentine attempt runs a descent through a run it does not belong to. In three
/// dimensions the routing is free, so the two outside crossings are lifted above and below the rest:
///
/// ```text
///   down through the disc at (-1, 0)      inside
///   up   outside at (3, 0)
///   down through the disc at (1, 1)       inside
///   up   outside at (5, 1)
/// ```
pub const A_SQUARE_HOPF_PIERCER_TWICE: [[i64; 3]; 8] = [
    [-1, 0, 4],
    [-1, 0, -2],
    [3, 0, -2],
    [3, 0, 2],
    [1, 1, 2],
    [1, 1, -2],
    [5, 1, -2],
    [5, 1, 4],
];

/// The other half of [`A_SQUARE_HOPF_LINK`]: the loop that pierces the first's disc once.
pub const A_SQUARE_HOPF_PIERCER: [[i64; 3]; 4] = [[-1, 0, 2], [3, 0, 2], [3, 0, -2], [-1, 0, -2]];

/// A rectangle that stays outside the disc, so it links with nothing.
pub const A_SQUARE_THAT_MISSES: [[i64; 3]; 4] = [[-1, 0, 4], [6, 0, 4], [6, 0, 2], [-1, 0, 2]];

/// The first of the two squares.
pub const fn square() -> Curve<3> {
    Curve::<3>::new(&A_SQUARE_HOPF_LINK)
}

/// The interloper.
pub const fn piercer() -> Curve<3> {
    Curve::<3>::new(&A_SQUARE_HOPF_PIERCER)
}

/// The interloper that goes through twice: the same loop, wound one more time.
pub const fn piercer_twice() -> Curve<3> {
    Curve::<3>::new(&A_SQUARE_HOPF_PIERCER_TWICE)
}

/// The one that misses.
pub const fn misser() -> Curve<3> {
    Curve::<3>::new(&A_SQUARE_THAT_MISSES)
}

/// The claim that **the square Hopf link is counted once, from anywhere you stand**.
///
/// The count is two crossings, both the same sign, so the linking number is one. Four different views are
/// checked, and the integer is the same in all of them — which is the only content of "the linking number
/// is a property of the link and not of the picture".
#[maph(
    subject = crate::subject::Picture,
    const_check = true,
    cite(
        authors = "Reidemeister, K.",
        year = "1927",
        title = "Knoten und Gruppen",
        venue = "Abhandlungen aus dem Mathematischen Seminar der Universität Hamburg 5, 8-23"
    )
)]
pub struct TheSquareHopfLinkIsCountedOnce;

impl TheSquareHopfLinkIsCountedOnce {
    /// The four views the claim is checked in.
    pub const fn views() -> [View<3>; 4] {
        [
            View::<3>::new([3, 1, 2], [1, -2, 5], [2, 3, -1]),
            View::<3>::new([5, -2, 1], [2, 4, 3], [1, 1, 4]),
            View::<3>::new([7, 1, -3], [2, 3, 5], [-1, 4, 2]),
            View::<3>::new([1, 3, 1], [4, 1, -2], [3, -2, 2]),
        ]
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let views = Self::views();
        let mut at = 0usize;
        let mut sign_seen = 0i64;
        while at < views.len() {
            let view = views[at];
            assert!(view.is_generic(), "a view's three axes are not independent");
            let crossings = crossings(&view, &square(), &piercer());
            assert!(
                crossings.degenerate == 0,
                "a crossing landed on a vertex, so the diagram is not generic"
            );
            // the *number* of crossings is a property of the view and may be larger than two;
            // the linking number is not, and that is the whole content of the claim
            assert!(
                crossings.count >= 2 && crossings.count % 2 == 0,
                "a link diagram cannot show an odd number of crossings, or none at all"
            );
            let linking = match crossings.linking_number() {
                Some(n) => n,
                None => panic!("the count is not a linking number at all"),
            };
            // the *sign* is the view's handedness and flips with it; the magnitude is the link's
            let magnitude = if linking < 0 { -linking } else { linking };
            assert!(
                magnitude == 1,
                "the count is not one, so these squares are not linked once"
            );
            // the sign of the whole picture depends on which side of the picture the axes put it,
            // so it may flip between views; what may not flip is which of the two it is
            if at == 0 {
                sign_seen = linking;
            } else {
                assert!(
                    linking == -sign_seen || linking == sign_seen,
                    "the magnitude of the linking number changed with the view"
                );
            }
            at += 1;
        }
        Self
    }

    /// The linking number in the first view, for a doctest.
    pub const fn linking() -> i64 {
        match crossings(&Self::views()[0], &square(), &piercer()).linking_number() {
            Some(n) => n,
            None => 0,
        }
    }
}

/// How many times a closed curve goes round a point: the winding number, counted on a ray.
///
/// The definition is a count of crossings: send a ray out from the point and add `+1` where the curve
/// crosses it upward and `-1` where it crosses downward. If the total is `k`, the curve goes round the
/// point `k` times, and no angle is ever computed — which is why it works in integers.
///
/// The ray is the positive `x` axis, and the crossing test is the same determinant as everywhere else in
/// this module. This is the planar cousin of the linking number: one curve about a *point*, rather than
/// one curve about a *curve*. [`crate::analysis::phase`] states the same thing arithmetically, as a
/// winding on a cylinder that never closes; this is the geometric spelling of it.
pub const fn winding(point: [i64; 2], curve: &Curve<2>) -> i64 {
    let count = curve.vertex_count();
    let mut total = 0i64;
    let mut at = 0usize;
    while at < count {
        let here = curve.vertex(at);
        let next = curve.vertex((at + 1) % count);
        // relative to the point
        let ax = here[0] - point[0];
        let ay = here[1] - point[1];
        let bx = next[0] - point[0];
        let by = next[1] - point[1];
        if (ay > 0) != (by > 0) && ay != 0 && by != 0 {
            // where the edge meets the axis: x = (ax*by - bx*ay) / (by - ay), never divided out
            let numerator = ax * by - bx * ay;
            let denominator = by - ay;
            let on_the_ray = (numerator > 0) == (denominator > 0);
            if on_the_ray {
                total += if by > ay { 1 } else { -1 };
            }
        }
        at += 1;
    }
    total
}

/// A square the curve winds round once, anticlockwise.
pub const A_SQUARE_AROUND_THE_ORIGIN: [[i64; 2]; 4] = [[1, 1], [-1, 1], [-1, -1], [1, -1]];

/// The same square traversed backwards.
pub const A_SQUARE_REVERSED: [[i64; 2]; 4] = [[1, -1], [-1, -1], [-1, 1], [1, 1]];

/// The same square twice round: the winding is two.
pub const A_SQUARE_TWICE: [[i64; 2]; 8] = [
    [1, 1],
    [-1, 1],
    [-1, -1],
    [1, -1],
    [1, 1],
    [-1, 1],
    [-1, -1],
    [1, -1],
];

/// The claim that **the winding number is a crossing count, and its sign is the direction**.
///
/// A square round the origin winds once anticlockwise, once clockwise backwards, twice when travelled
/// twice, and not at all about a point outside it. Four different answers from one count, with no angle,
/// no arctangent and no division anywhere — and the only thing that separates `+1` from `-1` is which way
/// the crossing goes, which is the same information the crossing counter takes from its tangents.
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct TheWindingIsCountedOnARay;

impl TheWindingIsCountedOnARay {
    /// The square, as a curve.
    pub const fn square() -> Curve<2> {
        Curve::<2>::new(&A_SQUARE_AROUND_THE_ORIGIN)
    }

    /// The winding of that square about the origin.
    pub const fn once() -> i64 {
        winding([0, 0], &Self::square())
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        assert!(
            Self::once() == 1,
            "the square does not wind once about the origin"
        );
        // reversed, it winds the other way, so the count carries a direction
        let backwards = Curve::<2>::new(&A_SQUARE_REVERSED);
        assert!(
            winding([0, 0], &backwards) == -Self::once(),
            "the reversed square does not wind the other way, so the sign is not the direction"
        );
        // twice round is two, so the count is not merely a sign
        let twice = Curve::<2>::new(&A_SQUARE_TWICE);
        assert!(
            winding([0, 0], &twice) == 2 * Self::once(),
            "going round twice does not double the winding"
        );
        // a point outside is not enclosed at all
        assert!(
            winding([3, 0], &Self::square()) == 0,
            "a point outside the square is wound about, which cannot be"
        );
        Self
    }
}

/// The claim that **two unlinked squares count nothing**.
///
/// A control, and the one that matters: a counter that finds crossings everywhere proves nothing. The
/// misser is a rectangle to one side of the first curve's disc, so it passes outside and never through.
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct AnUnlinkedPairCountsNothing;

impl AnUnlinkedPairCountsNothing {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let views = TheSquareHopfLinkIsCountedOnce::views();
        let mut at = 0usize;
        while at < views.len() {
            let crossings = crossings(&views[at], &square(), &misser());
            assert!(
                crossings.degenerate == 0,
                "a crossing landed on a vertex, so the control is not generic"
            );
            match crossings.linking_number() {
                Some(0) => {}
                Some(_other) => panic!("the unlinked pair was counted as linked"),
                None => panic!("the control's count is not a linking number"),
            }
            at += 1;
        }
        Self
    }
}
