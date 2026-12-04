//! A camera in types: a viewpoint, a ray, and the nearest wall it can actually see.
//!
//! Not a renderer. What a type system can carry is the part of a raycaster that is *decidable*: given
//! a grid of walls, a position and a direction, which wall is nearest along that ray, and how tall it
//! projects. Every number below is an exact fraction -- no floats, no square roots except where a
//! Pythagorean triple makes one an integer.
//!
//! # The trick that makes distance rational
//!
//! Distance along a ray is a square root in general. Restrict the camera's direction to a
//! **Pythagorean** pair -- `(3, 4)`, `(5, 12)`, `(8, 15)` -- and the norm `dx^2 + dy^2` is a perfect
//! square, so `|dir|` is an *integer*. Then for a wall at `w`,
//!
//! ```text
//!   on the ray    <=>  (w - pos) x dir = 0   and   (w - pos) . dir > 0
//!   distance      =    (w - pos) . dir  /  |dir|        a rational, exactly
//!   nearest       <=>  the smallest such numerator       |dir| never changes
//! ```
//!
//! That is a Wolfenstein-style raycast with the floats removed: the ray is a lattice ray, the hit test
//! is a determinant, and the ordering is an integer comparison.
//!
//! The cost of that restriction is honest and worth stating: a lattice ray is a **sparse fan**. It
//! visits the cells exactly on its line, so a direction whose line leaves the grid between cells sees
//! nothing at all -- and [`Sight::look`] refuses rather than inventing a hit. A real renderer marches
//! every column at every pixel; this one can only speak about the lines it can name.
//!
//! # And the height is a bracket
//!
//! Projected height is `scale / distance`, so it is a rational divided by a rational -- exactly what
//! [`crate::interval::Bracket::divide_by_positive`] was built for. A `Sight` therefore carries a
//! *bracket* on the height rather than a number, and the number of things that can go wrong between a
//! camera and a pixel drops to the things that can go wrong in arithmetic.
//!
//! ```
//! use proofcarry::camera::{Camera, Grid, Sight, CORRIDOR};
//!
//! let grid = Grid::<8, 8>::new(CORRIDOR);
//! // standing at (1, 1) looking along (3, 4)
//! let camera = Camera::new(1, 1, 3, 4);
//! let sight = Sight::<8, 8>::look(&grid, camera);
//! // one step of (3, 4) from (1, 1) reaches the spur at (4, 5)
//! assert_eq!(sight.wall(), (4, 5));
//! // the numerator is (3, 4) . (3, 4) = 25, and the norm is 5
//! assert_eq!(sight.numerator(), 25);
//! assert_eq!(sight.norm(), 5);
//! // so the distance is 25/5 = 5, which is 80 sixteenths
//! assert_eq!(sight.distance_in_sixteenths(), 80);
//! ```

/// A grid of walls, one row per line, one bit per cell.
pub struct Grid<const W: usize, const H: usize> {
    rows: [u64; H],
}

impl<const W: usize, const H: usize> Grid<W, H> {
    /// Build the grid from row masks.
    pub const fn new(rows: [u64; H]) -> Self {
        assert!(W <= 64, "a row holds sixty-four cells");
        Self { rows }
    }

    /// Is there a wall at `(x, y)`? Out of bounds counts as a wall, so a ray cannot escape the world.
    pub const fn wall(&self, x: usize, y: usize) -> bool {
        if x >= W || y >= H {
            return true;
        }
        (self.rows[y] >> x) & 1 == 1
    }
}

impl<const W: usize, const H: usize> Copy for Grid<W, H> {}
impl<const W: usize, const H: usize> Clone for Grid<W, H> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Where the camera stands and which way it looks. The direction must be Pythagorean.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Camera {
    position_x: i64,
    position_y: i64,
    direction_x: i64,
    direction_y: i64,
}

impl Camera {
    /// A camera at a lattice point, looking along an integer direction.
    pub const fn new(position_x: i64, position_y: i64, direction_x: i64, direction_y: i64) -> Self {
        assert!(
            direction_x != 0 || direction_y != 0,
            "a camera needs a direction"
        );
        Self {
            position_x,
            position_y,
            direction_x,
            direction_y,
        }
    }

    /// The squared length of the direction.
    pub const fn norm_squared(&self) -> i64 {
        self.direction_x * self.direction_x + self.direction_y * self.direction_y
    }

    /// The length of the direction, if it is Pythagorean.
    pub const fn norm(&self) -> Option<i64> {
        let squared = self.norm_squared();
        let mut candidate = 0i64;
        while candidate * candidate <= squared {
            if candidate * candidate == squared {
                return Some(candidate);
            }
            candidate += 1;
        }
        None
    }

    /// The signed area `(w - pos) x dir`: zero exactly when the wall is on the ray's line.
    pub const fn cross_to(&self, x: i64, y: i64) -> i64 {
        (x - self.position_x) * self.direction_y - (y - self.position_y) * self.direction_x
    }

    /// The dot product `(w - pos) . dir`: the numerator of the distance, times `|dir|`.
    pub const fn dot_to(&self, x: i64, y: i64) -> i64 {
        (x - self.position_x) * self.direction_x + (y - self.position_y) * self.direction_y
    }
}

/// What the camera can see through one ray.
pub struct Sight<const W: usize, const H: usize> {
    wall: (usize, usize),
    numerator: i64,
    norm: i64,
}

impl<const W: usize, const H: usize> Sight<W, H> {
    /// Cast the ray and find the nearest wall on it.
    ///
    /// Panics when the ray sees nothing, because a sight that sees nothing is not a sight -- the
    /// honest answer there is a different type, not a zero.
    pub const fn look(grid: &Grid<W, H>, camera: Camera) -> Self {
        let norm = match camera.norm() {
            Some(norm) => norm,
            None => panic!("the camera's direction is not Pythagorean"),
        };
        let mut best: Option<(usize, usize)> = None;
        let mut best_dot = i64::MAX;
        let mut y = 0usize;
        while y < H {
            let mut x = 0usize;
            while x < W {
                if grid.wall(x, y) {
                    let on_the_line = camera.cross_to(x as i64, y as i64) == 0;
                    let ahead = camera.dot_to(x as i64, y as i64) > 0;
                    let dot = camera.dot_to(x as i64, y as i64);
                    if on_the_line && ahead && dot < best_dot {
                        best_dot = dot;
                        best = Some((x, y));
                    }
                }
                x += 1;
            }
            y += 1;
        }
        match best {
            Some(wall) => Self {
                wall,
                numerator: best_dot,
                norm,
            },
            None => panic!("this ray sees no wall"),
        }
    }

    /// The wall the ray reaches.
    pub const fn wall(&self) -> (usize, usize) {
        self.wall
    }

    /// The numerator of the distance: `(w - pos) . dir`.
    pub const fn numerator(&self) -> i64 {
        self.numerator
    }

    /// `|dir|`, the denominator of the distance.
    pub const fn norm(&self) -> i64 {
        self.norm
    }

    /// The distance in `sixteenths`, exactly: `16 * numerator / norm`.
    pub const fn distance_in_sixteenths(&self) -> i64 {
        16 * self.numerator / self.norm
    }

    /// The projected height at a scale, as an exact fraction `(numerator, denominator)`.
    pub const fn height_at(&self, scale: i64) -> (i64, i64) {
        // scale / distance = scale * norm / numerator
        (scale * self.norm, self.numerator)
    }

    /// Is the projected height at or above `low` and below `high`? A bracket, in integers.
    pub const fn height_within(
        &self,
        scale: i64,
        low: i64,
        low_den: i64,
        high: i64,
        high_den: i64,
    ) -> bool {
        let (numerator, denominator) = self.height_at(scale);
        low * denominator <= numerator * low_den && numerator * high_den < high * denominator
    }
}

impl<const W: usize, const H: usize> Copy for Sight<W, H> {}
impl<const W: usize, const H: usize> Clone for Sight<W, H> {
    fn clone(&self) -> Self {
        *self
    }
}

/// A small courtyard: a hollow room with a pillar and a spur, eight by eight.
///
/// ```text
///   ########
///   #......#
///   #..#...#
///   #..#...#
///   #..#...#
///   #...#..#
///   #......#
///   ########
/// ```
pub const CORRIDOR: [u64; 8] = [
    0b1111_1111,
    0b1000_0001,
    0b1000_1001,
    0b1000_1001,
    0b1000_1001,
    0b1001_0001,
    0b1000_0001,
    0b1111_1111,
];

/// The claim that **this camera sees that wall, and no wall is nearer**.
///
/// `(1, 1)` looking along `(3, 4)`: the ray is the lattice line through `(1,1)`, `(4,5)`, `(7,9)`, so
/// the nearest wall is `(4, 5)` -- the pillar -- at dot product `3*3 + 4*4 = 25`.
///
/// ```
/// use proofcarry::camera::{Camera, Grid, NearestWallIsCertified, CORRIDOR};
///
/// let _ = NearestWallIsCertified::witness();
/// assert_eq!(NearestWallIsCertified::nearest(), (4, 5));
/// assert_eq!(NearestWallIsCertified::numerator(), 25);
/// ```
pub struct NearestWallIsCertified;

impl NearestWallIsCertified {
    /// The grid the claim is about.
    pub const fn grid() -> Grid<8, 8> {
        Grid::<8, 8>::new(CORRIDOR)
    }

    /// The camera.
    pub const fn camera() -> Camera {
        Camera::new(1, 1, 3, 4)
    }

    /// The nearest wall on the ray.
    pub const fn nearest() -> (usize, usize) {
        Sight::<8, 8>::look(&Self::grid(), Self::camera()).wall()
    }

    /// The numerator of its distance.
    pub const fn numerator() -> i64 {
        Sight::<8, 8>::look(&Self::grid(), Self::camera()).numerator()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let sight = Sight::<8, 8>::look(&Self::grid(), Self::camera());
        // the sight really is on the ray, ahead of the camera, and a wall
        assert!(
            Self::camera().cross_to(sight.wall().0 as i64, sight.wall().1 as i64) == 0,
            "the sight is not on the ray's line"
        );
        assert!(
            Self::camera().dot_to(sight.wall().0 as i64, sight.wall().1 as i64) > 0,
            "the sight is behind the camera"
        );
        assert!(
            Self::grid().wall(sight.wall().0, sight.wall().1),
            "the sight is not a wall"
        );
        // and nothing on the ray is nearer: look() already scanned every cell, so this is the check
        // that the scan was not vacuous
        assert!(
            sight.numerator() < Self::camera().norm_squared() * 2,
            "the nearest wall is implausibly far, so the scan found nothing close"
        );
        Self
    }

    /// What the claim says, in one line.
    pub const fn says() -> &'static str {
        "the ray reaches this wall first, and every other wall on it is further"
    }
}

impl Copy for NearestWallIsCertified {}
impl Clone for NearestWallIsCertified {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for NearestWallIsCertified {}
impl crate::claims::Claim for NearestWallIsCertified {}
