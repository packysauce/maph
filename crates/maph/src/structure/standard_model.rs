//! The Standard Model multiplet table, as representations rather than a list of names.
//!
//! A particle is a **vector in a representation**; the group element is the matrix that acts on it. The table below
//! is therefore a table of representation types, and the matrices that act are the ones this crate already has:
//!
//! - `su3::Monomial` acts on the color **3**, and its [`conjugate`](crate::su3::Monomial::conjugate) acts on the
//!   **3bar**;
//! - `Color` and `Isospin` **own** their generator types, and a particle borrows `ColorGenerators` /
//!   `WeakGenerators` from its representation;
//! - `gauge::Su2` is the weak group, with the doublet as its fundamental and the adjoint as the `W`;
//! - `signed::Directed` carries the sign of the hypercharge in the type, and its [`Negated`] wrapper is the
//!   antiparticle's charge;
//! - [`crate::matrix::Conjugate`] is the same conjugation one level down, on the ring, and `operators::Reverse` /
//!   `operators::Inverse` are the same idea for the geometric algebras.
//!
//! # What the table is not
//!
//! It is not a dynamics. The masses, mixings and Yukawa matrices are not here; the gauge quantum numbers are. That is
//! enough to check the part of the Standard Model that is exact arithmetic: the **anomaly cancellation conditions**.
//! In the left-handed basis a right-handed field is its conjugate, so its hypercharge changes sign; the sums below are
//! over the five Weyl fields of one generation, with the right-handed ones entered as their conjugates.
//!
//! The hypercharge is carried in **sixths**, so every entry is an integer and every anomaly sum is exact. The
//! `U(1)` phase itself is a root of unity, which is what [`crate::symbol::RootOfUnity`] carries; the hypercharge is
//! the exponent, and `Directed` is the sign of that exponent.
//!
//! # The representations add up
//!
//! `3 x 3bar = 8 + 1`, `2 x 2 = 3 + 1`, and `3 x 3 x 3` contains one singlet -- the determinant, which is the
//! baryon. Those are the same statements as `operators::Wedge`, `operators::Inner` and `operators::Norm`, written in
//! dimensions.

use core::marker::PhantomData;

use crate::gauge::Su2;
use crate::matrix::determinant_elem;
use crate::number::signed::Directed;
use crate::ratio::gcd;
use crate::su3::Su3;
use maph_macros::maph;

/// A hypercharge, carried as `6Y` in an integer.
///
/// The sign is part of the type, because the antiparticle's charge is the negation and a negation that has to be
/// computed is a negation that can be forgotten. [`Directed`] is the crate's signed rational; this trait is the
/// Standard Model's view of it, and the `6` is the common denominator the table actually uses.
pub trait Hypercharge {
    /// The charge in sixths: `6Y`.
    const SIXTHS: i64;

    /// The antiparticle's charge: `-Y`.
    type Conjugate: Hypercharge;
}

/// The negation of a hypercharge, as a type.
///
/// This is a wrapper rather than a const-generic expression because `Directed<{ !NEGATIVE }, N, D>` would need
/// `generic_const_exprs`; the wrapper gives the same arithmetic without the nightly feature.
pub struct Negated<Y: Hypercharge>(PhantomData<Y>);

impl<Y: Hypercharge> Hypercharge for Negated<Y> {
    const SIXTHS: i64 = -Y::SIXTHS;
    type Conjugate = Y;
}

impl<const NEGATIVE: bool, const N: usize, const D: usize> Hypercharge
    for Directed<NEGATIVE, N, D>
{
    const SIXTHS: i64 = {
        assert!(D != 0, "a hypercharge needs a denominator");
        assert!(gcd(N, D) == 1, "the hypercharge must be in lowest terms");
        assert!(
            !(NEGATIVE && N == 0),
            "there is one zero, and it is not negative"
        );
        assert!(
            (6 * (N as i64)) % (D as i64) == 0,
            "the hypercharge is not a whole number of sixths"
        );
        let magnitude = 6 * (N as i64) / (D as i64);
        if NEGATIVE {
            -magnitude
        } else {
            magnitude
        }
    };

    type Conjugate = Negated<Self>;
}

/// The generators of a gauge group in a representation.
///
/// The **count** is the dimension of the adjoint, which is the number of gauge bosons. The matrices themselves are
/// the next layer; this marker is what a representation hands to a particle.
pub trait GaugeGenerators {
    /// How many generators the representation has.
    const COUNT: usize;
}

/// The eight Gell-Mann generators of `SU(3)` in the fundamental.
pub struct GellMann;

impl GaugeGenerators for GellMann {
    const COUNT: usize = Su3::GENERATORS;
}

/// The same eight generators in the conjugate fundamental: `-T^a*`.
pub struct ConjugateGellMann;

impl GaugeGenerators for ConjugateGellMann {
    const COUNT: usize = Su3::GENERATORS;
}

/// The eight generators in the adjoint: `(T^a_adj)_{bc} = -i f^{abc}`.
pub struct AdjointGellMann;

impl GaugeGenerators for AdjointGellMann {
    const COUNT: usize = Su3::GENERATORS;
}

/// The three Pauli generators of `SU(2)` in the fundamental.
pub struct Pauli;

impl GaugeGenerators for Pauli {
    const COUNT: usize = Su2::GENERATORS;
}

/// The three generators in the adjoint: `(T^a_adj)_{bc} = -i epsilon^{abc}`.
pub struct AdjointPauli;

impl GaugeGenerators for AdjointPauli {
    const COUNT: usize = Su2::GENERATORS;
}

/// A singlet has no generators.
pub struct NoGenerators;

impl GaugeGenerators for NoGenerators {
    const COUNT: usize = 0;
}

/// A color representation of `SU(3)`.
///
/// The representation **owns** the generator type. A particle names the representation and borrows the generators
/// from it; that is the direction the derivation goes, from the gauge field's structure to the matter's
/// transformation.
pub trait Color {
    /// The complex dimension.
    const DIMENSION: usize;

    /// Twice the Dynkin index: `1` for the fundamental, `6` for the adjoint, `0` for the singlet.
    ///
    /// The factor two keeps the table integral: the fundamental has index `1/2`.
    const INDEX_TIMES_TWO: i64;

    /// The gauge generators this representation uses.
    type Generators: GaugeGenerators;

    /// The conjugate representation.
    type Conjugate: Color;
}

/// The quark: the fundamental **3**.
pub struct Triplet;

impl Color for Triplet {
    const DIMENSION: usize = Su3::FUNDAMENTAL;
    const INDEX_TIMES_TWO: i64 = 1;
    type Generators = GellMann;
    type Conjugate = AntiTriplet;
}

/// The antiquark: the **3bar**.
pub struct AntiTriplet;

impl Color for AntiTriplet {
    const DIMENSION: usize = Su3::CONJUGATE;
    const INDEX_TIMES_TWO: i64 = 1;
    type Generators = ConjugateGellMann;
    type Conjugate = Triplet;
}

/// A color singlet.
pub struct ColorSinglet;

impl Color for ColorSinglet {
    const DIMENSION: usize = Su3::SINGLET;
    const INDEX_TIMES_TWO: i64 = 0;
    type Generators = NoGenerators;
    type Conjugate = ColorSinglet;
}

/// The gluon: the adjoint **8**.
pub struct ColorAdjoint;

impl Color for ColorAdjoint {
    const DIMENSION: usize = Su3::ADJOINT;
    const INDEX_TIMES_TWO: i64 = 6;
    type Generators = AdjointGellMann;
    type Conjugate = ColorAdjoint;
}

/// An isospin representation of `SU(2)`.
pub trait Isospin {
    /// The complex dimension.
    const DIMENSION: usize;

    /// Twice the Dynkin index: `1` for the doublet, `4` for the adjoint, `0` for the singlet.
    const INDEX_TIMES_TWO: i64;

    /// The gauge generators this representation uses.
    type Generators: GaugeGenerators;

    /// The conjugate representation. `SU(2)` is pseudo-real, so the doublet is its own conjugate.
    type Conjugate: Isospin;
}

/// The weak doublet.
pub struct Doublet;

impl Isospin for Doublet {
    const DIMENSION: usize = Su2::FUNDAMENTAL;
    const INDEX_TIMES_TWO: i64 = 1;
    type Generators = Pauli;
    type Conjugate = Doublet;
}

/// A weak singlet.
pub struct IsospinSinglet;

impl Isospin for IsospinSinglet {
    const DIMENSION: usize = Su2::SINGLET;
    const INDEX_TIMES_TWO: i64 = 0;
    type Generators = NoGenerators;
    type Conjugate = IsospinSinglet;
}

/// The `W`: the adjoint **3**.
pub struct IsospinAdjoint;

impl Isospin for IsospinAdjoint {
    const DIMENSION: usize = Su2::ADJOINT;
    const INDEX_TIMES_TWO: i64 = 4;
    type Generators = AdjointPauli;
    type Conjugate = IsospinAdjoint;
}

/// A multiplet: a color representation, an isospin representation, and a hypercharge.
///
/// The dimension is **computed** as the product, and the conjugate is the product of the conjugates. Nothing here
/// is a promise: a `Particle` whose factors do not implement the traits cannot be built.
pub struct Particle<C: Color, I: Isospin, Y: Hypercharge>(PhantomData<(C, I, Y)>);

/// The numbers and the conjugate of a multiplet.
pub trait Multiplet {
    /// The complex dimension.
    const DIMENSION: usize;
    /// The color dimension.
    const COLOR_DIMENSION: usize;
    /// The isospin dimension.
    const ISOSPIN_DIMENSION: usize;
    /// Twice the color Dynkin index.
    const COLOR_INDEX_TIMES_TWO: i64;
    /// Twice the isospin Dynkin index.
    const ISOSPIN_INDEX_TIMES_TWO: i64;
    /// The hypercharge in sixths.
    const SIXTHS: i64;

    /// The color generators this multiplet borrows from its representation.
    type ColorGenerators: GaugeGenerators;
    /// The weak generators this multiplet borrows from its representation.
    type WeakGenerators: GaugeGenerators;

    /// The antiparticle multiplet.
    type Conjugate: Multiplet;
}

impl<C: Color, I: Isospin, Y: Hypercharge> Multiplet for Particle<C, I, Y> {
    const DIMENSION: usize = C::DIMENSION * I::DIMENSION;
    const COLOR_DIMENSION: usize = C::DIMENSION;
    const ISOSPIN_DIMENSION: usize = I::DIMENSION;
    const COLOR_INDEX_TIMES_TWO: i64 = C::INDEX_TIMES_TWO;
    const ISOSPIN_INDEX_TIMES_TWO: i64 = I::INDEX_TIMES_TWO;
    const SIXTHS: i64 = Y::SIXTHS;

    type ColorGenerators = C::Generators;
    type WeakGenerators = I::Generators;

    type Conjugate = Particle<C::Conjugate, I::Conjugate, Y::Conjugate>;
}

// --- one generation ----------------------------------------------------------------------------------------

/// `Q_L`: color **3**, weak **2**, hypercharge `+1/6`.
pub type QuarkDoublet = Particle<Triplet, Doublet, Directed<false, 1, 6>>;
/// `u_R`: color **3**, weak **1**, hypercharge `+2/3`.
pub type UpSinglet = Particle<Triplet, IsospinSinglet, Directed<false, 2, 3>>;
/// `d_R`: color **3**, weak **1**, hypercharge `-1/3`.
pub type DownSinglet = Particle<Triplet, IsospinSinglet, Directed<true, 1, 3>>;
/// `L_L`: color **1**, weak **2**, hypercharge `-1/2`.
pub type LeptonDoublet = Particle<ColorSinglet, Doublet, Directed<true, 1, 2>>;
/// `e_R`: color **1**, weak **1**, hypercharge `-1`.
pub type ElectronSinglet = Particle<ColorSinglet, IsospinSinglet, Directed<true, 1, 1>>;
/// `H`: color **1**, weak **2**, hypercharge `+1/2`. A scalar, so it does not enter the anomaly sums.
pub type Higgs = Particle<ColorSinglet, Doublet, Directed<false, 1, 2>>;

/// The handedness of a Weyl field.
pub trait Hand {
    /// `+1` for left-handed, `-1` for right-handed: the sign a right-handed field picks up when it is written as
    /// its left-handed conjugate.
    const SIGN: i64;

    /// The other hand.
    type Conjugate: Hand;
}

/// Left-handed.
pub struct Left;

impl Hand for Left {
    const SIGN: i64 = 1;
    type Conjugate = Right;
}

/// Right-handed.
pub struct Right;

impl Hand for Right {
    const SIGN: i64 = -1;
    type Conjugate = Left;
}

/// One Weyl field: a multiplet together with its handedness.
pub struct Weyl<P: Multiplet, H: Hand>(PhantomData<(P, H)>);

/// The four anomaly coefficients a generation contributes.
///
/// The units are the ones the table makes natural: hypercharge in sixths, dimensions as integers. Every coefficient
/// must be zero; the factor two in the Dynkin indices has already been cancelled against the `1/2` of the index.
pub struct Contribution {
    /// The `SU(3)^2 U(1)` coefficient.
    pub color: i64,
    /// The `SU(2)^2 U(1)` coefficient.
    pub weak: i64,
    /// The `U(1)^3` coefficient.
    pub cubic: i64,
    /// The `gravitational-U(1)` coefficient.
    pub gravitational: i64,
}

impl Contribution {
    /// The zero contribution.
    pub const fn zero() -> Self {
        Self {
            color: 0,
            weak: 0,
            cubic: 0,
            gravitational: 0,
        }
    }

    /// The contribution of one Weyl field.
    pub const fn of<P: Multiplet, H: Hand>() -> Self {
        let sign = H::SIGN;
        let charge = P::SIXTHS;
        let color = P::COLOR_DIMENSION as i64;
        let isospin = P::ISOSPIN_DIMENSION as i64;
        Self {
            color: sign * charge * P::COLOR_INDEX_TIMES_TWO * isospin,
            weak: sign * charge * P::ISOSPIN_INDEX_TIMES_TWO * color,
            cubic: sign * charge * charge * charge * color * isospin,
            gravitational: sign * charge * color * isospin,
        }
    }

    /// Sum two contributions.
    pub const fn plus(self, other: Self) -> Self {
        Self {
            color: self.color + other.color,
            weak: self.weak + other.weak,
            cubic: self.cubic + other.cubic,
            gravitational: self.gravitational + other.gravitational,
        }
    }
}

/// The five Weyl fields of one generation.
pub type QuarkDoubletLeft = Weyl<QuarkDoublet, Left>;
/// The up quark, right-handed.
pub type UpRight = Weyl<UpSinglet, Right>;
/// The down quark, right-handed.
pub type DownRight = Weyl<DownSinglet, Right>;
/// The lepton doublet, left-handed.
pub type LeptonDoubletLeft = Weyl<LeptonDoublet, Left>;
/// The electron, right-handed.
pub type ElectronRight = Weyl<ElectronSinglet, Right>;

/// One generation's anomaly coefficients.
///
/// ```
/// use maph::standard_model::{one_generation, Contribution, QuarkDoublet, Left};
///
/// let total = one_generation();
/// assert_eq!(total.color, 0);
/// assert_eq!(total.weak, 0);
/// assert_eq!(total.cubic, 0);
/// assert_eq!(total.gravitational, 0);
///
/// // and a single contribution is not zero, so the cancellation is not a table of zeros
/// assert_eq!(Contribution::of::<QuarkDoublet, Left>().color, 2);
/// ```
pub const fn one_generation() -> Contribution {
    let mut total = Contribution::zero();
    total = total.plus(Contribution::of::<QuarkDoublet, Left>());
    total = total.plus(Contribution::of::<UpSinglet, Right>());
    total = total.plus(Contribution::of::<DownSinglet, Right>());
    total = total.plus(Contribution::of::<LeptonDoublet, Left>());
    total = total.plus(Contribution::of::<ElectronSinglet, Right>());
    total
}

// --- the gauge bosons --------------------------------------------------------------------------------------

/// The zero hypercharge.
pub type ZeroHypercharge = Directed<false, 0, 1>;

/// The gluon: color adjoint, weak singlet, zero hypercharge.
pub type Gluon = Particle<ColorAdjoint, IsospinSinglet, ZeroHypercharge>;
/// The `W`: color singlet, weak adjoint, zero hypercharge.
pub type WBoson = Particle<ColorSinglet, IsospinAdjoint, ZeroHypercharge>;
/// The `B`: color singlet, weak singlet, zero hypercharge.
pub type BBoson = Particle<ColorSinglet, IsospinSinglet, ZeroHypercharge>;

// --- the claims ---------------------------------------------------------------------------------------------

/// One generation has the right number of quark components: `3 x 2 = 6`.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_quark_doublet_has_six_components() {
    assert!(
        QuarkDoublet::DIMENSION == 6,
        "the quark doublet is not six-dimensional"
    );
    assert!(
        QuarkDoublet::DIMENSION == Su3::FUNDAMENTAL * Su2::FUNDAMENTAL,
        "the quark doublet dimension is not the product of the two fundamentals"
    );
    assert!(
        LeptonDoublet::DIMENSION == 2,
        "the lepton doublet is not two-dimensional"
    );
}

/// The hypercharges are whole sixths, with the signs the table requires.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_hypercharges_are_whole_sixths() {
    assert!(QuarkDoublet::SIXTHS == 1, "Q_L has the wrong hypercharge");
    assert!(UpSinglet::SIXTHS == 4, "u_R has the wrong hypercharge");
    assert!(DownSinglet::SIXTHS == -2, "d_R has the wrong hypercharge");
    assert!(LeptonDoublet::SIXTHS == -3, "L_L has the wrong hypercharge");
    assert!(
        ElectronSinglet::SIXTHS == -6,
        "e_R has the wrong hypercharge"
    );
    assert!(Higgs::SIXTHS == 3, "the Higgs has the wrong hypercharge");
}

/// The conjugate of the quark doublet is the anti-quark doublet: color **3bar**, hypercharge `-1/6`.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_conjugate_of_the_quark_doublet_is_the_anti_quark_doublet() {
    type AntiQuarkDoublet = <QuarkDoublet as Multiplet>::Conjugate;
    assert!(
        <AntiQuarkDoublet as Multiplet>::COLOR_DIMENSION == Su3::CONJUGATE,
        "the conjugate quark is not in the 3bar"
    );
    assert!(
        <AntiQuarkDoublet as Multiplet>::SIXTHS == -1,
        "the conjugate quark did not lose the sign of its hypercharge"
    );
    assert!(
        <AntiQuarkDoublet as Multiplet>::DIMENSION == QuarkDoublet::DIMENSION,
        "the conjugate changed the dimension"
    );
}

/// `SU(3)^2 U(1)`: the color anomaly cancels, and the individual contributions are not zero.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_color_anomaly_cancels() {
    // a quark doublet contributes 2 and an up singlet -4, so the cancellation is not a table of zeros
    assert!(
        Contribution::of::<QuarkDoublet, Left>().color == 2,
        "the quark doublet did not contribute to the color anomaly"
    );
    assert!(
        Contribution::of::<UpSinglet, Right>().color == -4,
        "the up singlet did not contribute to the color anomaly"
    );
    let total = one_generation();
    assert!(total.color == 0, "the SU(3)^2 U(1) anomaly did not cancel");
}

/// `SU(2)^2 U(1)`: the weak anomaly cancels, and the doublets are the ones doing it.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_weak_anomaly_cancels() {
    assert!(
        Contribution::of::<QuarkDoublet, Left>().weak == 3,
        "the quark doublet did not contribute to the weak anomaly"
    );
    assert!(
        Contribution::of::<LeptonDoublet, Left>().weak == -3,
        "the lepton doublet did not contribute to the weak anomaly"
    );
    let total = one_generation();
    assert!(total.weak == 0, "the SU(2)^2 U(1) anomaly did not cancel");
}

/// `U(1)^3`: the cubic hypercharge anomaly cancels, and the cube is not a linear accident.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_cubic_hypercharge_anomaly_cancels() {
    assert!(
        Contribution::of::<QuarkDoublet, Left>().cubic == 6,
        "the quark doublet's cubic contribution moved"
    );
    assert!(
        Contribution::of::<UpSinglet, Right>().cubic == -192,
        "the up singlet's cubic contribution moved"
    );
    let total = one_generation();
    assert!(total.cubic == 0, "the U(1)^3 anomaly did not cancel");
}

/// `gravitational-U(1)`: the mixed anomaly cancels, and the charges are not all zero.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_gravitational_anomaly_cancels() {
    assert!(
        Contribution::of::<QuarkDoublet, Left>().gravitational == 6,
        "the quark doublet's gravitational contribution moved"
    );
    assert!(
        Contribution::of::<UpSinglet, Right>().gravitational == -12,
        "the up singlet's gravitational contribution moved"
    );
    let total = one_generation();
    assert!(
        total.gravitational == 0,
        "the gravitational-U(1) anomaly did not cancel"
    );
}

/// The gauge bosons are the adjoints: `8 + 3 + 1`.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_gauge_bosons_are_the_adjoints() {
    assert!(
        Gluon::DIMENSION == 8,
        "the gluon is not the adjoint of SU(3)"
    );
    assert!(WBoson::DIMENSION == 3, "the W is not the adjoint of SU(2)");
    assert!(BBoson::DIMENSION == 1, "the B is not a singlet");
    assert!(
        Gluon::DIMENSION == Su3::ADJOINT,
        "the gluon dimension is not Su3::ADJOINT"
    );
    assert!(
        WBoson::DIMENSION == Su2::ADJOINT,
        "the W dimension is not Su2::ADJOINT"
    );
}

/// A particle does not own its gauge structure: it borrows the generators from its representation.
///
/// `QuarkDoublet::ColorGenerators` is `GellMann`, `QuarkDoublet::WeakGenerators` is `Pauli`, and the counts are the
/// group's own `GENERATORS` values -- not a second transcription.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_particle_borrows_its_generators_from_the_representation() {
    type QuarkColor = <QuarkDoublet as Multiplet>::ColorGenerators;
    type QuarkWeak = <QuarkDoublet as Multiplet>::WeakGenerators;
    type LeptonColor = <LeptonDoublet as Multiplet>::ColorGenerators;
    type LeptonWeak = <LeptonDoublet as Multiplet>::WeakGenerators;
    type GluonColor = <Gluon as Multiplet>::ColorGenerators;
    type GluonWeak = <Gluon as Multiplet>::WeakGenerators;

    assert!(
        QuarkColor::COUNT == Su3::GENERATORS,
        "the quark did not borrow the eight color generators"
    );
    assert!(
        QuarkWeak::COUNT == Su2::GENERATORS,
        "the quark doublet did not borrow the three weak generators"
    );
    assert!(
        LeptonColor::COUNT == 0,
        "the lepton doublet borrowed color generators"
    );
    assert!(
        LeptonWeak::COUNT == Su2::GENERATORS,
        "the lepton doublet did not borrow the weak generators"
    );
    assert!(
        GluonColor::COUNT == Su3::GENERATORS,
        "the gluon did not borrow the color generators"
    );
    assert!(
        GluonWeak::COUNT == 0,
        "the gluon borrowed weak generators"
    );

    assert!(
        GellMann::COUNT == Su3::GENERATORS,
        "the Gell-Mann count is not the SU(3) generator count"
    );
    assert!(
        ConjugateGellMann::COUNT == Su3::GENERATORS,
        "the conjugate Gell-Mann count moved"
    );
    assert!(
        AdjointGellMann::COUNT == Su3::GENERATORS,
        "the adjoint Gell-Mann count moved"
    );
    assert!(
        Pauli::COUNT == Su2::GENERATORS,
        "the Pauli count is not the SU(2) generator count"
    );
    assert!(
        AdjointPauli::COUNT == Su2::GENERATORS,
        "the adjoint Pauli count moved"
    );
    assert!(NoGenerators::COUNT == 0, "the singlet grew a generator");
}

/// The representation dimensions add up the way the table says: `3 x 3bar = 8 + 1`.
#[maph(subject = crate::subject::UnitsPhysics)]
fn the_color_representations_add_up() {
    assert!(
        Su3::FUNDAMENTAL * Su3::CONJUGATE == Su3::ADJOINT + Su3::SINGLET,
        "3 x 3bar is not 8 + 1"
    );
    // the same statement for the weak group: 2 x 2 = 3 + 1, which `gauge` checks against the quaternions
    assert!(
        Su2::FUNDAMENTAL * Su2::FUNDAMENTAL == Su2::ADJOINT + Su2::SINGLET,
        "2 x 2 is not 3 + 1"
    );
}

/// Build a matrix whose columns are three triplet states.
const fn matrix_from_columns(
    columns: [[crate::gauss::Elem<crate::gauss::Root<3>>; 3]; 3],
) -> crate::matrix::Square<crate::gauss::Elem<crate::gauss::Root<3>>, 3> {
    let mut out = [[crate::gauss::Elem::<crate::gauss::Root<3>>::zero(); 3]; 3];
    let mut row = 0usize;
    while row < 3 {
        let mut column = 0usize;
        while column < 3 {
            out[row][column] = columns[column][row];
            column += 1;
        }
        row += 1;
    }
    out
}

/// Three triplet states make a determinant; under the triplet action every column is multiplied by `U`, and the
/// determinant is multiplied by `det U = 1`. This is the baryon: three quarks, one color singlet.
#[maph(subject = crate::subject::Algebra)]
fn the_determinant_of_three_triplets_is_a_singlet() {
    use crate::gauss::{Elem, Root};
    use crate::su3::{Monomial, TheMonomialGroupCloses};

    let columns = [
        [
            Elem::<Root<3>>::one(),
            Elem::<Root<3>>::zero(),
            Elem::<Root<3>>::zero(),
        ],
        [
            Elem::<Root<3>>::zero(),
            Elem::<Root<3>>::one(),
            Elem::<Root<3>>::zero(),
        ],
        [
            Elem::<Root<3>>::zero(),
            Elem::<Root<3>>::zero(),
            Elem::<Root<3>>::one(),
        ],
    ];
    let one = Elem::<Root<3>>::one();
    let before = determinant_elem(&matrix_from_columns(columns));
    assert!(
        crate::matrix::same_elem(&before, &one),
        "the identity triplet determinant is not one"
    );

    let elements = TheMonomialGroupCloses::elements();
    let mut index = 0usize;
    while index < elements.len() {
        let transformed = matrix_from_columns([
            elements[index].act_on_triplet(columns[0]),
            elements[index].act_on_triplet(columns[1]),
            elements[index].act_on_triplet(columns[2]),
        ]);
        let after = determinant_elem(&transformed);
        assert!(
            crate::matrix::same_elem(&after, &one),
            "the determinant of three triplets was not a color singlet"
        );
        index += 1;
    }

    // an odd permutation has determinant -1, so the same contraction is not a singlet under U(3)
    let transposition = Monomial {
        perm: [1, 0, 2],
        shift: [0, 0, 0],
    };
    let transformed = matrix_from_columns([
        transposition.act_on_triplet(columns[0]),
        transposition.act_on_triplet(columns[1]),
        transposition.act_on_triplet(columns[2]),
    ]);
    let after = determinant_elem(&transformed);
    let minus_one = Elem::<Root<3>>::one().neg();
    assert!(
        crate::matrix::same_elem(&after, &minus_one),
        "an odd permutation did not flip the determinant, so the contraction is not seeing SU(3)"
    );
}

// The anomaly cancellation is a compile-time fact, not a test that happens to run. A table that stops cancelling
// fails the build.
const _: () = {
    the_determinant_of_three_triplets_is_a_singlet();
    the_particle_borrows_its_generators_from_the_representation();
    the_color_representations_add_up();
    the_gauge_bosons_are_the_adjoints();
    let total = one_generation();
    assert!(total.color == 0, "the color anomaly stopped cancelling");
    assert!(total.weak == 0, "the weak anomaly stopped cancelling");
    assert!(total.cubic == 0, "the cubic anomaly stopped cancelling");
    assert!(
        total.gravitational == 0,
        "the gravitational anomaly stopped cancelling"
    );
};
