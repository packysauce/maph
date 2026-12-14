//! A camera in types: a viewpoint, a ray, and the nearest wall it can actually see, in `N` dimensions.
//!
//! Not a renderer. What a type system can carry is the part of a raycaster that is *decidable*: given
//! a set of solid cells, a position and a direction, which cell is nearest along that ray. Every number
//! below is exact — no floats, no square roots except where a Pythagorean tuple makes one an integer.
//!
//! # The trick that makes distance rational
//!
//! Distance along a ray is a square root in general. Restrict the camera's direction to a
//! **Pythagorean** tuple — `(3, 4)`, `(5, 12, 0, 0)`, `(1, 2, 2)` — and `|dir|²` is a perfect square, so
//! `|dir|` is an *integer*. Then for a solid cell at `w`,
//!
//! ```text
//!   on the ray    <=>  |w - pos|² |dir|² - ((w - pos) . dir)² = 0   and   (w - pos) . dir > 0
//!   distance      =    (w - pos) . dir  /  |dir|        a rational, exactly
//!   nearest       <=>  the smallest such numerator       |dir| never changes
//! ```
//!
//! That is a Wolfenstein-style raycast with the floats removed: the ray is a lattice ray, the hit test
//! is a determinant, and the ordering is an integer comparison.
//!
//! # Which way is a side? Dimension two only
//!
//! In two dimensions the hit test is the cross product `(w - pos) x dir`, and it does two jobs at once:
//! it vanishes on the line *and* its sign says which side of it a point lies. Those are different facts,
//! and dimension is what separates them.
//!
//! The general test is the **Gram determinant** `|a|²|b|² - (a · b)²`, which is the squared area of the
//! parallelogram — the bivector `a ∧ b` squared. It vanishes exactly when the points are collinear with
//! the camera, in every dimension, and it is never negative. So collinearity generalises and *the sign
//! does not*: a side is only definable relative to a chosen plane, which is why
//! [`cross_to`](Camera::cross_to) exists for `N = 2` alone. Asking for a side in four dimensions is not a
//! missing method, it is a missing choice of plane.
//!
//! # And the height is a bracket
//!
//! Projected height is `scale / distance`, so it is a rational divided by a rational — exactly what
//! [`crate::interval::Bracket::divide_by_positive`] was built for. A `Sight` therefore carries a
//! *bracket* on the height rather than a number. Height is a statement about a picture, so it lives on
//! the two-dimensional sight: in `N` dimensions the picture is `(N-1)`-dimensional and this type does not
//! claim to draw it.
//!
//! ```
//! use maph::camera::{Camera, Grid, Sight, CORRIDOR};
//!
//! let grid = Grid::<8, 8>::new(CORRIDOR);
//! // standing at (1, 1) looking along (3, 4)
//! let camera = Camera::new([1, 1], [3, 4]);
//! let sight = Sight::<2>::look_grid(&grid, camera);
//! // one step of (3, 4) from (1, 1) reaches the spur at (4, 5)
//! assert_eq!(sight.wall(), (4, 5));
//! // the numerator is (3, 4) . (3, 4) = 25, and the norm is 5
//! assert_eq!(sight.numerator(), 25);
//! assert_eq!(sight.norm(), 5);
//! // so the distance is 25/5 = 5, which is 80 sixteenths
//! assert_eq!(sight.distance_in_sixteenths(), 80);
//! ```
//!
//! # The cost of the lattice
//!
//! A lattice ray is a **sparse fan**. It visits the cells exactly on its line, so a direction whose line
//! leaves the room between cells sees nothing at all — and [`Sight::cast`] refuses rather than inventing
//! a hit. A real renderer marches every column at every pixel; this one can only speak about the lines it
//! can name. The two fast marches ([`look_bresenham`], [`look_supercover`]) are two-dimensional by
//! nature — Bresenham's line is a two-dimensional algorithm — so they are stated for `N = 2` and the
//! general cast is the brute scan, which is sound because it skips nothing.
use maph_macros::maph;

/// A grid of walls, one row per line, one bit per cell. The two-dimensional room, in a bitmask.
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

/// A room in `N` dimensions: a box of extent, plus the cells that are solid.
///
/// The box is what makes a ray stop: anything outside the extent counts as solid, so a direction with a
/// zero component cannot slip out through a flat side.
pub struct Room<const N: usize> {
    extent: [i64; N],
    cells: &'static [[i64; N]],
}

impl<const N: usize> Room<N> {
    /// A box of this extent, with these cells solid.
    pub const fn new(extent: [i64; N], cells: &'static [[i64; N]]) -> Self {
        let mut axis = 0usize;
        while axis < N {
            assert!(
                extent[axis] > 0,
                "a room needs an extent in every direction"
            );
            axis += 1;
        }
        Self { extent, cells }
    }

    /// The extent of the box.
    pub const fn extent(&self) -> [i64; N] {
        self.extent
    }

    /// The solid cells, as listed.
    pub const fn cells(&self) -> &'static [[i64; N]] {
        self.cells
    }

    /// Is this cell solid? Outside the box is solid; inside, the list decides.
    pub const fn solid(&self, at: [i64; N]) -> bool {
        let mut axis = 0usize;
        while axis < N {
            if at[axis] < 0 || at[axis] >= self.extent[axis] {
                return true;
            }
            axis += 1;
        }
        let mut index = 0usize;
        while index < self.cells.len() {
            let mut same = true;
            let mut inner = 0usize;
            while inner < N {
                if self.cells[index][inner] != at[inner] {
                    same = false;
                }
                inner += 1;
            }
            if same {
                return true;
            }
            index += 1;
        }
        false
    }
}

impl<const N: usize> Copy for Room<N> {}
impl<const N: usize> Clone for Room<N> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Where the camera stands and which way it looks, in `N` dimensions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Camera<const N: usize> {
    position: [i64; N],
    direction: [i64; N],
}

impl<const N: usize> Camera<N> {
    /// A camera at a lattice point, looking along an integer direction.
    pub const fn new(position: [i64; N], direction: [i64; N]) -> Self {
        let mut axis = 0usize;
        let mut pointing = false;
        while axis < N {
            if direction[axis] != 0 {
                pointing = true;
            }
            axis += 1;
        }
        assert!(pointing, "a camera needs a direction");
        Self {
            position,
            direction,
        }
    }

    /// Where it stands.
    pub const fn position(&self) -> [i64; N] {
        self.position
    }

    /// Which way it looks.
    pub const fn direction(&self) -> [i64; N] {
        self.direction
    }

    /// The squared length of the direction.
    pub const fn norm_squared(&self) -> i64 {
        let mut total = 0i64;
        let mut axis = 0usize;
        while axis < N {
            total += self.direction[axis] * self.direction[axis];
            axis += 1;
        }
        total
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

    /// The dot product `(point - pos) . dir`: the numerator of the distance, times `|dir|`.
    pub const fn dot_to(&self, point: [i64; N]) -> i64 {
        let mut total = 0i64;
        let mut axis = 0usize;
        while axis < N {
            total += (point[axis] - self.position[axis]) * self.direction[axis];
            axis += 1;
        }
        total
    }

    /// The signed area `(w - pos) x dir` in the plane. **Dimension two only.**
    ///
    /// The sign is the half of the two-dimensional answer that does not generalise: it names a side of
    /// the ray's line, and a side needs a plane. In `N` dimensions the same determinant is
    /// [`area_squared_to`](Camera::area_squared_to), which cannot be negative.
    pub const fn cross_to(&self, point: [i64; 2]) -> i64 {
        // the side of the ray that a point is on: the same determinant the crossings use
        crate::geometry::twice_area(
            [self.position[0], self.position[1]],
            point,
            [
                self.position[0] + self.direction[0],
                self.position[1] + self.direction[1],
            ],
        )
    }

    /// The squared area of the parallelogram on the direction and `point - pos`: the Gram determinant.
    ///
    /// This is `|a|²|b|² - (a·b)²`, which is Cauchy-Schwarz's left side and therefore never negative, and
    /// it vanishes exactly when the three points are collinear. In one dimension it is always zero and
    /// every point is on the ray; in two it is the square of the cross product; in `N` it is the squared
    /// area of the bivector, which is the honest generalisation.
    pub const fn area_squared_to(&self, point: [i64; N]) -> i64 {
        let mut a_squared = 0i64;
        let mut b_squared = 0i64;
        let mut a_dot_b = 0i64;
        let mut axis = 0usize;
        while axis < N {
            let a = self.direction[axis];
            let b = point[axis] - self.position[axis];
            a_squared += a * a;
            b_squared += b * b;
            a_dot_b += a * b;
            axis += 1;
        }
        a_squared * b_squared - a_dot_b * a_dot_b
    }

    /// Is this cell on the ray, ahead of the camera?
    pub const fn on_the_ray(&self, point: [i64; N]) -> bool {
        self.area_squared_to(point) == 0 && self.dot_to(point) > 0
    }
}

/// Are two cells the same lattice point? Component-wise, because array `==` is not const.
pub const fn same_cell<const N: usize>(a: [i64; N], b: [i64; N]) -> bool {
    let mut axis = 0usize;
    while axis < N {
        if a[axis] != b[axis] {
            return false;
        }
        axis += 1;
    }
    true
}

impl Camera<2> {
    /// Where it stands, coordinate by coordinate, for the two-dimensional marches.
    pub const fn position_x(&self) -> i64 {
        self.position[0]
    }

    /// Where it stands, coordinate by coordinate.
    pub const fn position_y(&self) -> i64 {
        self.position[1]
    }

    /// Which way it looks, coordinate by coordinate.
    pub const fn direction_x(&self) -> i64 {
        self.direction[0]
    }

    /// Which way it looks, coordinate by coordinate.
    pub const fn direction_y(&self) -> i64 {
        self.direction[1]
    }
}

/// What the camera can see through one ray.
pub struct Sight<const N: usize> {
    cell: [i64; N],
    numerator: i64,
    norm: i64,
}

impl<const N: usize> Sight<N> {
    /// Cast the ray through a room and keep the nearest solid cell on the line.
    ///
    /// The scan is an odometer over the whole box — every cell, decoded from one index — which is what
    /// lets one function serve every `N`. It is sound because it skips nothing, and it is slow for the
    /// same reason. Panics when the ray sees nothing, because a sight that sees nothing is not a sight:
    /// the honest answer there is a different type, not a zero.
    pub const fn cast(room: &Room<N>, camera: Camera<N>) -> Self {
        let norm = match camera.norm() {
            Some(norm) => norm,
            None => panic!("the camera's direction is not Pythagorean"),
        };
        let extent = room.extent();
        let mut total = 1usize;
        let mut axis = 0usize;
        while axis < N {
            total *= extent[axis] as usize;
            axis += 1;
        }

        let mut best: Option<[i64; N]> = None;
        let mut best_dot = i64::MAX;
        let mut index = 0usize;
        while index < total {
            let mut at = [0i64; N];
            let mut rest = index;
            let mut room_axis = 0usize;
            while room_axis < N {
                let span = extent[room_axis] as usize;
                at[room_axis] = (rest % span) as i64;
                rest /= span;
                room_axis += 1;
            }
            if room.solid(at) {
                let dot = camera.dot_to(at);
                if camera.on_the_ray(at) && dot < best_dot {
                    best_dot = dot;
                    best = Some(at);
                }
            }
            index += 1;
        }

        match best {
            Some(cell) => Self {
                cell,
                numerator: best_dot,
                norm,
            },
            None => panic!("this ray sees no wall"),
        }
    }

    /// The cell the ray reaches.
    pub const fn cell(&self) -> [i64; N] {
        self.cell
    }

    /// The numerator of the distance: `(cell - pos) . dir`.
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
}

impl Sight<2> {
    /// Cast the ray through a two-dimensional `Grid`, which is the same cast over a bitmask room.
    pub const fn look_grid<const W: usize, const H: usize>(
        grid: &Grid<W, H>,
        camera: Camera<2>,
    ) -> Self {
        let norm = match camera.norm() {
            Some(norm) => norm,
            None => panic!("the camera's direction is not Pythagorean"),
        };
        let mut best: Option<(i64, i64)> = None;
        let mut best_dot = i64::MAX;
        let mut y = 0usize;
        while y < H {
            let mut x = 0usize;
            while x < W {
                if grid.wall(x, y) {
                    let at = [x as i64, y as i64];
                    let dot = camera.dot_to(at);
                    if camera.on_the_ray(at) && dot < best_dot {
                        best_dot = dot;
                        best = Some((x as i64, y as i64));
                    }
                }
                x += 1;
            }
            y += 1;
        }
        match best {
            Some((x, y)) => Self {
                cell: [x, y],
                numerator: best_dot,
                norm,
            },
            None => panic!("this ray sees no wall"),
        }
    }

    /// The wall the ray reaches, as a pair — the two-dimensional spelling of [`cell`](Sight::cell).
    pub const fn wall(&self) -> (usize, usize) {
        (self.cell[0] as usize, self.cell[1] as usize)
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

    /// The number of cells the brute scan examines: the whole grid, whatever the direction.
    pub const fn cells_examined<const W: usize, const H: usize>() -> usize {
        W * H
    }
}

impl<const N: usize> Copy for Sight<N> {}
impl<const N: usize> Clone for Sight<N> {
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
/// the nearest wall is `(4, 5)` — the pillar — at dot product `3*3 + 4*4 = 25`.
///
/// ```
/// use maph::camera::{Camera, Grid, NearestWallIsCertified, CORRIDOR};
///
/// let _ = NearestWallIsCertified::witness();
/// assert_eq!(NearestWallIsCertified::nearest(), (4, 5));
/// assert_eq!(NearestWallIsCertified::numerator(), 25);
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct NearestWallIsCertified;

impl NearestWallIsCertified {
    /// The grid the claim is about.
    pub const fn grid() -> Grid<8, 8> {
        Grid::<8, 8>::new(CORRIDOR)
    }

    /// The camera.
    pub const fn camera() -> Camera<2> {
        Camera::new([1, 1], [3, 4])
    }

    /// The nearest wall on the ray.
    pub const fn nearest() -> (usize, usize) {
        Sight::<2>::look_grid(&Self::grid(), Self::camera()).wall()
    }

    /// The numerator of its distance.
    pub const fn numerator() -> i64 {
        Sight::<2>::look_grid(&Self::grid(), Self::camera()).numerator()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let sight = Sight::<2>::look_grid(&Self::grid(), Self::camera());
        let at = [sight.wall().0 as i64, sight.wall().1 as i64];
        // the sight really is on the ray's line, ahead of the camera, and a wall
        assert!(
            Self::camera().cross_to(at) == 0,
            "the sight is not on the ray's line"
        );
        assert!(
            Self::camera().dot_to(at) > 0,
            "the sight is behind the camera"
        );
        assert!(
            Self::grid().wall(sight.wall().0, sight.wall().1),
            "the sight is not a wall"
        );
        // and the two spellings of collinearity agree where both are defined
        assert!(
            Self::camera().area_squared_to(at) == 0,
            "the Gram determinant does not vanish where the cross product does"
        );
        // and nothing on the ray is nearer: look() already scanned every cell, so this is the check
        // that the scan was not vacuous
        assert!(
            sight.numerator() < Self::camera().norm_squared() * 2,
            "the nearest wall is implausibly far, so the scan found nothing close"
        );
        Self
    }
}

/// Two cells, one in each layer of a two-layer room.
///
/// The ray below has a zero in its third and fourth components, so it can only ever see the first layer's
/// cell — even though both are solid and both are inside the box.
pub const TWO_LAYERS: [[i64; 4]; 2] = [[4, 5, 0, 0], [4, 5, 1, 0]];

/// The claim that **the cast is the same in four dimensions**.
///
/// Same courtyard ray — from `(1, 1)` along `(3, 4)` — but placed in a four-dimensional room whose
/// extent is `8 x 8 x 2 x 1`. The nearest solid cell on the ray is `(4, 5, 0, 0)`, at numerator `25` and
/// norm `5`: *the same numbers the two-dimensional claim produces*, which is the point. A generalisation
/// that quietly changed the answer would be a second implementation, not a general one.
///
/// The layers are what make the claim a check rather than a restatement: `(4, 5, 1, 0)` is solid and
/// inside the box, and the ray passes alongside it, so the extra axes are live and are correctly not
/// seen.
///
/// ```
/// use maph::camera::{Camera, Room, Sight, TheCastIsTheSameInFourDimensions, TWO_LAYERS};
///
/// let _ = TheCastIsTheSameInFourDimensions::witness();
/// assert_eq!(TheCastIsTheSameInFourDimensions::nearest(), [4, 5, 0, 0]);
/// assert_eq!(TheCastIsTheSameInFourDimensions::numerator(), 25);
/// ```
#[maph(subject = crate::subject::Picture, const_check = true)]
pub struct TheCastIsTheSameInFourDimensions;

impl TheCastIsTheSameInFourDimensions {
    /// The room: eight by eight by two by one.
    pub const fn room() -> Room<4> {
        Room::<4>::new([8, 8, 2, 1], &TWO_LAYERS)
    }

    /// The camera: the courtyard's ray, with two axes switched off.
    pub const fn camera() -> Camera<4> {
        Camera::new([1, 1, 0, 0], [3, 4, 0, 0])
    }

    /// The nearest solid cell on the ray.
    pub const fn nearest() -> [i64; 4] {
        Sight::<4>::cast(&Self::room(), Self::camera()).cell()
    }

    /// The numerator of its distance.
    pub const fn numerator() -> i64 {
        Sight::<4>::cast(&Self::room(), Self::camera()).numerator()
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let sight = Sight::<4>::cast(&Self::room(), Self::camera());
        let cell = sight.cell();

        assert!(
            same_cell(cell, [4, 5, 0, 0]),
            "the four-dimensional cast found a different cell from the two-dimensional one"
        );
        assert!(
            sight.numerator() == NearestWallIsCertified::numerator(),
            "the distance changed when the dimension did, so the generalisation is not general"
        );
        assert!(
            sight.norm() == NearestWallIsCertified::camera().norm().unwrap(),
            "the denominator changed with the dimension"
        );

        // the second layer really is solid, so the axis is live
        assert!(
            Self::room().solid([4, 5, 1, 0]),
            "the cell in the second layer is not solid, so nothing was actually excluded"
        );
        // and the ray is not on its line: the extra axes are doing work
        assert!(
            Self::camera().area_squared_to([4, 5, 1, 0]) > 0,
            "the ray claims to be collinear with a cell in another layer"
        );
        // the cell behind the camera is on the line and is still not seen
        assert!(
            Self::camera().on_the_ray([-2, -3, 0, 0]) == false,
            "a cell behind the camera counts as on the ray"
        );
        Self
    }
}

/// **Bresenham's line**, marched until it hits something: one cell per step, and on a perfect
/// diagonal it steps straight across the corner.
///
/// O(steps) instead of the brute scan's O(width x height), and **unsound for occlusion**: when the
/// ideal line passes exactly through a corner it steps to the far cell, and the two cells that touch
/// that corner are never examined. [`BresenhamSlipsThroughCorners`] exhibits the gap. Two-dimensional
/// by nature: Bresenham's line is a two-dimensional algorithm, so it has no `N`.
pub const fn look_bresenham<const W: usize, const H: usize>(
    grid: &Grid<W, H>,
    camera: Camera<2>,
    max_steps: usize,
) -> Option<Stop> {
    let dx = camera.direction_x();
    let dy = camera.direction_y();
    let step_x: i64 = if dx > 0 {
        1
    } else if dx < 0 {
        -1
    } else {
        0
    };
    let step_y: i64 = if dy > 0 {
        1
    } else if dy < 0 {
        -1
    } else {
        0
    };
    let dx_abs = if dx < 0 { -dx } else { dx };
    let dy_abs = if dy < 0 { -dy } else { dy };

    let mut x = camera.position_x();
    let mut y = camera.position_y();
    let mut error: i64 = 0;
    let mut taken = 0usize;
    while taken < max_steps {
        let mut corner = false;
        if error < 0 {
            error += dy_abs;
            x += step_x;
        } else if error > 0 {
            error -= dx_abs;
            y += step_y;
        } else {
            // a corner: take both steps and land on the far cell only
            x += step_x;
            y += step_y;
            corner = true;
        }
        taken += 1;
        if x < 0 || y < 0 {
            return Some(Stop {
                cell: (0, 0),
                steps: taken,
                corner,
            });
        }
        let cell = (x as usize, y as usize);
        if grid.wall(cell.0, cell.1) {
            return Some(Stop {
                cell,
                steps: taken,
                corner,
            });
        }
    }
    None
}

/// **Supercover**, marched until it hits something: every cell the ray touches, corners included.
///
/// When the ideal line passes through a corner, both cells meeting there are examined, which closes
/// the gap Bresenham slips through. The crossing times are compared by cross-multiplication, so a tie
/// *is* the corner and there is no rounding anywhere.
pub const fn look_supercover<const W: usize, const H: usize>(
    grid: &Grid<W, H>,
    camera: Camera<2>,
    max_steps: usize,
) -> Option<Stop> {
    let dx = camera.direction_x();
    let dy = camera.direction_y();
    let step_x: i64 = if dx > 0 {
        1
    } else if dx < 0 {
        -1
    } else {
        0
    };
    let step_y: i64 = if dy > 0 {
        1
    } else if dy < 0 {
        -1
    } else {
        0
    };
    let dx_abs = if dx < 0 { -dx } else { dx };
    let dy_abs = if dy < 0 { -dy } else { dy };

    let mut x = camera.position_x();
    let mut y = camera.position_y();
    // the next vertical crossing in units of 1/dx_abs, the next horizontal in units of 1/dy_abs
    let mut cross_x: i64 = dy_abs;
    let mut cross_y: i64 = dx_abs;
    let mut taken = 0usize;
    while taken < max_steps {
        let next_vertical = cross_x * dy_abs;
        let next_horizontal = cross_y * dx_abs;
        let corner = next_vertical == next_horizontal;
        // on a corner, both neighbours are touched before the diagonal step
        if corner {
            let beside_x = (x + step_x, y);
            let beside_y = (x, y + step_y);
            if beside_x.0 >= 0
                && beside_x.1 >= 0
                && grid.wall(beside_x.0 as usize, beside_x.1 as usize)
            {
                return Some(Stop {
                    cell: (beside_x.0 as usize, beside_x.1 as usize),
                    steps: taken + 1,
                    corner: true,
                });
            }
            if beside_y.0 >= 0
                && beside_y.1 >= 0
                && grid.wall(beside_y.0 as usize, beside_y.1 as usize)
            {
                return Some(Stop {
                    cell: (beside_y.0 as usize, beside_y.1 as usize),
                    steps: taken + 1,
                    corner: true,
                });
            }
            x += step_x;
            y += step_y;
            cross_x += dy_abs;
            cross_y += dx_abs;
        } else if next_vertical < next_horizontal {
            x += step_x;
            cross_x += dy_abs;
        } else {
            y += step_y;
            cross_y += dx_abs;
        }
        taken += 1;
        if x < 0 || y < 0 {
            return Some(Stop {
                cell: (0, 0),
                steps: taken,
                corner,
            });
        }
        let cell = (x as usize, y as usize);
        if grid.wall(cell.0, cell.1) {
            return Some(Stop {
                cell,
                steps: taken,
                corner,
            });
        }
    }
    None
}

/// Where a march stopped, and how many steps it took to get there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stop {
    /// The cell the march stopped in.
    pub cell: (usize, usize),
    /// The number of steps taken.
    pub steps: usize,
    /// Did it stop by crossing a corner?
    pub corner: bool,
}

/// The grid with a **diagonal gap**: two walls meeting only at a shared corner.
///
/// ```text
///   ....
///   .#..      camera at (1, 1), looking (1, 1)
///   ..#.
///   ....
/// ```
pub const DIAGONAL_GAP: [u64; 4] = [0b0000, 0b0100, 0b0010, 0b0000];

/// The claim that **Bresenham slips through a corner** that supercover closes.
///
/// The camera stands at `(1, 1)` between two walls that touch only at the shared corner of `(2, 1)`
/// and `(1, 2)`, and looks along `(1, 1)`. The ideal line passes exactly through that corner.
///
/// ```
/// use maph::camera::{BresenhamSlipsThroughCorners, DIAGONAL_GAP};
///
/// let _ = BresenhamSlipsThroughCorners::witness();
/// // Bresenham sails past both walls
/// assert_eq!(BresenhamSlipsThroughCorners::bresenham_stops_at(), (4, 4));
/// // supercover stops at the corner, where the walls are
/// assert_eq!(BresenhamSlipsThroughCorners::supercover_stops_at(), (2, 1));
/// ```
#[maph(subject = crate::subject::Picture, cite(authors = "Bresenham, J. E.", year = "1965", title = "Algorithm for computer control of a digital plotter", venue = "IBM Systems Journal 4(1)"), const_check = true)]
pub struct BresenhamSlipsThroughCorners;

impl BresenhamSlipsThroughCorners {
    /// The grid.
    pub const fn grid() -> Grid<4, 4> {
        Grid::<4, 4>::new(DIAGONAL_GAP)
    }

    /// The camera.
    pub const fn camera() -> Camera<2> {
        Camera::new([1, 1], [1, 1])
    }

    /// Where Bresenham's march stops.
    pub const fn bresenham_stops_at() -> (usize, usize) {
        match look_bresenham::<4, 4>(&Self::grid(), Self::camera(), 8) {
            Some(stop) => stop.cell,
            None => (0, 0),
        }
    }

    /// Where supercover's march stops.
    pub const fn supercover_stops_at() -> (usize, usize) {
        match look_supercover::<4, 4>(&Self::grid(), Self::camera(), 8) {
            Some(stop) => stop.cell,
            None => (0, 0),
        }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let (bx, by) = Self::bresenham_stops_at();
        let (sx, sy) = Self::supercover_stops_at();
        let past_the_walls = bx == 4 && by == 4;
        assert!(
            !wall_at(DIAGONAL_GAP, 4, 4, bx, by) || past_the_walls,
            "Bresenham stopped on a real wall, so the gap was not exhibited"
        );
        assert!(
            wall_at(DIAGONAL_GAP, 4, 4, sx, sy),
            "supercover did not stop at a wall"
        );
        assert!(
            bx != sx || by != sy,
            "the two marches agreed, so there is nothing to compare"
        );
        assert!(
            wall_at(DIAGONAL_GAP, 4, 4, 2, 1) && wall_at(DIAGONAL_GAP, 4, 4, 1, 2),
            "the two walls are not where the story puts them"
        );
        Self
    }
}

/// Is there a wall at `(x, y)` in a fixed grid?
pub const fn wall_at(rows: [u64; 4], width: usize, height: usize, x: usize, y: usize) -> bool {
    if x >= width || y >= height {
        return true;
    }
    (rows[y] >> x) & 1 == 1
}
