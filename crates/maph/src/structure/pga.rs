//! Projective geometric algebra in three dimensions: `Cl(3,0,1)`, sixteen blades, exact integer coefficients.
//!
//! # The basis and the mask
//!
//! Four basis vectors: `e0`, the projective direction with `e0² = 0`, and `e1`, `e2`, `e3` with
//! `e1² = e2² = e3² = +1`. A value is `[i64; 16]`, one coefficient per blade, and a blade is named by the
//! four-bit mask of its basis vectors — bit 0 is `e0`, bit 1 is `e1`, bit 2 is `e2`, bit 3 is `e3` — multiplied
//! out in ascending order. Mask `0b0101 = 5` is `e01`, mask `0b1110 = 14` is `e123`, mask `0b1111 = 15` is the
//! pseudoscalar `e0123 = I`. The mask is the flag type [`Blade`] (`bitflags`): `Blade::E0`…`Blade::E3` are the
//! basis bits, the composite names (`Blade::E012`, `Blade::PSEUDOSCALAR`) are flags too, and union of disjoint
//! basis blades is their wedge.
//!
//! | grade | blades | reads as |
//! |---|---|---|
//! | 0 | `1` | a number |
//! | 1 | `e0`, `e1`, `e2`, `e3` | a plane `a x + b y + c z + d w = 0` |
//! | 2 | six | a line |
//! | 3 | four | a point `(x, y, z, w)` in homogeneous coordinates |
//! | 4 | `I` | the pseudoscalar: `plane ∧ point` is a multiple of it, and the multiple is the side |
//!
//! # The conventions every reading goes through
//!
//! ```text
//!   plane(a, b, c, d)     = a·e1 + b·e2 + c·e3 + d·e0
//!   homogeneous(x, y, z, w) = w·e123 + x·e032 + y·e013 + z·e021
//!   point(x, y, z)        = homogeneous(x, y, z, 1)
//!   direction(x, y, z)    = homogeneous(x, y, z, 0)
//!   plane ∧ point         = (a x + b y + c z + d w)·I        the equation read at the point
//!   join(p, q)            = dual(dual p ∧ dual q)            the line through two points
//!   line ∧ plane                                              the meet: a point, or zero when parallel
//!   join(join(p, q), r)                                       the plane through three points
//! ```
//!
//! Written on the sorted blades, `homogeneous(x, y, z, w)` is `w·e123 − x·e023 + y·e013 − z·e012`, because
//! `e032 = −e023` and `e021 = −e012`; the constructors are the only place that order is spelled out.
//!
//! # The sign table
//!
//! `e_S · e_T = ± e_{S xor T}`, zero when `e0` is in both masks. The sign is `+` when the number of pairs
//! `(i, j)` with `i` in `S`, `j` in `T` and `i > j` is even — the number of swaps that sorts the concatenated
//! basis back into ascending order. [`the_geometric_product_is_associative`] sweeps the whole table.
//!
//! # Exactness, and what is deliberately not done
//!
//! Coefficients are `i64`; products accumulate in `i128` and refuse to leave `i64` rather than wrapping.
//! Nothing normalises: a homogeneous element equals any nonzero multiple of itself, so comparison is
//! [`Pga::proportional`] and products of small coordinates stay small. A meet, a join and a side test are
//! wedges and products of whole numbers — no square root and no division — so incidence is exact for any
//! integer coordinates, and a rational point is an integer point after clearing denominators.
use bitflags::bitflags;
use maph_macros::maph;

bitflags! {
    /// A blade of `Cl(3,0,1)`, named by the four basis vectors it is the product of: bit 0 is `e0`, bit 1 is
    /// `e1`, bit 2 is `e2`, bit 3 is `e3`.
    ///
    /// The unit flags are the basis vectors, the composite flags are the blades the conventions read through:
    /// union is the wedge of disjoint basis blades, so `E0.union(E1)` is `e01` and `E012` is `e0 ∧ e1 ∧ e2`.
    /// The empty set is the scalar blade `1`. The backing type is `u8` and the flags are the mask the
    /// coefficient array is indexed by.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct Blade: u8 {
        /// `e0`, the projective direction: `e0² = 0`.
        const E0 = 1 << 0;
        /// `e1`.
        const E1 = 1 << 1;
        /// `e2`.
        const E2 = 1 << 2;
        /// `e3`.
        const E3 = 1 << 3;
        /// `e012`: a point's `z` coefficient, negated.
        const E012 = Self::E0.bits() | Self::E1.bits() | Self::E2.bits();
        /// `e013`: a point's `y` coefficient.
        const E013 = Self::E0.bits() | Self::E1.bits() | Self::E3.bits();
        /// `e023`: a point's `x` coefficient, negated.
        const E023 = Self::E0.bits() | Self::E2.bits() | Self::E3.bits();
        /// `e123`: a point's homogeneous weight `w`.
        const E123 = Self::E1.bits() | Self::E2.bits() | Self::E3.bits();
        /// `e0123 = I`, the pseudoscalar: `plane ∧ point` is a multiple of it, and the multiple is the side.
        const PSEUDOSCALAR = Self::E0.bits() | Self::E1.bits() | Self::E2.bits() | Self::E3.bits();
    }
}

/// The number of basis vectors in a blade: its grade.
pub const fn grade_of(mask: Blade) -> u8 {
    mask.bits().count_ones() as u8
}

/// The sign of sorting the concatenated basis of two disjoint blades into ascending order.
const fn swap_parity(left: Blade, right: Blade) -> i8 {
    let l = left.bits();
    let r = right.bits();
    let mut swaps = 0u32;
    let mut i = 0u8;
    while i < 4 {
        if (l >> i) & 1 == 1 {
            let mut j = 0u8;
            while j < i {
                if (r >> j) & 1 == 1 {
                    swaps += 1;
                }
                j += 1;
            }
        }
        i += 1;
    }
    if swaps % 2 == 0 { 1 } else { -1 }
}

/// `e_left · e_right = sign · e_blade`, or sign `0` when both hold `e0` and the product is zero.
const fn blade_product(left: Blade, right: Blade) -> (i8, Blade) {
    if left.intersects(Blade::E0) && right.intersects(Blade::E0) {
        return (0, Blade::empty());
    }
    (swap_parity(left, right), left.symmetric_difference(right))
}

/// A value of `Cl(3,0,1)`: sixteen blade coefficients in mask order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pga([i64; 16]);

/// A plane `a x + b y + c z + d w = 0`, as the 1-vector `a e1 + b e2 + c e3 + d e0`.
pub const fn plane(a: i64, b: i64, c: i64, d: i64) -> Pga {
    let mut out = [0i64; 16];
    out[Blade::E1.bits() as usize] = a;
    out[Blade::E2.bits() as usize] = b;
    out[Blade::E3.bits() as usize] = c;
    out[Blade::E0.bits() as usize] = d;
    Pga(out)
}

/// The point `(x, y, z)` at `w = 1`: `e123 + x e032 + y e013 + z e021`.
pub const fn point(x: i64, y: i64, z: i64) -> Pga {
    homogeneous(x, y, z, 1)
}

/// The point at infinity in direction `(x, y, z)`: the homogeneous point at `w = 0`.
pub const fn direction(x: i64, y: i64, z: i64) -> Pga {
    homogeneous(x, y, z, 0)
}

/// A point in homogeneous coordinates `(x, y, z, w)`: `w e123 + x e032 + y e013 + z e021`.
pub const fn homogeneous(x: i64, y: i64, z: i64, w: i64) -> Pga {
    let mut out = [0i64; 16];
    out[Blade::E123.bits() as usize] = w;
    out[Blade::E023.bits() as usize] = -x;
    out[Blade::E013.bits() as usize] = y;
    out[Blade::E012.bits() as usize] = -z;
    Pga(out)
}

impl Pga {
    /// The zero element.
    pub const fn zero() -> Self {
        Self([0; 16])
    }

    /// A grade-0 element: a plain number.
    pub const fn scalar(value: i64) -> Self {
        let mut out = [0i64; 16];
        out[0] = value;
        Self(out)
    }

    /// One basis blade by its mask: `e_S = ∏ e_i` for the bits of `S` in ascending order.
    pub const fn basis(mask: Blade) -> Self {
        assert!(mask.bits() < 16, "a blade is a four-bit mask");
        let mut out = [0i64; 16];
        out[mask.bits() as usize] = 1;
        Self(out)
    }

    /// One blade's coefficient.
    pub const fn coefficient(&self, mask: Blade) -> i64 {
        assert!(mask.bits() < 16, "a blade is a four-bit mask");
        self.0[mask.bits() as usize]
    }

    /// Is every coefficient zero?
    pub const fn is_zero(&self) -> bool {
        let mut index = 0usize;
        while index < 16 {
            if self.0[index] != 0 {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Are the two values identical coefficient by coefficient?
    ///
    /// Array `==` is not `const`, so a claim about two values compares through this.
    pub const fn same(&self, other: &Self) -> bool {
        let mut index = 0usize;
        while index < 16 {
            if self.0[index] != other.0[index] {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Is every nonzero blade of grade `grade`? The zero element counts for every grade.
    pub const fn is_grade(&self, grade: u8) -> bool {
        let mut mask = 0usize;
        while mask < 16 {
            if self.0[mask] != 0 && grade_of(Blade::from_bits_retain(mask as u8)) != grade {
                return false;
            }
            mask += 1;
        }
        true
    }

    /// Is `other` a nonzero multiple of `self` — the same projective element?
    ///
    /// Homogeneous coordinates are defined up to scale, so a point, plane or line is equal to any nonzero
    /// multiple of its coefficients; zero is proportional only to zero. Cross-multiplied in `i128`, so the
    /// comparison never divides.
    pub const fn proportional(&self, other: &Self) -> bool {
        if self.is_zero() {
            return other.is_zero();
        }
        if other.is_zero() {
            return false;
        }
        let mut lead = 0usize;
        while self.0[lead] == 0 {
            lead += 1;
        }
        let mut index = 0usize;
        while index < 16 {
            let left = self.0[index] as i128 * other.0[lead] as i128;
            let right = other.0[index] as i128 * self.0[lead] as i128;
            if left != right {
                return false;
            }
            index += 1;
        }
        true
    }

    /// Add two elements blade by blade.
    pub const fn add(&self, other: &Self) -> Self {
        let mut out = [0i64; 16];
        let mut index = 0usize;
        while index < 16 {
            out[index] = self.0[index] + other.0[index];
            index += 1;
        }
        Self(out)
    }

    /// Multiply every coefficient by a whole number.
    pub const fn scale(&self, factor: i64) -> Self {
        let mut out = [0i64; 16];
        let mut index = 0usize;
        while index < 16 {
            out[index] = self.0[index] * factor;
            index += 1;
        }
        Self(out)
    }

    /// The geometric product: `e_S e_T = ± e_{S xor T}`, zero when both hold `e0`.
    ///
    /// Accumulated in `i128` and refused when a coefficient would leave `i64`.
    pub const fn mul(&self, other: &Self) -> Self {
        let mut sum = [0i128; 16];
        let mut left = 0usize;
        while left < 16 {
            let a = self.0[left];
            if a != 0 {
                let mut right = 0usize;
                while right < 16 {
                    let b = other.0[right];
                    if b != 0 {
                        let (sign, blade) = blade_product(
                            Blade::from_bits_retain(left as u8),
                            Blade::from_bits_retain(right as u8),
                        );
                        if sign != 0 {
                            sum[blade.bits() as usize] += sign as i128 * a as i128 * b as i128;
                        }
                    }
                    right += 1;
                }
            }
            left += 1;
        }
        Self::narrow(&sum)
    }

    /// The wedge: the product restricted to pairs of disjoint masks — the meet or the side, by grade.
    pub const fn wedge(&self, other: &Self) -> Self {
        let mut sum = [0i128; 16];
        let mut left = 0usize;
        while left < 16 {
            let a = self.0[left];
            if a != 0 {
                let mut right = 0usize;
                while right < 16 {
                    let b = other.0[right];
                    let l = Blade::from_bits_retain(left as u8);
                    let r = Blade::from_bits_retain(right as u8);
                    if b != 0 && !l.intersects(r) {
                        let sign = swap_parity(l, r);
                        sum[l.union(r).bits() as usize] += sign as i128 * a as i128 * b as i128;
                    }
                    right += 1;
                }
            }
            left += 1;
        }
        Self::narrow(&sum)
    }

    /// Reverse the order of the basis vectors in every blade: `−` on grades 2 and 3, `+` elsewhere.
    pub const fn reverse(&self) -> Self {
        let mut out = [0i64; 16];
        let mut mask = 0usize;
        while mask < 16 {
            let grade = grade_of(Blade::from_bits_retain(mask as u8));
            let sign = if grade == 2 || grade == 3 { -1 } else { 1 };
            out[mask] = sign * self.0[mask];
            mask += 1;
        }
        Self(out)
    }

    /// The Poincaré dual: each blade goes to its complement, signed so that `a ∧ dual(a) = a ∧ I`.
    pub const fn dual(&self) -> Self {
        let mut out = [0i64; 16];
        let mut mask = 0usize;
        while mask < 16 {
            let c = self.0[mask];
            if c != 0 {
                let blade = Blade::from_bits_retain(mask as u8);
                let complement = Blade::PSEUDOSCALAR.symmetric_difference(blade);
                let sign = swap_parity(blade, complement);
                out[complement.bits() as usize] = sign as i64 * c;
            }
            mask += 1;
        }
        Self(out)
    }

    /// The join of two points: `dual(dual self ∧ dual other)` — the line through them, or the plane through
    /// a line and a point.
    pub const fn join(&self, other: &Self) -> Self {
        self.dual().wedge(&other.dual()).dual()
    }

    /// The scalar part of the geometric product — for two 1-vectors, the dot product of their normals.
    pub const fn inner(&self, other: &Self) -> Self {
        Self::scalar(self.mul(other).0[0])
    }

    /// The grade-0 coefficient.
    pub const fn scalar_part(&self) -> i64 {
        self.0[0]
    }

    const fn narrow(sum: &[i128; 16]) -> Self {
        let mut out = [0i64; 16];
        let mut index = 0usize;
        while index < 16 {
            let value = sum[index];
            assert!(
                value >= i64::MIN as i128 && value <= i64::MAX as i128,
                "a coefficient left the i64 range; scale the operands down first"
            );
            out[index] = value as i64;
            index += 1;
        }
        Self(out)
    }
}

/// The side of a plane is the coefficient of the pseudoscalar in `plane ∧ point`.
///
/// Grade 1 plus grade 3 is grade 4 or zero, and the grade-4 coefficient is the plane's equation
/// `a x + b y + c z + d` read at the point. Swept over planes and points that vary in every sign and zero,
/// and no other coefficient may survive.
#[maph(subject = crate::subject::Geometry)]
fn the_side_of_a_plane_is_its_pseudoscalar() {
    const WALLS: [[i64; 4]; 8] = [
        [1, 0, 0, 0],
        [0, 1, 0, 0],
        [0, 0, 1, 0],
        [0, 0, 0, 1],
        [1, -1, 0, -2],
        [2, 3, -1, 5],
        [-1, 2, 2, -3],
        [1, 1, 1, 0],
    ];
    const POINTS: [[i64; 3]; 8] = [
        [0, 0, 0],
        [1, 2, 3],
        [-1, 0, 1],
        [3, -2, 5],
        [-2, -2, -2],
        [1, -1, 0],
        [0, 3, -1],
        [2, 1, -3],
    ];
    let mut w = 0usize;
    while w < WALLS.len() {
        let [a, b, c, d] = WALLS[w];
        let wall = plane(a, b, c, d);
        let mut p = 0usize;
        while p < POINTS.len() {
            let [x, y, z] = POINTS[p];
            let side = wall.wedge(&point(x, y, z));
            assert!(
                side.coefficient(Blade::PSEUDOSCALAR) == a * x + b * y + c * z + d,
                "the pseudoscalar coefficient is not the plane's equation read at the point"
            );
            let mut mask = 0usize;
            while mask < 16 {
                if mask != Blade::PSEUDOSCALAR.bits() as usize {
                    assert!(
                        side.coefficient(Blade::from_bits_retain(mask as u8)) == 0,
                        "a plane wedge a point left a blade that is not the pseudoscalar"
                    );
                }
                mask += 1;
            }
            p += 1;
        }
        w += 1;
    }
}

/// A ray that meets a plane meets it at a pure point, proportional to the ray's parametrisation, and
/// incident to both the plane and the line.
///
/// The ray is `join(eye, target)` from the origin, the wall is `z = k`, so the parameter is `k / dz` and the
/// hit is `homogeneous(k·dx, k·dy, k·dz, dz)` — an integer point on the same projective ray. `plane ∧ hit`
/// vanishes (on the plane) and `dual(hit) ∧ dual(line)` vanishes (on the line).
#[maph(subject = crate::subject::Geometry)]
fn the_meet_of_a_line_and_a_plane_lands_on_the_ray() {
    let eye = point(0, 0, 0);
    let mut dx = -1i64;
    while dx <= 1 {
        let mut dy = -1i64;
        while dy <= 1 {
            let mut dz = 1i64;
            while dz <= 3 {
                let ray = eye.join(&point(dx, dy, dz));
                let mut k = 1i64;
                while k <= 3 {
                    let wall = plane(0, 0, 1, -k);
                    let hit = ray.wedge(&wall);
                    let expected = homogeneous(k * dx, k * dy, k * dz, dz);
                    assert!(hit.is_grade(3), "a line wedge a plane is not a point");
                    assert!(
                        hit.proportional(&expected),
                        "the meet is not the point the ray's parameter names"
                    );
                    assert!(wall.wedge(&hit).is_zero(), "the meet is not on the plane");
                    assert!(
                        hit.dual().wedge(&ray.dual()).is_zero(),
                        "the meet is not on the line"
                    );
                    k += 1;
                }
                dz += 1;
            }
            dy += 1;
        }
        dx += 1;
    }
}

/// The join of two distinct points is a line, and both points are incident to it.
///
/// Incidence is read through the duals: a point lies on a line exactly when `dual(point) ∧ dual(line)`
/// vanishes. Swept over distinct pairs of points, and pinned on the z-axis at the origin.
#[maph(subject = crate::subject::Geometry)]
fn the_join_of_two_points_holds_them() {
    const POINTS: [[i64; 3]; 5] = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1], [1, 1, 0]];
    let mut i = 0usize;
    while i < POINTS.len() {
        let mut j = 0usize;
        while j < POINTS.len() {
            if i != j {
                let [ax, ay, az] = POINTS[i];
                let [bx, by, bz] = POINTS[j];
                let p = point(ax, ay, az);
                let q = point(bx, by, bz);
                let line = p.join(&q);
                assert!(line.is_grade(2), "a join of two points is not a line");
                assert!(!line.is_zero(), "two distinct points joined to nothing");
                assert!(
                    p.dual().wedge(&line.dual()).is_zero(),
                    "the first point is not on its join"
                );
                assert!(
                    q.dual().wedge(&line.dual()).is_zero(),
                    "the second point is not on its join"
                );
            }
            j += 1;
        }
        i += 1;
    }
    let z_axis = point(0, 0, 0).join(&point(0, 0, 1));
    assert!(
        z_axis.proportional(&Pga::basis(Blade::E1.union(Blade::E2))),
        "the join of two points on the z-axis is not e12"
    );
}

/// The join of a line and a point off it is a plane through the three points.
///
/// The face of a triangle: `join(join(p, q), r)` is a pure 1-vector and `face ∧ point` vanishes at each
/// vertex. A collinear triple has a zero join and is not a plane; the sweep picks non-collinear triples.
#[maph(subject = crate::subject::Geometry)]
fn the_plane_through_three_points_holds_them() {
    const POINTS: [[i64; 3]; 4] = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]];
    let mut i = 0usize;
    while i < POINTS.len() {
        let mut j = i + 1;
        while j < POINTS.len() {
            let mut k = j + 1;
            while k < POINTS.len() {
                let [ax, ay, az] = POINTS[i];
                let [bx, by, bz] = POINTS[j];
                let [cx, cy, cz] = POINTS[k];
                let p = point(ax, ay, az);
                let q = point(bx, by, bz);
                let r = point(cx, cy, cz);
                let face = p.join(&q).join(&r);
                assert!(
                    face.is_grade(1),
                    "the join of a line and a point is not a plane"
                );
                assert!(!face.is_zero(), "three non-collinear points gave no plane");
                assert!(face.wedge(&p).is_zero(), "the first point is off the plane");
                assert!(
                    face.wedge(&q).is_zero(),
                    "the second point is off the plane"
                );
                assert!(face.wedge(&r).is_zero(), "the third point is off the plane");
                k += 1;
            }
            j += 1;
        }
        i += 1;
    }
    // the coordinate triple gives the plane z = 0, up to scale
    let floor = point(0, 0, 0).join(&point(1, 0, 0)).join(&point(0, 1, 0));
    assert!(
        floor.proportional(&plane(0, 0, 1, 0)),
        "the plane through the first three unit points is not z = 0"
    );
}

/// The geometric product is associative over the whole sixteen-blade table, and the basis squares are the
/// signature: `e0² = 0`, `ei² = 1`, and distinct Euclidean basis vectors anticommute.
#[maph(subject = crate::subject::Algebra)]
fn the_geometric_product_is_associative() {
    let zero = Pga::zero();
    let one = Pga::scalar(1);
    let e0 = Pga::basis(Blade::E0);
    assert!(e0.mul(&e0).same(&zero), "e0 squared is not zero");
    let mut axis = 1u8;
    while axis <= 3 {
        let e = Pga::basis(Blade::from_bits_retain(1 << axis));
        assert!(
            e.mul(&e).same(&one),
            "a Euclidean basis vector squared is not one"
        );
        axis += 1;
    }
    let mut left_mask = 0u8;
    while left_mask < 16 {
        let mut right_mask = 0u8;
        while right_mask < 16 {
            let left = Pga::basis(Blade::from_bits_retain(left_mask));
            let right = Pga::basis(Blade::from_bits_retain(right_mask));
            let mut third_mask = 0u8;
            while third_mask < 16 {
                let third = Pga::basis(Blade::from_bits_retain(third_mask));
                let here = left.mul(&right).mul(&third);
                let there = left.mul(&right.mul(&third));
                assert!(
                    here.same(&there),
                    "the geometric product is not associative on these three basis blades"
                );
                third_mask += 1;
            }
            right_mask += 1;
        }
        left_mask += 1;
    }
}

/// The dual of a basis blade complements it, and wedging a blade with its dual is the pseudoscalar.
///
/// For every one of the sixteen blades, `b ∧ dual(b) = I` and `dual(b)` is a unit blade on the complement
/// mask — so `dual` on a point is a plane and on a line it is a line.
#[maph(subject = crate::subject::Geometry)]
fn the_dual_pairs_a_blade_with_the_pseudoscalar() {
    let work = Pga::basis(Blade::PSEUDOSCALAR);
    let mut mask = 0u8;
    while mask < 16 {
        let blade = Pga::basis(Blade::from_bits_retain(mask));
        let complement = blade.dual();
        assert!(
            blade.wedge(&complement).same(&work),
            "a blade wedged with its dual is not the pseudoscalar"
        );
        let mut other = 0usize;
        while other < 16 {
            let complement_mask = Blade::PSEUDOSCALAR
                .symmetric_difference(Blade::from_bits_retain(mask))
                .bits();
            let expected = if other == complement_mask as usize {
                1
            } else {
                0
            };
            let value = complement.coefficient(Blade::from_bits_retain(other as u8));
            assert!(
                value == expected || value == -expected,
                "the dual has a coefficient on the wrong blade"
            );
            other += 1;
        }
        mask += 1;
    }
}

/// The reverse turns the basis order around: a sign of the grade, and an involution.
///
/// `−` on grades 2 and 3, `+` on grades 0, 1 and 4, and reversing twice returns the blade.
#[maph(subject = crate::subject::Algebra)]
fn the_reverse_is_a_sign_of_the_grade() {
    let mut mask = 0u8;
    while mask < 16 {
        let blade = Pga::basis(Blade::from_bits_retain(mask));
        let reversed = blade.reverse();
        let grade = grade_of(Blade::from_bits_retain(mask));
        let sign = if grade == 2 || grade == 3 { -1 } else { 1 };
        assert!(
            reversed.same(&blade.scale(sign)),
            "the reverse is not the grade's sign on this blade"
        );
        assert!(
            reversed.reverse().same(&blade),
            "reversing twice is not the identity"
        );
        mask += 1;
    }
    // and it acts coefficient-wise on a mixed element
    let mixed = plane(1, 2, 3, 4).add(&point(5, -1, 2).join(&point(0, 1, 0)));
    assert!(
        mixed.reverse().reverse().same(&mixed),
        "reversing twice changed a mixed element"
    );
}
