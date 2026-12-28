//! The algebra surface: one trait per operation, implemented only on the pairs where it is defined.
//!
//! The table at the bottom ([`ALGEBRAS`], [`OPS`]) is the declaration a renderer reads; the trait impls
//! are what the compiler enforces. `maph algebra --check` runs every `OpSpec`'s witness, so a row with
//! no impl is a compile error and an impl with no row is visible as a missing line in the table.
//!
//! The distinction this module keeps is the one the type system can keep: a quaternion is the even
//! subalgebra of `Cl(3)`; a vector is grade 1. `Quaternion × Quaternion` is a quaternion (composition),
//! while `Quaternion × Vector` is an odd multivector, not a quaternion. The rotation of a vector is the
//! sandwich [`Act`], not a `Mul`; `Quaternion::rotate` is the exact sandwich. The exact [`Rotor<K, N>`]
//! is a **turn** (`K/(2N)`), not a quaternion.

use crate::gl::cyclotomic::{Cyclotomic8Conjugate, Cyclotomic8Phase};
use crate::gl::quaternion::{QuaternionAct, QuaternionMul, QuaternionReverse, qconj, qmul, qrot};
use crate::gl::zeta::{
    ChartCylinder, ChartTorus, ComplexExp, ComplexLog, ComplexMul, ComplexPowr, ComplexSin,
    GammaValue, ZetaBorealisDensity, ZetaChi, ZetaDomainColour, ZetaEmission, ZetaPrime,
    ZetaSeries, ZetaValue,
};
use crate::gl::{V2, V3, V4, atan, cos, exp, log, sin, sqrt};
use crate::structure::pga::Pga;
use crate::structure::quaternion::{Component, Quaternion};
use crate::structure::rotor::Rotor;
use core::ops::Mul;

/// The even product: `Rotor × Rotor -> Rotor`, `Quaternion × Quaternion -> Quaternion`.
pub trait Compose<Rhs> {
    /// The result of the composition.
    type Output;
    /// Compose two operators.
    fn compose(self, rhs: Rhs) -> Self::Output;
}

/// The action: a rotation on a vector, or a matrix on a vector.
pub trait Act<Rhs> {
    /// The acted-on type's result.
    type Output;
    /// Apply the operator to the operand.
    fn act(self, rhs: Rhs) -> Self::Output;
}

/// The full graded geometric product, when a type has one.
pub trait GeometricProduct<Rhs> {
    /// The product's type; for two even elements it is even, for an even and an odd it is odd.
    type Output;
    /// Multiply in the full algebra.
    fn gproduct(self, rhs: Rhs) -> Self::Output;
}

/// The wedge (outer) product.
pub trait Wedge<Rhs> {
    /// The result.
    type Output;
    /// The wedge.
    fn wedge(self, rhs: Rhs) -> Self::Output;
}

/// The inner (dot) product.
pub trait Inner<Rhs> {
    /// The result.
    type Output;
    /// The inner product.
    fn inner(self, rhs: Rhs) -> Self::Output;
}

/// The reverse (conjugate in the even subalgebra).
pub trait Reverse {
    /// The reversed element.
    type Output;
    /// Reverse.
    fn reverse(self) -> Self::Output;
}

/// The Poincaré dual: a blade's complement, signed so that `a ∧ dual(a) = I` on the pseudoscalar.
///
/// `dual` is not the product with the pseudoscalar: in `Cl(3,0,1)` the pseudoscalar is null (`e0² = 0`), so
/// multiplication by `I` kills every blade that contains `e0`. The complement characterises it instead.
pub trait Dual {
    /// The dual's blade.
    type Output;
    /// Take the dual.
    fn dual(self) -> Self::Output;
}

/// The norm. The exact quaternion returns the squared norm; there are no square roots in the exact tower.
pub trait Norm {
    /// The norm (or its square, for an exact type).
    type Output;
    /// The norm.
    fn norm(self) -> Self::Output;
}

/// Normalize, or refuse a non-unit value.
pub trait Normalize {
    /// The unit value.
    type Output;
    /// Normalize.
    fn normalize(self) -> Self::Output;
}

/// The inverse, where it exists.
pub trait Inverse {
    /// The inverse.
    type Output;
    /// Invert.
    fn inverse(self) -> Self::Output;
}

/// The exponential, where a type has one (the complex plane, and eventually the bivector).
pub trait Exp {
    /// The result.
    type Output;
    /// Exponentiate.
    fn exp(self) -> Self::Output;
}

/// The logarithm, where a type has one.
pub trait Log {
    /// The result.
    type Output;
    /// Take the logarithm.
    fn log(self) -> Self::Output;
}

/// An exact turn, with no value: `Rotor<K, N>` is a type, not a number.
pub trait Turn {
    /// `K/(2N)`, reduced.
    fn turn() -> (usize, usize);
    /// `K/N`, reduced: two of these turns.
    fn twice() -> (usize, usize);
}

fn require_unit(quaternion: &Quaternion) {
    assert!(
        quaternion.norm_squared().same_as(&Component::one()),
        "a quaternion rotor must be unit"
    );
}

fn require_unit_v4(q: &V4) {
    assert!(
        (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w - 1.0).abs() < 1.0e-5,
        "a shader rotor must be unit"
    );
}

impl Compose<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn compose(self, rhs: Quaternion) -> Quaternion {
        self.mul(&rhs)
    }
}

impl GeometricProduct<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn gproduct(self, rhs: Quaternion) -> Quaternion {
        self.mul(&rhs)
    }
}

impl Act<Quaternion> for Quaternion {
    type Output = Quaternion;
    fn act(self, rhs: Quaternion) -> Quaternion {
        require_unit(&self);
        self.mul(&rhs).mul(&self.conj())
    }
}

impl Reverse for Quaternion {
    type Output = Quaternion;
    fn reverse(self) -> Quaternion {
        self.conj()
    }
}

impl Norm for Quaternion {
    type Output = Component;
    fn norm(self) -> Component {
        self.norm_squared()
    }
}

impl Normalize for Quaternion {
    type Output = Quaternion;
    fn normalize(self) -> Quaternion {
        require_unit(&self);
        self
    }
}

impl Inverse for Quaternion {
    type Output = Quaternion;
    fn inverse(self) -> Quaternion {
        require_unit(&self);
        self.conj()
    }
}

impl Inner<Quaternion> for Quaternion {
    type Output = Component;
    fn inner(self, rhs: Quaternion) -> Component {
        let terms = [
            self.re().mul(&rhs.re()),
            self.i_part().mul(&rhs.i_part()),
            self.j_part().mul(&rhs.j_part()),
            self.k_part().mul(&rhs.k_part()),
        ];
        let mut total = terms[0];
        let mut index = 1usize;
        while index < terms.len() {
            total = match total.checked_add(&terms[index]) {
                Some(sum) => sum,
                None => panic!("a quaternion inner product overflowed"),
            };
            index += 1;
        }
        total
    }
}

impl<const K: usize, const N: usize> Turn for Rotor<K, N> {
    fn turn() -> (usize, usize) {
        <Rotor<K, N>>::turn()
    }

    fn twice() -> (usize, usize) {
        <Rotor<K, N>>::twice()
    }
}

impl Compose<V2> for V2 {
    type Output = V2;
    fn compose(self, rhs: V2) -> V2 {
        V2 {
            x: self.x * rhs.x - self.y * rhs.y,
            y: self.x * rhs.y + self.y * rhs.x,
        }
    }
}

impl Act<V2> for V2 {
    type Output = V2;
    fn act(self, rhs: V2) -> V2 {
        let norm = sqrt(self.x * self.x + self.y * self.y);
        assert!((norm - 1.0).abs() < 1.0e-5, "a complex rotor must be unit");
        self.compose(rhs)
    }
}

impl Reverse for V2 {
    type Output = V2;
    fn reverse(self) -> V2 {
        V2 {
            x: self.x,
            y: -self.y,
        }
    }
}

impl Norm for V2 {
    type Output = f32;
    fn norm(self) -> f32 {
        sqrt(self.x * self.x + self.y * self.y)
    }
}

impl Normalize for V2 {
    type Output = V2;
    fn normalize(self) -> V2 {
        let norm = self.norm();
        assert!(norm != 0.0, "a zero complex number has no normalisation");
        V2 {
            x: self.x / norm,
            y: self.y / norm,
        }
    }
}

impl Inverse for V2 {
    type Output = V2;
    fn inverse(self) -> V2 {
        let denominator = self.x * self.x + self.y * self.y;
        assert!(denominator != 0.0, "zero has no inverse");
        V2 {
            x: self.x / denominator,
            y: -self.y / denominator,
        }
    }
}

impl Exp for V2 {
    type Output = V2;
    fn exp(self) -> V2 {
        let magnitude = exp(self.x);
        V2 {
            x: magnitude * cos(self.y),
            y: magnitude * sin(self.y),
        }
    }
}

impl Log for V2 {
    type Output = V2;
    fn log(self) -> V2 {
        V2 {
            x: log(sqrt(self.x * self.x + self.y * self.y)),
            y: atan(self.y, self.x),
        }
    }
}

impl Inner<V2> for V2 {
    type Output = f32;
    fn inner(self, rhs: V2) -> f32 {
        self.x * rhs.x + self.y * rhs.y
    }
}

impl Wedge<V2> for V2 {
    type Output = f32;
    fn wedge(self, rhs: V2) -> f32 {
        self.x * rhs.y - self.y * rhs.x
    }
}

impl Compose<V4> for V4 {
    type Output = V4;
    fn compose(self, rhs: V4) -> V4 {
        qmul(self, rhs)
    }
}

impl GeometricProduct<V4> for V4 {
    type Output = V4;
    fn gproduct(self, rhs: V4) -> V4 {
        qmul(self, rhs)
    }
}

impl Act<V3> for V4 {
    type Output = V3;
    fn act(self, rhs: V3) -> V3 {
        require_unit_v4(&self);
        qrot(self, rhs)
    }
}

impl Reverse for V4 {
    type Output = V4;
    fn reverse(self) -> V4 {
        qconj(self)
    }
}

impl Norm for V4 {
    type Output = f32;
    fn norm(self) -> f32 {
        sqrt(self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w)
    }
}

impl Normalize for V4 {
    type Output = V4;
    fn normalize(self) -> V4 {
        let norm = self.norm();
        assert!(norm != 0.0, "a zero quaternion has no normalisation");
        V4 {
            x: self.x / norm,
            y: self.y / norm,
            z: self.z / norm,
            w: self.w / norm,
        }
    }
}

impl Inverse for V4 {
    type Output = V4;
    fn inverse(self) -> V4 {
        let denominator = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;
        assert!(denominator != 0.0, "zero has no inverse");
        let conjugate = qconj(self);
        V4 {
            x: conjugate.x / denominator,
            y: conjugate.y / denominator,
            z: conjugate.z / denominator,
            w: conjugate.w / denominator,
        }
    }
}

impl Inner<V4> for V4 {
    type Output = f32;
    fn inner(self, rhs: V4) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z + self.w * rhs.w
    }
}

impl Wedge<Pga> for Pga {
    type Output = Pga;
    fn wedge(self, rhs: Pga) -> Pga {
        Pga::wedge(&self, &rhs)
    }
}

impl Inner<Pga> for Pga {
    type Output = Pga;
    fn inner(self, rhs: Pga) -> Pga {
        Pga::inner(&self, &rhs)
    }
}

impl Reverse for Pga {
    type Output = Pga;
    fn reverse(self) -> Pga {
        Pga::reverse(&self)
    }
}

impl Dual for Pga {
    type Output = Pga;
    fn dual(self) -> Pga {
        Pga::dual(&self)
    }
}

/// A rectangular matrix of whole numbers, with the two dimensions in the type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Matrix<const M: usize, const N: usize>(pub [[i64; N]; M]);

impl<const M: usize, const N: usize> Matrix<M, N> {
    /// Build a matrix from its rows.
    pub const fn new(rows: [[i64; N]; M]) -> Self {
        Self(rows)
    }
}

/// A column vector of whole numbers, with its length in the type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vector<const N: usize>(pub [i64; N]);

impl<const N: usize> Vector<N> {
    /// Build a vector from its entries.
    pub const fn new(values: [i64; N]) -> Self {
        Self(values)
    }
}

impl<const M: usize, const N: usize, const P: usize> Mul<Matrix<N, P>> for Matrix<M, N> {
    type Output = Matrix<M, P>;

    fn mul(self, rhs: Matrix<N, P>) -> Matrix<M, P> {
        let mut out = [[0i64; P]; M];
        let mut row = 0usize;
        while row < M {
            let mut column = 0usize;
            while column < P {
                let mut sum = 0i64;
                let mut inner = 0usize;
                while inner < N {
                    sum += self.0[row][inner] * rhs.0[inner][column];
                    inner += 1;
                }
                out[row][column] = sum;
                column += 1;
            }
            row += 1;
        }
        Matrix(out)
    }
}

impl<const M: usize, const N: usize> Mul<Vector<N>> for Matrix<M, N> {
    type Output = Vector<M>;

    fn mul(self, rhs: Vector<N>) -> Vector<M> {
        let mut out = [0i64; M];
        let mut row = 0usize;
        while row < M {
            let mut sum = 0i64;
            let mut inner = 0usize;
            while inner < N {
                sum += self.0[row][inner] * rhs.0[inner];
                inner += 1;
            }
            out[row] = sum;
            row += 1;
        }
        Vector(out)
    }
}

impl<const M: usize, const N: usize> Mul<i64> for Matrix<M, N> {
    type Output = Matrix<M, N>;

    fn mul(self, rhs: i64) -> Matrix<M, N> {
        let mut out = self;
        let mut row = 0usize;
        while row < M {
            let mut column = 0usize;
            while column < N {
                out.0[row][column] *= rhs;
                column += 1;
            }
            row += 1;
        }
        out
    }
}

/// One algebra row: what it is, and which representations the backends have for it.
pub struct AlgebraSpec {
    /// The algebra's name.
    pub name: &'static str,
    /// A fixed dimension, when there is one.
    pub dimension: Option<usize>,
    /// The representations, exact and shader.
    pub representations: &'static [&'static str],
}

/// One declared operation.
#[derive(Debug)]
pub struct OpSpec {
    /// The algebra it belongs to.
    pub algebra: &'static str,
    /// The operation.
    pub name: &'static str,
    /// The input types.
    pub inputs: &'static [&'static str],
    /// The result type.
    pub output: &'static str,
    /// A compile-time check that the trait pair exists.
    ///
    /// The target spellings are not columns here; [`targets_of`] resolves this row (by signature) to its marker
    /// rows.
    pub witness: fn(),
}

/// The algebras the core knows about. A new one is a row, not a new enum variant in a backend.
pub const ALGEBRAS: &[AlgebraSpec] = &[
    AlgebraSpec {
        name: "Real",
        dimension: Some(1),
        representations: &["f32", "i64"],
    },
    AlgebraSpec {
        name: "Complex2",
        dimension: Some(2),
        representations: &["Complex", "V2"],
    },
    AlgebraSpec {
        name: "Quaternion",
        dimension: Some(3),
        representations: &["Quaternion", "V4"],
    },
    AlgebraSpec {
        name: "Rotor",
        dimension: None,
        representations: &["Rotor<K, N>", "Turn<K, N>", "V4"],
    },
    AlgebraSpec {
        name: "Rotation",
        dimension: None,
        representations: &[
            "Rotation<D>",
            "Rotor<D>",
            "Quaternion",
            "Complex",
            "Matrix<D, D>",
        ],
    },
    AlgebraSpec {
        name: "Matrix",
        dimension: None,
        representations: &["Matrix<M, N>", "Vector<N>", "M2/M3"],
    },
    AlgebraSpec {
        name: "Series",
        dimension: None,
        representations: &["[i64; N]", "array"],
    },
    AlgebraSpec {
        name: "PGA3",
        dimension: Some(4),
        representations: &["Pga"],
    },
    AlgebraSpec {
        name: "Pow2Mask",
        dimension: None,
        representations: &["Pow2Mask<W>", "u64[] (WORDS, HOLO)"],
    },
    AlgebraSpec {
        name: "Vec3",
        dimension: Some(3),
        representations: &["V3", "vec3", "vec3<f32>", "NodeSocketVector"],
    },
    AlgebraSpec {
        name: "Chart",
        dimension: None,
        representations: &["R^3 -> C (cylinder, torus)"],
    },
    AlgebraSpec {
        name: "Zeta",
        dimension: None,
        representations: &["domain_colour", "emission", "borealis_density"],
    },
    AlgebraSpec {
        name: "Cyclotomic8",
        dimension: Some(4),
        representations: &["Elem<Root<8>>", "V4"],
    },
];

fn v2_compose() {
    let _ = V2 { x: 1.0, y: 0.0 }.compose(V2 { x: 0.0, y: 1.0 });
}

fn v2_act() {
    let _ = V2 { x: 1.0, y: 0.0 }.act(V2 { x: 0.0, y: 1.0 });
}

fn v2_reverse() {
    let _ = V2 { x: 1.0, y: 2.0 }.reverse();
}

fn v2_norm() {
    let _: f32 = V2 { x: 1.0, y: 2.0 }.norm();
}

fn v2_normalize() {
    let _ = V2 { x: 1.0, y: 2.0 }.normalize();
}

fn v2_inverse() {
    let _ = V2 { x: 1.0, y: 2.0 }.inverse();
}

fn v2_exp() {
    let _ = V2 { x: 0.0, y: 0.0 }.exp();
}

fn v2_log() {
    let _ = V2 { x: 1.0, y: 0.0 }.log();
}

fn v2_inner() {
    let _: f32 = V2 { x: 1.0, y: 0.0 }.inner(V2 { x: 0.0, y: 1.0 });
}

fn v2_wedge() {
    let _: f32 = V2 { x: 1.0, y: 0.0 }.wedge(V2 { x: 0.0, y: 1.0 });
}

fn complex_sin() {
    let _ = crate::gl::zeta::csin(V2 { x: 0.0, y: 0.0 });
}

fn complex_powr() {
    let _ = crate::gl::zeta::cpowr(2.0, V2 { x: 0.0, y: 0.0 });
}

fn gamma_value() {
    let _ = crate::gl::zeta::cgamma(V2 { x: 2.0, y: 0.0 });
}

fn zeta_series_value() {
    let _ = crate::gl::zeta::zeta_series(V2 { x: 2.0, y: 0.0 });
}

fn zeta_chi_value() {
    let _ = crate::gl::zeta::chi(V2 { x: 2.0, y: 0.0 });
}

fn zeta_value() {
    let _ = crate::gl::zeta::zeta(V2 { x: 2.0, y: 0.0 });
}

fn zeta_prime_value() {
    let _ = crate::gl::zeta::zeta_prime(V2 { x: 2.0, y: 0.0 });
}

fn quaternion_compose() {
    let _ = Quaternion::one().compose(Quaternion::one());
    let _ = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .compose(V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    });
}

fn quaternion_act() {
    let _ = Quaternion::one().act(Quaternion::i());
    let _ = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .act(V3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
}

fn quaternion_reverse() {
    let _ = Quaternion::one().reverse();
    let _ = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .reverse();
}

fn quaternion_norm() {
    let _: Component = Quaternion::one().norm();
    let _: f32 = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .norm();
}

fn quaternion_normalize() {
    let _ = Quaternion::one().normalize();
    let _ = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .normalize();
}

fn quaternion_inverse() {
    let _ = Quaternion::one().inverse();
    let _ = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .inverse();
}

fn quaternion_gproduct() {
    let _ = Quaternion::one().gproduct(Quaternion::one());
    let _ = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .gproduct(V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    });
}

fn quaternion_inner() {
    let _: Component = Quaternion::one().inner(Quaternion::one());
    let _: f32 = V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    }
    .inner(V4 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    });
}

fn rotor_turn() {
    let _ = <Rotor<1, 2> as Turn>::turn();
    let _ = <Rotor<1, 2> as Turn>::twice();
}

fn matrix_mul() {
    let left = Matrix::<2, 3>::new([[1, 2, 3], [4, 5, 6]]);
    let right = Matrix::<3, 2>::new([[7, 8], [9, 10], [11, 12]]);
    let _ = left * right;
}

fn matrix_vector() {
    let left = Matrix::<2, 3>::new([[1, 2, 3], [4, 5, 6]]);
    let vector = Vector::<3>::new([1, 2, 3]);
    let _ = left * vector;
}

fn cyclotomic8_phase() {
    use crate::gauss::{Elem, Root};
    let x = Elem::<Root<8>>::root(1);
    let squared = x.multiply(&x);
    assert_eq!(squared.coefficient(2), 1, "zeta * zeta = zeta^2");
}

fn cyclotomic8_conjugate() {
    use crate::gauss::{Elem, Root};
    let x = Elem::<Root<8>>::root(1);
    let conjugated = x.galois(7);
    assert_eq!(conjugated.coefficient(3), -1, "conj(zeta_8) = -zeta_8^3");
}

fn matrix_scale() {
    let left = Matrix::<2, 3>::new([[1, 2, 3], [4, 5, 6]]);
    let _ = left * 2i64;
}

fn pga_wedge_plane_plane() {
    let line = Wedge::wedge(
        crate::structure::pga::plane(1, 0, 0, 0),
        crate::structure::pga::plane(0, 1, 0, 0),
    );
    assert!(line.is_grade(2), "a plane wedge a plane is not a line");
}

fn pga_wedge_line_plane() {
    let line = crate::structure::pga::point(0, 0, 0).join(&crate::structure::pga::point(1, 2, 3));
    let hit = Wedge::wedge(line, crate::structure::pga::plane(0, 0, 1, 0));
    assert!(hit.is_grade(3), "a line wedge a plane is not a point");
}

fn pga_wedge_plane_point() {
    let side = Wedge::wedge(
        crate::structure::pga::plane(1, 2, 3, 4),
        crate::structure::pga::point(1, 0, 1),
    );
    assert_eq!(
        side.coefficient(crate::structure::pga::Blade::PSEUDOSCALAR),
        8,
        "the side is not the plane's equation read at the point"
    );
}

fn pga_dual_point() {
    let plane = <Pga as Dual>::dual(crate::structure::pga::point(1, 2, 3));
    assert!(plane.is_grade(1), "the dual of a point is not a plane");
}

fn pga_dual_plane() {
    let point = <Pga as Dual>::dual(crate::structure::pga::plane(1, 2, 3, 4));
    assert!(point.is_grade(3), "the dual of a plane is not a point");
}

fn pga_reverse_line() {
    let line = crate::structure::pga::point(0, 0, 0).join(&crate::structure::pga::point(0, 0, 1));
    let reversed = <Pga as Reverse>::reverse(line);
    assert!(
        reversed.same(&line.scale(-1)),
        "the reverse of a line is not minus the line"
    );
}

fn pga_inner_planes() {
    let dot = Inner::inner(
        crate::structure::pga::plane(1, 2, 3, 0),
        crate::structure::pga::plane(1, 1, 1, 5),
    );
    assert!(
        dot.is_grade(0),
        "the inner product of two planes is not a scalar"
    );
    assert_eq!(
        dot.scalar_part(),
        6,
        "the inner product is not the normals' dot"
    );
}

fn pga_plane_constructor() {
    let wall = crate::structure::pga::plane(1, 2, 3, 4);
    assert!(wall.is_grade(1), "a plane is not a 1-vector");
    assert_eq!(wall.coefficient(crate::structure::pga::Blade::E1), 1);
    assert_eq!(wall.coefficient(crate::structure::pga::Blade::E0), 4);
}

fn pga_point_constructor() {
    let at = crate::structure::pga::homogeneous(1, 2, 3, 1);
    assert!(at.is_grade(3), "a point is not a 3-vector");
    assert!(at.proportional(&crate::structure::pga::point(1, 2, 3)));
}

fn pga_dual_line() {
    let line = crate::structure::pga::point(0, 0, 0).join(&crate::structure::pga::point(1, 2, 3));
    let dual = <Pga as Dual>::dual(line);
    assert!(dual.is_grade(2), "the dual of a line is not a line");
}

fn pow2_mask_coprime_holo() {
    let mask = crate::structure::pow2_mask::Pow2Mask::<4>::bit(3)
        .union(&crate::structure::pow2_mask::Pow2Mask::<4>::bit(71));
    let cpu = mask.coprime_holo(144);
    let gpu = crate::number::limbs::gale_coprime_holo::<4>(&mask.w, 0, 144);
    assert_eq!(
        cpu, gpu,
        "gale_coprime_holo disagrees with Pow2Mask::coprime_holo"
    );
}

fn pow2_mask_union_pop() {
    let p = crate::structure::pow2_mask::Pow2Mask::<4>::bit(5)
        .union(&crate::structure::pow2_mask::Pow2Mask::<4>::bit(100))
        .with_coprime_holo(144);
    let q = crate::structure::pow2_mask::Pow2Mask::<4>::bit(100)
        .union(&crate::structure::pow2_mask::Pow2Mask::<4>::bit(140))
        .with_coprime_holo(144);
    let mut flat = [0u64; 8];
    let mut i = 0usize;
    while i < 4 {
        flat[i] = p.w[i];
        flat[4 + i] = q.w[i];
        i += 1;
    }
    assert_eq!(
        crate::number::limbs::gale_union_pop::<4, 1>(&flat, 0, 1),
        p.union_popcount(&q, true)
    );
    // HOLO=0 counts all WORDS (including any bits in the top word), matching `popcount_real(false)`
    assert_eq!(
        crate::number::limbs::gale_union_pop::<4, 0>(&flat, 0, 1),
        p.union_popcount(&q, false)
    );
}

fn pow2_mask_gale_adjacent() {
    let p_raw = crate::structure::pow2_mask::Pow2Mask::<4>::bit(1);
    let q_raw = crate::structure::pow2_mask::Pow2Mask::<4>::bit(2);
    let r_raw = p_raw.union(&q_raw);
    let p_holo = p_raw.with_coprime_holo(144);
    let q_holo = q_raw.with_coprime_holo(144);
    let r_holo = r_raw.with_coprime_holo(144);
    let mut flat_raw = [0u64; 12];
    let mut flat_holo = [0u64; 12];
    let mut i = 0usize;
    while i < 4 {
        flat_raw[i] = p_raw.w[i];
        flat_raw[4 + i] = q_raw.w[i];
        flat_raw[8 + i] = r_raw.w[i];
        flat_holo[i] = p_holo.w[i];
        flat_holo[4 + i] = q_holo.w[i];
        flat_holo[8 + i] = r_holo.w[i];
        i += 1;
    }
    // With witness r present: not adjacent (both HOLO=1 and HOLO=0)
    assert_eq!(
        crate::number::limbs::gale_adjacent_pair::<4, 1>(&flat_holo, 3, 0, 1, 3),
        0
    );
    assert_eq!(
        crate::number::limbs::gale_adjacent_pair::<4, 0>(&flat_raw, 3, 0, 1, 3),
        0
    );
    // Without witness r: adjacent (both HOLO=1 and HOLO=0)
    assert_eq!(
        crate::number::limbs::gale_adjacent_pair::<4, 1>(&flat_holo, 2, 0, 1, 3),
        1
    );
    assert_eq!(
        crate::number::limbs::gale_adjacent_pair::<4, 0>(&flat_raw, 2, 0, 1, 3),
        1
    );
}

fn real_add() {
    let (a, b) = (
        core::hint::black_box(1.5f32),
        core::hint::black_box(2.25f32),
    );
    assert!(((a + b) - 3.75f32).abs() < 1e-6);
}

fn real_sub() {
    let (a, b) = (
        core::hint::black_box(3.5f32),
        core::hint::black_box(1.25f32),
    );
    assert!(((a - b) - 2.25f32).abs() < 1e-6);
}

fn real_mul() {
    let (a, b) = (core::hint::black_box(2.5f32), core::hint::black_box(3.0f32));
    assert!(((a * b) - 7.5f32).abs() < 1e-6);
}

fn real_abs() {
    assert_eq!(crate::gl::abs(-4.0), 4.0);
}

fn real_exp() {
    assert!((exp(0.0) - 1.0).abs() < 1e-6);
}

fn real_log() {
    assert!(log(1.0).abs() < 1e-6);
}

fn vec3_combine() {
    let v = crate::gl::vec3(1.0, 2.0, 3.0);
    assert_eq!(v.z, 3.0);
}

fn vec3_x() {
    assert_eq!(
        V3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
        .x,
        1.0
    );
}

fn vec3_y() {
    assert_eq!(
        V3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
        .y,
        2.0
    );
}

fn vec3_z() {
    assert_eq!(
        V3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
        .z,
        3.0
    );
}

fn vec3_scale() {
    let v = V3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    } * 2.0;
    assert_eq!(v.y, 4.0);
}

fn vec3_add() {
    let v = V3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    } + V3 {
        x: 4.0,
        y: 5.0,
        z: 6.0,
    };
    assert_eq!(v.z, 9.0);
}

fn chart_cylinder_witness() {
    let s = crate::gl::zeta::chart_cylinder(
        V3 {
            x: 1.0,
            y: 0.0,
            z: 14.0,
        },
        1.0,
        1.0,
    );
    assert!((s.x - 0.5).abs() < 1e-5);
    assert!((s.y - 14.0).abs() < 1e-5);
}

fn chart_torus_witness() {
    let s = crate::gl::zeta::chart_torus(
        V3 {
            x: 2.55,
            y: 0.0,
            z: 0.0,
        },
        2.0,
        4.0,
    );
    assert!((s.x - 0.5).abs() < 1e-5);
    assert!(s.y.abs() < 1e-5);
}

fn zeta_domain_colour_witness() {
    let c = crate::gl::zeta::domain_colour(V2 { x: 2.0, y: 0.0 }, 0.0);
    assert!(c.x.is_finite() && c.y.is_finite() && c.z.is_finite());
}

fn zeta_emission_witness() {
    assert!((crate::gl::zeta::emission(0.0, 0.1) - 1.0).abs() < 1e-6);
}

fn zeta_borealis_density_witness() {
    let d0 = crate::gl::zeta::borealis_density(0.0);
    let d1 = crate::gl::zeta::borealis_density(1.0);
    assert!(d0 > 1.0 && d1 < 0.01);
}

/// The target rows an operation marker carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationTargets {
    /// The GLSL spelling.
    pub glsl: Option<&'static str>,
    /// The WGSL spelling.
    pub wgsl: Option<&'static str>,
    /// The CUDA spelling: `None` until a marker carries a `#[cuda]` row, or until a row says so by hand.
    pub cuda: Option<&'static str>,
    /// The MSL spelling: `None` until a marker carries a `#[metal]` row, or until a row says so by hand.
    pub metal: Option<&'static str>,
    /// The Blender node or group.
    pub blender: Option<crate::ir::BlenderNode>,
}

impl OperationTargets {
    /// Collect the rows a marker implements.
    pub const fn of<O>() -> Self
    where
        O: crate::ir::Operation
            + crate::ir::ToShaderNode
            + crate::ir::ToWgslNode
            + crate::ir::ToCudaNode
            + crate::ir::ToMetalNode
            + crate::ir::ToBlenderNode,
    {
        // the spelling is the emitted function's name, which is what the call text and the definitions walk
        // both resolve by; a row's `name` is its node name and may differ (gamma is emitted as `cgamma`)
        Self {
            glsl: Some(<O as crate::ir::ToShaderNode>::NODE.root.name),
            wgsl: Some(<O as crate::ir::ToWgslNode>::NODE.root.name),
            cuda: Some(<O as crate::ir::ToCudaNode>::NODE.root.name),
            metal: Some(<O as crate::ir::ToMetalNode>::NODE.root.name),
            blender: Some(<O as crate::ir::ToBlenderNode>::NODE),
        }
    }

    /// Compute-only target spellings (CUDA + Metal), with no graphics (`glsl`/`wgsl`/`blender`) spelling.
    pub const fn compute(cuda: &'static str, metal: &'static str) -> Self {
        Self {
            glsl: None,
            wgsl: None,
            cuda: Some(cuda),
            metal: Some(metal),
            blender: None,
        }
    }

    /// A spelling that is not backed by a generated shader row: a built-in, a matrix form, or a missing target.
    pub const fn spelling(
        glsl: Option<&'static str>,
        wgsl: Option<&'static str>,
        blender: Option<crate::ir::BlenderNode>,
    ) -> Self {
        Self {
            glsl,
            wgsl,
            cuda: None,
            metal: None,
            blender,
        }
    }

    /// The same row with a CUDA spelling filled in by hand (a built-in name, or a shared helper).
    pub const fn with_cuda(mut self, cuda: Option<&'static str>) -> Self {
        self.cuda = cuda;
        self
    }

    /// The same row with an MSL spelling filled in by hand.
    pub const fn with_metal(mut self, metal: Option<&'static str>) -> Self {
        self.metal = metal;
        self
    }

    /// The Blender idname or group name, if the target has one.
    pub const fn blender_name(&self) -> Option<&'static str> {
        match self.blender {
            Some(crate::ir::BlenderNode::Native(idname)) => Some(idname),
            Some(crate::ir::BlenderNode::NativeOp { idname, .. }) => Some(idname),
            Some(crate::ir::BlenderNode::Group(group)) => Some(group),
            None => None,
        }
    }

    /// The Blender `.operation` enum setting when this operation maps to a mode-switched native node
    /// (`ShaderNodeMath` / `ShaderNodeVectorMath`).
    pub const fn blender_operation(&self) -> Option<&'static str> {
        match self.blender {
            Some(crate::ir::BlenderNode::NativeOp { operation, .. }) => Some(operation),
            _ => None,
        }
    }
}

/// Compare two strings during const evaluation. `match` on `str` is not const, so the target table expands its
/// literal keys into these comparisons.
const fn same(left: &str, right: &str) -> bool {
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

/// A const-compatible spelling of `match (algebra, name)` with string-literal keys.
macro_rules! target_match {
    ($algebra:expr, $name:expr, { $(($a:literal, $n:literal) => $value:expr,)* _ => $fallback:expr $(,)? }) => {{
        $(
            if same($algebra, $a) && same($name, $n) {
                return $value;
            }
        )*
        $fallback
    }};
}

/// Resolve an operation key to its marker rows.
///
/// This is the single spelling table now: the `OpSpec` row names the operation and its types, and this function names
/// what the backends know how to write for it. An operation with no entry is a missing row, not an empty fallback.
pub const fn operation_targets(algebra: &str, name: &str) -> Option<OperationTargets> {
    target_match!(algebra, name, {
        ("Graph", "var") => Some(OperationTargets::spelling(None, None, None)),
        ("Graph", "zero") => Some(OperationTargets::spelling(None, None, None)),
        ("Graph", "one") => Some(OperationTargets::spelling(None, None, None)),
        ("Graph", "add") => Some(
            OperationTargets::spelling(Some("+"), Some("+"), None)
                .with_cuda(Some("+"))
                .with_metal(Some("+")),
        ),
        ("Graph", "mul") => Some(
            OperationTargets::spelling(Some("*"), Some("*"), None)
                .with_cuda(Some("*"))
                .with_metal(Some("*")),
        ),
        ("Graph", "neg") => Some(
            OperationTargets::spelling(Some("-"), Some("-"), None)
                .with_cuda(Some("-"))
                .with_metal(Some("-")),
        ),
        ("Cyclotomic8", "phase") => Some(OperationTargets::of::<Cyclotomic8Phase>()),
        ("Cyclotomic8", "conjugate") => Some(OperationTargets::of::<Cyclotomic8Conjugate>()),
        ("Complex2", "compose") => Some(OperationTargets::of::<ComplexMul>()),
        ("Complex2", "act") => Some(OperationTargets::spelling(
            Some("cmul"),
            Some("cmul"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath/Group"))
        )
        .with_cuda(Some("cmul"))
        .with_metal(Some("cmul"))),
        ("Complex2", "reverse") => Some(OperationTargets::spelling(
            Some("cdiv"),
            Some("cdiv"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath"))
        )
        .with_cuda(Some("cdiv"))
        .with_metal(Some("cdiv"))),
        ("Complex2", "norm") => Some(OperationTargets::spelling(
            Some("length"),
            Some("length"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath"))
        )
        .with_cuda(Some("length"))
        .with_metal(Some("length"))),
        ("Complex2", "normalize") => Some(OperationTargets::spelling(
            Some("normalize"),
            Some("normalize"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath"))
        )
        .with_cuda(Some("normalize"))
        .with_metal(Some("normalize"))),
        ("Complex2", "inverse") => Some(OperationTargets::spelling(
            Some("cdiv"),
            Some("cdiv"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath/Group"))
        )
        .with_cuda(Some("cdiv"))
        .with_metal(Some("cdiv"))),
        ("Complex2", "exp") => Some(OperationTargets::of::<ComplexExp>()),
        ("Complex2", "log") => Some(OperationTargets::of::<ComplexLog>()),
        ("Complex2", "sin") => Some(OperationTargets::of::<ComplexSin>()),
        ("Complex2", "powr") => Some(OperationTargets::of::<ComplexPowr>()),
        ("Complex2", "gamma") => Some(OperationTargets::of::<GammaValue>()),
        ("Complex2", "zeta_series") => Some(OperationTargets::of::<ZetaSeries>()),
        ("Complex2", "chi") => Some(OperationTargets::of::<ZetaChi>()),
        ("Complex2", "zeta") => Some(OperationTargets::of::<ZetaValue>()),
        ("Complex2", "zeta_prime") => Some(OperationTargets::of::<ZetaPrime>()),
        ("Complex2", "inner") => Some(OperationTargets::spelling(
            Some("dot"),
            Some("dot"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath"))
        )
        .with_cuda(Some("dot"))
        .with_metal(Some("dot"))),
        ("Complex2", "wedge") => Some(OperationTargets::spelling(None, None, None)),
        ("Quaternion", "compose") => Some(OperationTargets::of::<QuaternionMul>()),
        ("Quaternion", "act") => Some(OperationTargets::of::<QuaternionAct>()),
        ("Quaternion", "reverse") => Some(OperationTargets::of::<QuaternionReverse>()),
        ("Quaternion", "norm") => Some(OperationTargets::spelling(
            Some("length"),
            Some("length"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeMath"))
        )
        .with_cuda(Some("length"))
        .with_metal(Some("length"))),
        ("Quaternion", "normalize") => Some(OperationTargets::spelling(
            Some("normalize"),
            Some("normalize"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath"))
        )
        .with_cuda(Some("normalize"))
        .with_metal(Some("normalize"))),
        ("Quaternion", "inverse") => Some(OperationTargets::spelling(
            Some("qconj"),
            Some("qconj"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeCombineXYZ/Group"))
        )
        .with_cuda(Some("qconj"))
        .with_metal(Some("qconj"))),
        ("Quaternion", "gproduct") => Some(OperationTargets::spelling(
            Some("qmul"),
            Some("qmul"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeCombineXYZ/Group"))
        )
        .with_cuda(Some("qmul"))
        .with_metal(Some("qmul"))),
        ("Quaternion", "inner") => Some(OperationTargets::spelling(
            Some("dot"),
            Some("dot"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath"))
        )
        .with_cuda(Some("dot"))
        .with_metal(Some("dot"))),
        ("Rotor", "turn") => Some(OperationTargets::spelling(
            Some("float"),
            Some("f32"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeMath")),
        )),
        ("Matrix", "mul_matrix") => Some(OperationTargets::spelling(
            Some("matN"),
            Some("matN"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeMatrix")),
        )),
        ("Matrix", "mul_vector") => Some(OperationTargets::spelling(
            Some("matN"),
            Some("matN"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath")),
        )),
        ("Matrix", "scale") => Some(OperationTargets::spelling(
            Some("matN"),
            Some("matN"),
            Some(crate::ir::BlenderNode::Native("ShaderNodeVectorMath")),
        )),
        ("Pow2Mask", "coprime_holo") => Some(OperationTargets::compute(
            "gale_coprime_holo",
            "gale_coprime_holo",
        )),
        ("Pow2Mask", "union_pop") => Some(OperationTargets::compute(
            "gale_union_pop",
            "gale_union_pop",
        )),
        ("Pow2Mask", "gale_adjacent") => Some(OperationTargets::compute(
            "gale_adjacent_pair",
            "gale_adjacent_pair",
        )),
        // Real scalar shader math (lowers to infix/builtins in GLSL/WGSL/CUDA/MSL and native ShaderNodeMath in Blender)
        ("Real", "add") => Some(
            OperationTargets::spelling(
                Some("+"),
                Some("+"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeMath",
                    operation: "ADD",
                }),
            )
            .with_cuda(Some("+"))
            .with_metal(Some("+")),
        ),
        ("Real", "sub") => Some(
            OperationTargets::spelling(
                Some("-"),
                Some("-"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeMath",
                    operation: "SUBTRACT",
                }),
            )
            .with_cuda(Some("-"))
            .with_metal(Some("-")),
        ),
        ("Real", "mul") => Some(
            OperationTargets::spelling(
                Some("*"),
                Some("*"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeMath",
                    operation: "MULTIPLY",
                }),
            )
            .with_cuda(Some("*"))
            .with_metal(Some("*")),
        ),
        ("Real", "abs") => Some(
            OperationTargets::spelling(
                Some("abs"),
                Some("abs"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeMath",
                    operation: "ABSOLUTE",
                }),
            )
            .with_cuda(Some("fabsf"))
            .with_metal(Some("fabs")),
        ),
        ("Real", "exp") => Some(
            OperationTargets::spelling(
                Some("exp"),
                Some("exp"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeMath",
                    operation: "EXPONENT",
                }),
            )
            .with_cuda(Some("expf"))
            .with_metal(Some("exp")),
        ),
        ("Real", "log") => Some(
            OperationTargets::spelling(
                Some("log"),
                Some("log"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeMath",
                    operation: "LOGARITHM",
                }),
            )
            .with_cuda(Some("logf"))
            .with_metal(Some("log")),
        ),
        // Vec3 3D position / color plumbing
        ("Vec3", "combine") => Some(
            OperationTargets::spelling(
                Some("vec3"),
                Some("vec3<f32>"),
                Some(crate::ir::BlenderNode::Native("ShaderNodeCombineXYZ")),
            )
            .with_cuda(Some("make_float3"))
            .with_metal(Some("float3")),
        ),
        ("Vec3", "x") => Some(
            OperationTargets::spelling(
                Some(".x"),
                Some(".x"),
                Some(crate::ir::BlenderNode::Native("ShaderNodeSeparateXYZ")),
            )
            .with_cuda(Some(".x"))
            .with_metal(Some(".x")),
        ),
        ("Vec3", "y") => Some(
            OperationTargets::spelling(
                Some(".y"),
                Some(".y"),
                Some(crate::ir::BlenderNode::Native("ShaderNodeSeparateXYZ")),
            )
            .with_cuda(Some(".y"))
            .with_metal(Some(".y")),
        ),
        ("Vec3", "z") => Some(
            OperationTargets::spelling(
                Some(".z"),
                Some(".z"),
                Some(crate::ir::BlenderNode::Native("ShaderNodeSeparateXYZ")),
            )
            .with_cuda(Some(".z"))
            .with_metal(Some(".z")),
        ),
        ("Vec3", "scale") => Some(
            OperationTargets::spelling(
                Some("*"),
                Some("*"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeVectorMath",
                    operation: "SCALE",
                }),
            )
            .with_cuda(Some("*"))
            .with_metal(Some("*")),
        ),
        ("Vec3", "add") => Some(
            OperationTargets::spelling(
                Some("+"),
                Some("+"),
                Some(crate::ir::BlenderNode::NativeOp {
                    idname: "ShaderNodeVectorMath",
                    operation: "ADD",
                }),
            )
            .with_cuda(Some("+"))
            .with_metal(Some("+")),
        ),
        // Chart wraps (R^3 -> C) and Zeta volumetric transfer functions
        ("Chart", "cylinder") => Some(OperationTargets::of::<ChartCylinder>()),
        ("Chart", "torus") => Some(OperationTargets::of::<ChartTorus>()),
        ("Zeta", "domain_colour") => Some(OperationTargets::of::<ZetaDomainColour>()),
        ("Zeta", "emission") => Some(OperationTargets::of::<ZetaEmission>()),
        ("Zeta", "borealis_density") => Some(OperationTargets::of::<ZetaBorealisDensity>()),
        _ => None,
    })
}

/// Resolve one row to its target spellings **by signature**.
///
/// A graded algebra has several rows with one name — `PGA3/wedge` is the meet of two planes, the meet of a line
/// and a plane, and the side at a point — so the name alone is not a key. This is what every dialect and the
/// table checks read; [`operation_targets`] remains for the algebras where a name is unique.
pub const fn targets_of(operation: &OpSpec) -> Option<OperationTargets> {
    if same(operation.algebra, "PGA3") {
        if same(operation.name, "point") {
            return Some(OperationTargets::of::<crate::gl::projective::PgaPoint>());
        }
        if same(operation.name, "plane") {
            return Some(OperationTargets::of::<crate::gl::projective::PgaPlane>());
        }
        if same(operation.name, "inner") {
            return Some(OperationTargets::of::<crate::gl::projective::PgaInner>());
        }
        if same(operation.name, "wedge") && same(operation.output, "PGA3:ss") {
            return Some(OperationTargets::of::<crate::gl::projective::PgaSide>());
        }
        if same(operation.name, "dual") && same(operation.output, "PGA3:t") {
            return Some(OperationTargets::of::<crate::gl::projective::PgaDualToPoint>());
        }
        if same(operation.name, "dual") && same(operation.output, "PGA3:v") {
            return Some(OperationTargets::of::<crate::gl::projective::PgaDualToPlane>());
        }
        // the rows with no spelling yet (line meets, line dual, reverse) are refused by the emitter as Uncovered
        return Some(OperationTargets::spelling(None, None, None));
    }
    operation_targets(operation.algebra, operation.name)
}

/// Every declared operation. The row is the reader-facing declaration; the witness is the compiler's.
pub const OPS: &[OpSpec] = &[
    OpSpec {
        algebra: "Complex2",
        name: "compose",
        inputs: &["Complex2", "Complex2"],
        output: "Complex2",
        witness: v2_compose,
    },
    OpSpec {
        algebra: "Complex2",
        name: "act",
        inputs: &["Complex2", "Complex2"],
        output: "Complex2",
        witness: v2_act,
    },
    OpSpec {
        algebra: "Complex2",
        name: "reverse",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: v2_reverse,
    },
    OpSpec {
        algebra: "Complex2",
        name: "norm",
        inputs: &["Complex2"],
        output: "Real",
        witness: v2_norm,
    },
    OpSpec {
        algebra: "Complex2",
        name: "normalize",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: v2_normalize,
    },
    OpSpec {
        algebra: "Complex2",
        name: "inverse",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: v2_inverse,
    },
    OpSpec {
        algebra: "Complex2",
        name: "exp",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: v2_exp,
    },
    OpSpec {
        algebra: "Complex2",
        name: "log",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: v2_log,
    },
    OpSpec {
        algebra: "Complex2",
        name: "inner",
        inputs: &["Complex2", "Complex2"],
        output: "Real",
        witness: v2_inner,
    },
    OpSpec {
        algebra: "Complex2",
        name: "wedge",
        inputs: &["Complex2", "Complex2"],
        output: "Real",
        witness: v2_wedge,
    },
    OpSpec {
        algebra: "Complex2",
        name: "sin",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: complex_sin,
    },
    OpSpec {
        algebra: "Complex2",
        name: "powr",
        inputs: &["Real", "Complex2"],
        output: "Complex2",
        witness: complex_powr,
    },
    OpSpec {
        algebra: "Complex2",
        name: "gamma",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: gamma_value,
    },
    OpSpec {
        algebra: "Complex2",
        name: "zeta_series",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: zeta_series_value,
    },
    OpSpec {
        algebra: "Complex2",
        name: "chi",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: zeta_chi_value,
    },
    OpSpec {
        algebra: "Complex2",
        name: "zeta",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: zeta_value,
    },
    OpSpec {
        algebra: "Complex2",
        name: "zeta_prime",
        inputs: &["Complex2"],
        output: "Complex2",
        witness: zeta_prime_value,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "compose",
        inputs: &["Quaternion", "Quaternion"],
        output: "Quaternion",
        witness: quaternion_compose,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "act",
        inputs: &["Quaternion", "Vector3/Quaternion"],
        output: "Vector3/Quaternion",
        witness: quaternion_act,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "reverse",
        inputs: &["Quaternion"],
        output: "Quaternion",
        witness: quaternion_reverse,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "norm",
        inputs: &["Quaternion"],
        output: "Real",
        witness: quaternion_norm,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "normalize",
        inputs: &["Quaternion"],
        output: "Quaternion",
        witness: quaternion_normalize,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "inverse",
        inputs: &["Quaternion"],
        output: "Quaternion",
        witness: quaternion_inverse,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "gproduct",
        inputs: &["Quaternion", "Quaternion"],
        output: "Quaternion",
        witness: quaternion_gproduct,
    },
    OpSpec {
        algebra: "Quaternion",
        name: "inner",
        inputs: &["Quaternion", "Quaternion"],
        output: "Real",
        witness: quaternion_inner,
    },
    OpSpec {
        algebra: "Rotor",
        name: "turn",
        inputs: &[],
        output: "Turn",
        witness: rotor_turn,
    },
    OpSpec {
        algebra: "Matrix",
        name: "mul_matrix",
        inputs: &["Matrix<M, N>", "Matrix<N, P>"],
        output: "Matrix<M, P>",
        witness: matrix_mul,
    },
    OpSpec {
        algebra: "Matrix",
        name: "mul_vector",
        inputs: &["Matrix<M, N>", "Vector<N>"],
        output: "Vector<M>",
        witness: matrix_vector,
    },
    OpSpec {
        algebra: "Matrix",
        name: "scale",
        inputs: &["Matrix<M, N>", "Real"],
        output: "Matrix<M, N>",
        witness: matrix_scale,
    },
    // PGA3: projective geometric algebra in three dimensions. The types are graded blades; `wedge` is both
    // the meet and the side, told apart by its signature.
    OpSpec {
        algebra: "PGA3",
        name: "wedge",
        inputs: &["PGA3:v", "PGA3:v"],
        output: "PGA3:b",
        witness: pga_wedge_plane_plane,
    },
    OpSpec {
        algebra: "PGA3",
        name: "wedge",
        inputs: &["PGA3:b", "PGA3:v"],
        output: "PGA3:t",
        witness: pga_wedge_line_plane,
    },
    OpSpec {
        algebra: "PGA3",
        name: "wedge",
        inputs: &["PGA3:v", "PGA3:t"],
        output: "PGA3:ss",
        witness: pga_wedge_plane_point,
    },
    OpSpec {
        algebra: "PGA3",
        name: "dual",
        inputs: &["PGA3:t"],
        output: "PGA3:v",
        witness: pga_dual_point,
    },
    OpSpec {
        algebra: "PGA3",
        name: "dual",
        inputs: &["PGA3:v"],
        output: "PGA3:t",
        witness: pga_dual_plane,
    },
    OpSpec {
        algebra: "PGA3",
        name: "reverse",
        inputs: &["PGA3:b"],
        output: "PGA3:b",
        witness: pga_reverse_line,
    },
    OpSpec {
        algebra: "PGA3",
        name: "inner",
        inputs: &["PGA3:v", "PGA3:v"],
        output: "PGA3:s",
        witness: pga_inner_planes,
    },
    OpSpec {
        algebra: "PGA3",
        name: "plane",
        inputs: &["PGA3:s", "PGA3:s", "PGA3:s", "PGA3:s"],
        output: "PGA3:v",
        witness: pga_plane_constructor,
    },
    OpSpec {
        algebra: "PGA3",
        name: "point",
        inputs: &["PGA3:s", "PGA3:s", "PGA3:s", "PGA3:s"],
        output: "PGA3:t",
        witness: pga_point_constructor,
    },
    OpSpec {
        algebra: "PGA3",
        name: "dual",
        inputs: &["PGA3:b"],
        output: "PGA3:b",
        witness: pga_dual_line,
    },
<<<<<<< HEAD
    OpSpec {
        algebra: "Pow2Mask",
        name: "coprime_holo",
        inputs: &["MaskBuf", "Usize", "Usize"],
        output: "U64",
        witness: pow2_mask_coprime_holo,
    },
    OpSpec {
        algebra: "Pow2Mask",
        name: "union_pop",
        inputs: &["MaskBuf", "Usize", "Usize"],
        output: "U32",
        witness: pow2_mask_union_pop,
    },
    OpSpec {
        algebra: "Pow2Mask",
        name: "gale_adjacent",
        inputs: &["MaskBuf", "Usize", "Usize", "Usize", "U32"],
        output: "I32",
        witness: pow2_mask_gale_adjacent,
    },
    OpSpec {
        algebra: "Real",
        name: "add",
        inputs: &["Real", "Real"],
        output: "Real",
        witness: real_add,
    },
    OpSpec {
        algebra: "Real",
        name: "sub",
        inputs: &["Real", "Real"],
        output: "Real",
        witness: real_sub,
    },
    OpSpec {
        algebra: "Real",
        name: "mul",
        inputs: &["Real", "Real"],
        output: "Real",
        witness: real_mul,
    },
    OpSpec {
        algebra: "Real",
        name: "abs",
        inputs: &["Real"],
        output: "Real",
        witness: real_abs,
    },
    OpSpec {
        algebra: "Real",
        name: "exp",
        inputs: &["Real"],
        output: "Real",
        witness: real_exp,
    },
    OpSpec {
        algebra: "Real",
        name: "log",
        inputs: &["Real"],
        output: "Real",
        witness: real_log,
    },
    OpSpec {
        algebra: "Vec3",
        name: "combine",
        inputs: &["Real", "Real", "Real"],
        output: "Vec3",
        witness: vec3_combine,
    },
    OpSpec {
        algebra: "Vec3",
        name: "x",
        inputs: &["Vec3"],
        output: "Real",
        witness: vec3_x,
    },
    OpSpec {
        algebra: "Vec3",
        name: "y",
        inputs: &["Vec3"],
        output: "Real",
        witness: vec3_y,
    },
    OpSpec {
        algebra: "Vec3",
        name: "z",
        inputs: &["Vec3"],
        output: "Real",
        witness: vec3_z,
    },
    OpSpec {
        algebra: "Vec3",
        name: "scale",
        inputs: &["Vec3", "Real"],
        output: "Vec3",
        witness: vec3_scale,
    },
    OpSpec {
        algebra: "Vec3",
        name: "add",
        inputs: &["Vec3", "Vec3"],
        output: "Vec3",
        witness: vec3_add,
    },
    OpSpec {
        algebra: "Chart",
        name: "cylinder",
        inputs: &["Vec3", "Real", "Real"],
        output: "Complex2",
        witness: chart_cylinder_witness,
    },
    OpSpec {
        algebra: "Chart",
        name: "torus",
        inputs: &["Vec3", "Real", "Real"],
        output: "Complex2",
        witness: chart_torus_witness,
    },
    OpSpec {
        algebra: "Zeta",
        name: "domain_colour",
        inputs: &["Complex2", "Real"],
        output: "Vec3",
        witness: zeta_domain_colour_witness,
    },
    OpSpec {
        algebra: "Zeta",
        name: "emission",
        inputs: &["Real", "Real"],
        output: "Real",
        witness: zeta_emission_witness,
    },
    OpSpec {
        algebra: "Zeta",
        name: "borealis_density",
        inputs: &["Real"],
        output: "Real",
        witness: zeta_borealis_density_witness,
    },
    // Q(zeta_8): four coordinates in the basis 1, z, z^2, z^3. `phase` is multiplication by zeta_8 --
    // the Clifford+T ring's move, and the first lowering carrier that is not `f32`.
    OpSpec {
        algebra: "Cyclotomic8",
        name: "phase",
        inputs: &["Cyclotomic8"],
        output: "Cyclotomic8",
        witness: cyclotomic8_phase,
    },
    OpSpec {
        algebra: "Cyclotomic8",
        name: "conjugate",
        inputs: &["Cyclotomic8"],
        output: "Cyclotomic8",
        witness: cyclotomic8_conjugate,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_op_has_a_witness() {
        for operation in OPS {
            (operation.witness)();
        }
        assert!(!OPS.is_empty());
        assert!(!ALGEBRAS.is_empty());
    }

    #[test]
    fn every_op_has_a_target_row() {
        for operation in OPS {
            assert!(
                targets_of(operation).is_some(),
                "`{}/{}` has no target row",
                operation.algebra,
                operation.name
            );
        }
    }

    #[test]
    fn quaternion_composition_is_the_even_product() {
        assert_eq!(Quaternion::i().compose(Quaternion::j()), Quaternion::k());
        assert_eq!(Quaternion::i().gproduct(Quaternion::j()), Quaternion::k());
    }

    #[test]
    fn a_unit_quaternion_rotates_a_pure_point() {
        let rotor = Quaternion::i();
        let rotated = rotor.act(Quaternion::i());
        assert_eq!(rotated, Quaternion::i());
    }

    #[test]
    fn matrix_mul_matches_the_inner_dimension() {
        let left = Matrix::<2, 3>::new([[1, 2, 3], [4, 5, 6]]);
        let right = Matrix::<3, 2>::new([[7, 8], [9, 10], [11, 12]]);
        let product = left * right;
        assert_eq!(product, Matrix::<2, 2>::new([[58, 64], [139, 154]]));
    }

    #[test]
    fn matrix_vector_matches_the_inner_dimension() {
        let left = Matrix::<2, 3>::new([[1, 2, 3], [4, 5, 6]]);
        let vector = Vector::<3>::new([1, 2, 3]);
        assert_eq!(left * vector, Vector::<2>::new([14, 32]));
    }

    #[test]
    fn turn_reduces_the_half_angle() {
        assert_eq!(<Rotor<1, 2> as Turn>::turn(), (1, 4));
        assert_eq!(<Rotor<1, 2> as Turn>::twice(), (1, 2));
    }

    #[test]
    fn a_complex_quarter_turn_acts_on_the_plane() {
        let rotor = V2 { x: 0.0, y: 1.0 };
        let point = V2 { x: 1.0, y: 0.0 };
        let turned = rotor.act(point);
        assert!((turned.x).abs() < 1.0e-6);
        assert!((turned.y - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn a_shader_quaternion_quarter_turn_acts_on_a_vector() {
        let half = core::f32::consts::FRAC_1_SQRT_2;
        let rotor = V4 {
            x: half,
            y: 0.0,
            z: 0.0,
            w: half,
        };
        let point = V3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        let turned = rotor.act(point);
        assert!(turned.x.abs() < 1.0e-5);
        assert!((turned.y - 1.0).abs() < 1.0e-5);
    }
}
