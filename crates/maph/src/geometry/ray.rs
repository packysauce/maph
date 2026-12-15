//! A ray and the plane it meets: the parameter is a ratio, the meet is a point, the weights are areas.
//!
//! A [`Ray`] is a finite origin and a whole-number direction. Its line is the join of the origin with the
//! direction's point at infinity (`structure::pga`); a plane meet is the wedge of that line with the plane, and
//! the parameter `t` of the meet is the ratio from writing the hit as `a·origin + b·direction`: `t = b / a`.
//! Nothing here divides a coordinate by a coordinate — the hit is homogeneous, so the ratio is read off two
//! coefficients, and it is an exact [`Frac`] with no square root in sight.
//!
//! The barycentric weights of a point in a triangle are the coefficients of the point in the homogeneous basis
//! `{p0, p1, p2, the face's normal direction}`. The fourth vector is the direction at infinity perpendicular to
//! the face, which is what makes the three coefficients of the vertices sum to the point's weight; dividing by
//! that sum gives weights that add to one. They are four-by-four determinants ([`determinant_bareiss`]), so exact
//! integers and one division each — a rational ray meets a rational triangle at rational weights with no
//! Pythagorean condition anywhere.
use maph_macros::maph;

use crate::frac::Frac;
use crate::matrix::determinant_bareiss;
use crate::structure::pga::{Blade, Pga, direction, homogeneous, point};

/// Read a point's homogeneous coordinates `(x, y, z, w)` off its trivector coefficients.
///
/// A point is `w·e123 − x·e023 + y·e013 − z·e012`; the constructor is the only place the order is spelled,
/// and this is its inverse.
pub const fn coordinates(at: &Pga) -> [i64; 4] {
    [
        -at.coefficient(Blade::E023),
        at.coefficient(Blade::E013),
        -at.coefficient(Blade::E012),
        at.coefficient(Blade::E123),
    ]
}

/// Narrow an `i128` coefficient into an `i64`, refusing rather than wrapping.
const fn narrow(value: i128) -> i64 {
    assert!(
        value >= i64::MIN as i128 && value <= i64::MAX as i128,
        "a coordinate left the i64 range; scale the ray down first"
    );
    value as i64
}

/// A ray: a finite origin and a whole-number direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ray {
    origin: [i64; 3],
    direction: [i64; 3],
}

impl Ray {
    /// A ray from `origin` along `direction`; the direction must be nonzero.
    pub const fn new(origin: [i64; 3], direction: [i64; 3]) -> Self {
        assert!(
            direction[0] != 0 || direction[1] != 0 || direction[2] != 0,
            "a ray needs a direction"
        );
        Self { origin, direction }
    }

    /// A ray from `eye` through `target`: the direction is `target - eye`.
    pub const fn through(eye: [i64; 3], target: [i64; 3]) -> Self {
        Self::new(
            eye,
            [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]],
        )
    }

    /// Where the ray starts.
    pub const fn origin(&self) -> [i64; 3] {
        self.origin
    }

    /// Which way it goes.
    pub const fn direction(&self) -> [i64; 3] {
        self.direction
    }

    /// The line through the origin in the ray's direction: the join of the origin and the direction's point
    /// at infinity.
    pub const fn line(&self) -> Pga {
        point(self.origin[0], self.origin[1], self.origin[2]).join(&direction(
            self.direction[0],
            self.direction[1],
            self.direction[2],
        ))
    }

    /// The point at parameter `t`, homogeneous with weight the denominator of `t`:
    /// `homogeneous(o·den + num·d, den)`.
    pub const fn at(&self, t: &Frac) -> Pga {
        let num = t.numerator();
        let den = t.denominator();
        let mut coordinates = [0i64; 3];
        let mut axis = 0usize;
        while axis < 3 {
            coordinates[axis] =
                narrow(self.origin[axis] as i128 * den + num * self.direction[axis] as i128);
            axis += 1;
        }
        homogeneous(coordinates[0], coordinates[1], coordinates[2], narrow(den))
    }

    /// The meet of the ray's line with a plane: `line ∧ plane`.
    ///
    /// A point when the line crosses the plane; the direction's ideal point (`w = 0`) when the line is
    /// parallel to it; zero when the line lies in the plane.
    pub const fn meet_plane(&self, wall: &Pga) -> Pga {
        self.line().wedge(wall)
    }

    /// The parameter of a point on the ray, if the point is finite (`w != 0`).
    ///
    /// A homogeneous hit has coordinates `(w·(o + t·d), w)`; reading one nonzero axis gives
    /// `t = (x_k − w·o_k) / (w·d_k)`. Returns `None` for a point at infinity (`w = 0`) — the meet of a parallel
    /// ray is such a point, and it has no finite parameter.
    pub const fn parameter(&self, hit: &Pga) -> Option<Frac> {
        let h = coordinates(hit);
        let w = h[3] as i128;
        if w == 0 {
            return None;
        }
        let mut axis = 0usize;
        let mut chosen = 3usize;
        while axis < 3 {
            if self.direction[axis] != 0 && chosen == 3 {
                chosen = axis;
            }
            axis += 1;
        }
        if chosen == 3 {
            return None;
        }
        let coordinate = h[chosen] as i128;
        let origin = self.origin[chosen] as i128;
        let direction = self.direction[chosen] as i128;
        Some(Frac::new(coordinate - w * origin, w * direction))
    }
}

/// The barycentric weights of a point in a triangle: `(u, v, w)` with `u + v + w = 1` and
/// `u·p0 + v·p1 + w·p2` the point (homogeneously).
///
/// Returns `None` when the three vertices are collinear (the join of the three is zero), when the determinant
/// is zero, or when the weights sum to zero (a point at infinity). The face's normal direction is read off the
/// join `join(join(p0, p1), p2)`, so the triangle's orientation is the one the join gives.
pub const fn barycentric(p0: &Pga, p1: &Pga, p2: &Pga, at: &Pga) -> Option<[Frac; 3]> {
    let face = p0.join(&p1).join(&p2);
    if face.is_zero() {
        return None;
    }
    let normal = [
        face.coefficient(Blade::E1),
        face.coefficient(Blade::E2),
        face.coefficient(Blade::E3),
    ];
    let a = coordinates(p0);
    let b = coordinates(p1);
    let c = coordinates(p2);
    let h = coordinates(at);
    let basis = [
        [a[0], b[0], c[0], normal[0]],
        [a[1], b[1], c[1], normal[1]],
        [a[2], b[2], c[2], normal[2]],
        [a[3], b[3], c[3], 0],
    ];
    if determinant_bareiss::<4>(&basis) == 0 {
        return None;
    }
    let mut numerators = [0i64; 3];
    let mut column = 0usize;
    while column < 3 {
        let mut replaced = basis;
        let mut row = 0usize;
        while row < 4 {
            replaced[row][column] = h[row];
            row += 1;
        }
        numerators[column] = determinant_bareiss::<4>(&replaced);
        column += 1;
    }
    let total = numerators[0] as i128 + numerators[1] as i128 + numerators[2] as i128;
    if total == 0 {
        return None;
    }
    Some([
        Frac::new(numerators[0] as i128, total),
        Frac::new(numerators[1] as i128, total),
        Frac::new(numerators[2] as i128, total),
    ])
}

/// Are all three weights strictly inside — no weight zero and none negative?
pub const fn inside(weights: &[Frac; 3]) -> bool {
    weights[0].numerator() > 0 && weights[1].numerator() > 0 && weights[2].numerator() > 0
}

/// Is `a` strictly less than `b`? Compared by subtraction, so the fraction arithmetic checks the range.
const fn less(a: &Frac, b: &Frac) -> bool {
    a.sub(b).numerator() < 0
}

/// An axis-aligned block: two corners, inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    lo: [i64; 3],
    hi: [i64; 3],
}

impl Block {
    /// The block spanned by the low and high corners; every `lo` must be at most `hi`.
    pub const fn new(lo: [i64; 3], hi: [i64; 3]) -> Self {
        assert!(
            lo[0] <= hi[0] && lo[1] <= hi[1] && lo[2] <= hi[2],
            "a block needs lo <= hi on every axis"
        );
        Self { lo, hi }
    }

    /// The low corner.
    pub const fn lo(&self) -> [i64; 3] {
        self.lo
    }

    /// The high corner.
    pub const fn hi(&self) -> [i64; 3] {
        self.hi
    }

    /// Is the homogeneous point inside the block (boundary included)?
    pub const fn holds(&self, at: &Pga) -> bool {
        let mut c = coordinates(at);
        let mut w = c[3];
        if w == 0 {
            return false;
        }
        if w < 0 {
            w = -w;
            c[0] = -c[0];
            c[1] = -c[1];
            c[2] = -c[2];
        }
        let w = w as i128;
        let mut axis = 0usize;
        while axis < 3 {
            let value = c[axis] as i128;
            if value < self.lo[axis] as i128 * w || value > self.hi[axis] as i128 * w {
                return false;
            }
            axis += 1;
        }
        true
    }

    /// Is the homogeneous point on the surface of the block: at least one coordinate on a face?
    pub const fn on_face(&self, at: &Pga) -> bool {
        let mut c = coordinates(at);
        let mut w = c[3];
        if w == 0 {
            return false;
        }
        if w < 0 {
            w = -w;
            c[0] = -c[0];
            c[1] = -c[1];
            c[2] = -c[2];
        }
        let w = w as i128;
        let mut axis = 0usize;
        while axis < 3 {
            let value = c[axis] as i128;
            if value == self.lo[axis] as i128 * w || value == self.hi[axis] as i128 * w {
                return true;
            }
            axis += 1;
        }
        false
    }
}

/// Why a ray does not cross a block: the slab that refused, as a certificate a third party re-checks without
/// repeating the sweep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Miss {
    /// The direction is parallel to that axis and the origin lies outside that slab.
    Parallel {
        /// Which axis (`0`, `1`, `2`).
        axis: usize,
    },
    /// The latest entry comes after the earliest exit: the three slab intervals do not overlap.
    Disjoint {
        /// The axis whose entry is latest.
        enter_axis: usize,
        /// The axis whose exit is earliest.
        exit_axis: usize,
        /// The latest entry parameter.
        enter: Frac,
        /// The earliest exit parameter.
        exit: Frac,
    },
}

impl Miss {
    /// Re-check the certificate: the parallel axis is really parallel and outside, or the entry really comes
    /// after the exit.
    pub const fn holds(&self, ray: &Ray, block: &Block) -> bool {
        match self {
            Miss::Parallel { axis } => {
                let a = *axis;
                ray.direction()[a] == 0
                    && (ray.origin()[a] < block.lo()[a] || ray.origin()[a] > block.hi()[a])
            }
            Miss::Disjoint { enter, exit, .. } => less(exit, enter),
        }
    }
}

/// The parameter interval over which the ray is inside the block: `[enter, exit]`, or the axis that refused.
///
/// Each axis with a nonzero direction component gives the two parameters where the ray crosses that axis's
/// faces; the block's interval is the intersection of the three, `max(ends) <= min(ends)`. A zero component is
/// parallel to the slab: inside the slab's bounds it imposes nothing, outside them it is a [`Miss::Parallel`].
/// When the intersection is empty the latest entry and its axis, and the earliest exit and its axis, are the
/// certificate — the claim checks every [`Result`] against the geometry of the block.
pub const fn slab(ray: &Ray, block: &Block) -> Result<[Frac; 2], Miss> {
    let origin = ray.origin();
    let heading = ray.direction();
    let lo = block.lo();
    let hi = block.hi();
    let mut has_interval = false;
    let mut enter = Frac::zero();
    let mut exit = Frac::zero();
    let mut enter_axis = 0usize;
    let mut exit_axis = 0usize;
    let mut axis = 0usize;
    while axis < 3 {
        let step = heading[axis];
        if step == 0 {
            if origin[axis] < lo[axis] || origin[axis] > hi[axis] {
                return Err(Miss::Parallel { axis });
            }
        } else {
            let low = Frac::new((lo[axis] - origin[axis]) as i128, step as i128);
            let high = Frac::new((hi[axis] - origin[axis]) as i128, step as i128);
            let near = if less(&low, &high) { low } else { high };
            let far = if less(&low, &high) { high } else { low };
            if !has_interval {
                enter = near;
                exit = far;
                enter_axis = axis;
                exit_axis = axis;
                has_interval = true;
            } else {
                if less(&enter, &near) {
                    enter = near;
                    enter_axis = axis;
                }
                if less(&far, &exit) {
                    exit = far;
                    exit_axis = axis;
                }
            }
        }
        axis += 1;
    }
    // a nonzero direction has at least one non-parallel axis, so the interval exists
    if less(&exit, &enter) {
        return Err(Miss::Disjoint {
            enter_axis,
            exit_axis,
            enter,
            exit,
        });
    }
    Ok([enter, exit])
}

/// A triangle: three vertices in winding order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Triangle {
    a: Pga,
    b: Pga,
    c: Pga,
}

/// What a ray hit on a triangle carries: the parameter along the ray, the three barycentric weights, and
/// which face of the winding the ray arrives on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriangleHit {
    t: Frac,
    weights: [Frac; 3],
    front: bool,
}

impl Triangle {
    /// The triangle with vertices `a`, `b`, `c` in winding order.
    pub const fn new(a: Pga, b: Pga, c: Pga) -> Self {
        Self { a, b, c }
    }

    /// The three vertices.
    pub const fn vertices(&self) -> [Pga; 3] {
        [self.a, self.b, self.c]
    }

    /// The face plane `join(join(a, b), c)`; zero when the vertices are collinear.
    pub const fn face(&self) -> Pga {
        self.a.join(&self.b).join(&self.c)
    }

    /// The ray's hit on the triangle, if there is one.
    ///
    /// A hit is strictly in front of the origin (`t > 0`) and strictly inside the triangle (all three weights
    /// positive): an edge, a vertex, a parallel ray, a hit behind the origin and a collinear triple are all
    /// `None`. `front` is true when the face's equation rises along the ray, the pseudoscalar coefficient of
    /// `Π ∧ D` positive: for a right-handed winding (counter-clockwise seen from its normal) that is a ray
    /// arriving from the normal's side. Swapping two vertices flips it.
    pub const fn hit(&self, ray: &Ray) -> Option<TriangleHit> {
        let face = self.face();
        if face.is_zero() {
            return None;
        }
        let meet = ray.meet_plane(&face);
        let t = match ray.parameter(&meet) {
            Some(t) => t,
            None => return None,
        };
        if t.numerator() <= 0 {
            return None;
        }
        let weights = match barycentric(&self.a, &self.b, &self.c, &meet) {
            Some(weights) => weights,
            None => return None,
        };
        if !inside(&weights) {
            return None;
        }
        let d = ray.direction();
        let along = face
            .wedge(&direction(d[0], d[1], d[2]))
            .coefficient(Blade::PSEUDOSCALAR);
        Some(TriangleHit {
            t,
            weights,
            front: along > 0,
        })
    }
}

impl TriangleHit {
    /// The ray's parameter at the hit.
    pub const fn t(&self) -> &Frac {
        &self.t
    }

    /// The three barycentric weights: positive, adding to one, of `p0`, `p1`, `p2` in the triangle's order.
    pub const fn weights(&self) -> &[Frac; 3] {
        &self.weights
    }

    /// Did the ray arrive on the winding's front face?
    pub const fn front(&self) -> bool {
        self.front
    }
}

/// A crossing block spans the parameters its entry and exit name: both endpoints lie on the block's surface,
/// the midpoint is inside, a point one step before the entry and one step after the exit are outside, and
/// every miss carries a certificate that re-checks.
#[maph(subject = crate::subject::Geometry)]
fn the_slab_interval_has_its_ends_on_the_blocks_faces() {
    const RAYS: [([i64; 3], [i64; 3]); 3] = [
        ([0, 0, 0], [1, 1, 1]),
        ([0, 0, 0], [1, 0, 0]),
        ([0, 0, 0], [0, 1, 0]),
    ];
    const BLOCKS: [[[i64; 3]; 2]; 3] = [
        [[1, 1, 1], [3, 3, 3]],
        [[-3, 0, 0], [-1, 3, 3]],
        [[1, -1, -1], [3, 1, 1]],
    ];
    let mut r = 0usize;
    while r < RAYS.len() {
        let (origin, heading) = RAYS[r];
        let ray = Ray::new(origin, heading);
        let mut b = 0usize;
        while b < BLOCKS.len() {
            let [lo, hi] = BLOCKS[b];
            let block = Block::new(lo, hi);
            match slab(&ray, &block) {
                Ok([enter, exit]) => {
                    assert!(
                        !less(&exit, &enter),
                        "a returned interval ends before it starts"
                    );
                    let entry = ray.at(&enter);
                    let leave = ray.at(&exit);
                    assert!(
                        block.on_face(&entry),
                        "the entry is not on a face of the block"
                    );
                    assert!(
                        block.on_face(&leave),
                        "the exit is not on a face of the block"
                    );
                    let middle = enter.add(&exit).over(2);
                    assert!(
                        block.holds(&ray.at(&middle)),
                        "the midpoint of the interval is outside the block"
                    );
                    assert!(
                        !block.holds(&ray.at(&enter.sub(&Frac::one()))),
                        "a point before the entry is already inside"
                    );
                    assert!(
                        !block.holds(&ray.at(&exit.add(&Frac::one()))),
                        "a point after the exit is still inside"
                    );
                }
                Err(miss) => {
                    assert!(
                        miss.holds(&ray, &block),
                        "the miss certificate does not re-check against the ray and the block"
                    );
                    match miss {
                        Miss::Parallel { axis } => assert!(
                            heading[axis] == 0,
                            "a parallel miss names an axis the ray is not parallel to"
                        ),
                        Miss::Disjoint { enter, exit, .. } => {
                            assert!(
                                less(&exit, &enter),
                                "a disjoint miss has the entry before the exit"
                            );
                        }
                    }
                }
            }
            b += 1;
        }
        r += 1;
    }
}

/// A plane meet lands at the ray's parameter: `t = −(a o + d) / (a · direction)` is what `parameter` reads off
/// the meet, and `at` of that parameter is proportional to the meet.
///
/// Swept over rays and planes whose normal is not orthogonal to the direction, **and** one ray parallel to one
/// wall: its meet is the direction's ideal point (`w = 0`) and its parameter is refused, not zeroed.
#[maph(subject = crate::subject::Geometry)]
fn the_meet_lands_at_the_rays_parameter() {
    const RAYS: [([i64; 3], [i64; 3]); 5] = [
        ([0, 0, 0], [3, 0, 6]),
        ([1, -1, 2], [1, 1, 1]),
        ([-2, 3, 1], [2, -1, 3]),
        ([0, 1, -1], [0, 2, 1]),
        ([0, 0, 1], [1, 0, 0]),
    ];
    const WALLS: [[i64; 4]; 4] = [[0, 0, 1, -5], [1, 1, 1, -1], [1, -2, 0, 3], [0, 1, 1, 2]];
    let mut r = 0usize;
    while r < RAYS.len() {
        let (origin, heading) = RAYS[r];
        let ray = Ray::new(origin, heading);
        let mut w = 0usize;
        while w < WALLS.len() {
            let [a, b, c, d] = WALLS[w];
            let wall = crate::structure::pga::plane(a, b, c, d);
            let denominator = a * heading[0] + b * heading[1] + c * heading[2];
            let numerator = -(a * origin[0] + b * origin[1] + c * origin[2] + d);
            let hit = ray.meet_plane(&wall);
            if denominator == 0 {
                assert!(
                    hit.proportional(&crate::structure::pga::direction(
                        heading[0], heading[1], heading[2]
                    )),
                    "a parallel meet is not the direction's ideal point"
                );
                match ray.parameter(&hit) {
                    Some(_) => assert!(false, "an ideal meet was given a finite parameter"),
                    None => {}
                }
            } else {
                let expected = Frac::new(numerator as i128, denominator as i128);
                match ray.parameter(&hit) {
                    Some(found) => assert!(
                        found.same(&expected),
                        "the parameter read off the meet is not the plane equation's root"
                    ),
                    None => assert!(false, "a finite meet was given no parameter"),
                }
                assert!(
                    hit.proportional(&ray.at(&expected)),
                    "the point at the parameter is not the meet"
                );
                assert!(wall.wedge(&hit).is_zero(), "the meet is not on the wall");
            }
            w += 1;
        }
        r += 1;
    }
}

/// The barycentric weights add to one and reconstruct the point: linear in the three vertices, in exact
/// arithmetic.
///
/// The reconstruction is checked component by component against the point's own homogeneous coordinates, with
/// the three weights' denominators cleared — the two readings are the Cramer weights and the point's
/// coefficients, so a sign error on either side fails. Only the interior point passes the strict inside test;
/// a point on an edge has a zero weight, a vertex has two, and a point beyond an edge has a negative one.
#[maph(subject = crate::subject::Geometry)]
fn the_barycentric_weights_reconstruct_the_point() {
    // the triangle (0,0,0), (3,0,0), (0,3,0) in the plane z = 0
    let p0 = point(0, 0, 0);
    let p1 = point(3, 0, 0);
    let p2 = point(0, 3, 0);
    const SAMPLES: [([i64; 3], i64, bool); 4] = [
        ([1, 1, 0], 1, true),
        ([1, 0, 0], 1, false),
        ([3, 0, 0], 1, false),
        ([2, 2, 0], 1, false),
    ];
    let mut s = 0usize;
    while s < SAMPLES.len() {
        let ([x, y, z], w, should_be_inside) = SAMPLES[s];
        let at = homogeneous(x, y, z, w);
        match barycentric(&p0, &p1, &p2, &at) {
            Some(weights) => {
                let sum = weights[0].add(&weights[1]).add(&weights[2]);
                assert!(
                    sum.same(&Frac::one()),
                    "the barycentric weights do not add to one"
                );
                let h = coordinates(&at);
                let a = coordinates(&p0);
                let b = coordinates(&p1);
                let c = coordinates(&p2);
                let d0 = weights[0].denominator();
                let d1 = weights[1].denominator();
                let d2 = weights[2].denominator();
                let n0 = weights[0].numerator();
                let n1 = weights[1].numerator();
                let n2 = weights[2].numerator();
                let common = d0 * d1 * d2;
                let mut axis = 0usize;
                while axis < 4 {
                    let left = h[axis] as i128 * common;
                    let right = n0 * d1 * d2 * a[axis] as i128
                        + n1 * d0 * d2 * b[axis] as i128
                        + n2 * d0 * d1 * c[axis] as i128;
                    assert!(
                        left == right,
                        "the weights do not reconstruct the point's coordinates"
                    );
                    axis += 1;
                }
                assert!(
                    inside(&weights) == should_be_inside,
                    "the inside test disagrees with the weights' signs"
                );
            }
            None => assert!(false, "a point on the triangle gave no weights"),
        }
        s += 1;
    }
    // a collinear triple has no plane and no weights
    let line = point(0, 0, 0);
    let along = point(1, 0, 0);
    let further = point(2, 0, 0);
    match barycentric(&line, &along, &further, &point(1, 0, 0)) {
        Some(_) => assert!(false, "a collinear triple was given barycentric weights"),
        None => {}
    }
    // a triangle off the axes, with a rational point in a homogeneous form
    let q0 = point(1, 0, 0);
    let q1 = point(0, 1, 0);
    let q2 = point(0, 0, 1);
    match barycentric(&q0, &q1, &q2, &homogeneous(1, 2, 0, 3)) {
        Some(weights) => {
            assert!(
                weights[0].same(&Frac::new(1, 3))
                    && weights[1].same(&Frac::new(2, 3))
                    && weights[2].is_zero(),
                "the rational point (1/3, 2/3, 0) did not get weights (1/3, 2/3, 0)"
            );
        }
        None => assert!(false, "a point on the unit triangle gave no weights"),
    }
}

/// A triangle hit lies on the ray at its parameter, inside the triangle, and its face flag is the right
/// sign of `Π ∧ D`; a refusal has one of four reasons.
///
/// Swept over triangles and rays. For every hit: the point at `t` is proportional to the plane meet and lies
/// on the face, all three weights are positive and add to one, and `front` agrees with `Π ∧ D`. For every
/// `None`: the face is flat, the ray is parallel to it, the meet is behind the origin, or the weights are not
/// strictly positive — one of those four holds. Swapping two vertices leaves the hit at the same `t` with the
/// two weights swapped and flips `front`.
#[maph(subject = crate::subject::Geometry)]
fn the_triangle_hit_lies_on_the_ray_inside_and_faces_with_the_winding() {
    const TRIANGLES: [[[i64; 3]; 3]; 4] = [
        [[0, 0, 0], [3, 0, 0], [0, 3, 0]],
        [[1, 1, 1], [4, 1, 1], [1, 4, 1]],
        [[0, 0, 0], [2, 0, 0], [0, 0, 2]],
        [[0, 0, 0], [1, 1, 1], [2, 2, 2]],
    ];
    const RAYS: [([i64; 3], [i64; 3]); 9] = [
        ([1, 1, 5], [0, 0, -1]),
        ([1, 1, -5], [0, 0, 1]),
        ([1, 1, 5], [0, 0, 1]),
        ([1, 1, 1], [1, 0, 0]),
        ([1, 2, 5], [0, 0, -1]),
        ([0, 0, 5], [0, 0, -1]),
        ([1, 1, 3], [0, 0, -1]),
        ([1, 1, 1], [0, 0, 1]),
        ([1, 3, 2], [0, -1, 0]),
    ];
    let mut t = 0usize;
    while t < TRIANGLES.len() {
        let [a, b, c] = TRIANGLES[t];
        let p0 = point(a[0], a[1], a[2]);
        let p1 = point(b[0], b[1], b[2]);
        let p2 = point(c[0], c[1], c[2]);
        let triangle = Triangle::new(p0, p1, p2);
        let face = triangle.face();
        let mut r = 0usize;
        while r < RAYS.len() {
            let (origin, heading) = RAYS[r];
            let ray = Ray::new(origin, heading);
            let along = face
                .wedge(&direction(heading[0], heading[1], heading[2]))
                .coefficient(Blade::PSEUDOSCALAR);
            match triangle.hit(&ray) {
                Some(hit) => {
                    assert!(!face.is_zero(), "a hit on a flat triangle");
                    assert!(hit.t().numerator() > 0, "a hit behind the origin");
                    let at = ray.at(hit.t());
                    let meet = ray.meet_plane(&face);
                    assert!(
                        at.proportional(&meet),
                        "the point at the parameter is not the plane meet"
                    );
                    assert!(face.wedge(&at).is_zero(), "the hit is not on the face");
                    let w = hit.weights();
                    assert!(inside(w), "the weights of a hit are not strictly positive");
                    assert!(
                        w[0].add(&w[1]).add(&w[2]).same(&Frac::one()),
                        "the weights of a hit do not add to one"
                    );
                    assert!(
                        hit.front() == (along > 0),
                        "the front flag disagrees with the plane's equation along the direction"
                    );
                }
                None => {
                    let mut refused = false;
                    if face.is_zero() {
                        refused = true;
                    } else if along == 0 {
                        refused = true;
                    } else {
                        let meet = ray.meet_plane(&face);
                        match ray.parameter(&meet) {
                            Some(parameter) => {
                                if parameter.numerator() <= 0 {
                                    refused = true;
                                } else {
                                    match barycentric(&p0, &p1, &p2, &meet) {
                                        Some(w) => {
                                            assert!(
                                                !inside(&w),
                                                "a miss was refused but its weights are strictly inside"
                                            );
                                            refused = true;
                                        }
                                        None => assert!(
                                            false,
                                            "a non-flat face with a finite meet gave no weights"
                                        ),
                                    }
                                }
                            }
                            None => refused = true,
                        }
                    }
                    assert!(
                        refused,
                        "a triangle miss was refused for none of the four reasons"
                    );
                }
            }
            let flipped = Triangle::new(p0, p2, p1);
            match (triangle.hit(&ray), flipped.hit(&ray)) {
                (Some(one), Some(two)) => {
                    assert!(one.t().same(two.t()), "swapping two vertices moved the hit");
                    assert!(
                        one.weights()[0].same(&two.weights()[0])
                            && one.weights()[1].same(&two.weights()[2])
                            && one.weights()[2].same(&two.weights()[1]),
                        "swapping two vertices did not swap the weights"
                    );
                    assert!(
                        one.front() == !two.front(),
                        "swapping two vertices did not flip the front"
                    );
                }
                (None, None) => {}
                _ => assert!(false, "a hit depended on the winding"),
            }
            r += 1;
        }
        t += 1;
    }
}
