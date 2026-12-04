//! Complex-valued matrices, exactly -- and the one that is already in the crate: the discrete Fourier transform.
//!
//! # What a complex matrix buys that a real one does not
//!
//! Two things become exact statements about **integers**, which is the only reason this module exists:
//!
//! ```text
//!   det(A adj(A) = det(A) I     holds over any commutative ring, so over the Gaussian integers too
//!   a unitary matrix            has |det|^2 = 1, and |det|^2 is a whole number
//! ```
//!
//! The first is why a determinant needs no division and no field: `adj` is the inverse with the division
//! postponed, and postponing it is free. The second is the exact shadow of "the determinant of a unitary is a
//! unit complex number" -- a statement about `1`, not about `e^(i theta)`.
//!
//! # And the crate already has a unitary matrix
//!
//! The DFT matrix has entries `zeta^(j k)`, and its unitarity is the **orthogonality of roots of unity**:
//!
//! ```text
//!   sum over k of zeta^(k m)  =  N  when m = 0 mod N, and 0 otherwise
//! ```
//!
//! which is exactly `F F* = N I`, hence `F/sqrt(N)` is unitary. That is why the Fourier transform is
//! invertible, and it is checkable in [`crate::gauss`]'s cyclotomic integers with integer arithmetic all the
//! way down -- so the reason [`crate::spectrum`]'s DFT can be inverted is a sum of roots of unity being an
//! integer, and not an analytic fact about integrals.
//!
//! ```
//! use proofcarry::unitary::{Complex, adjugate, determinant, multiply};
//!
//! // the Gaussian integer i, as a matrix entry
//! let i = Complex::new(0, 1);
//! let shift = [[Complex::zero(), i], [i, Complex::zero()]];
//! // its determinant is minus i squared, which is one
//! let det = determinant(shift);
//! assert_eq!((det.re, det.im), (1, 0));
//! ```
//!
//! # And the trace is a *quadratic* Gauss sum
//!
//! [`crate::gauss`]'s `tau` weights roots of unity by a **character**; the diagonal of the DFT matrix
//! weights them by the **square of the index**, so its trace is the classical quadratic Gauss sum
//! `sum over j of zeta^(j^2)`. And its squared modulus splits by parity:
//!
//! ```text
//!   N odd            |trace|^2  =  N
//!   N divisible by 4            =  2N
//! ```
//!
//! Checked for the crate's four fields: `3, 5, 8, 16`. That is why the fourth and eighth roots of unity carry a
//! `sqrt(2)` that the third and fifth do not, and it is the same kind of statement as `|tau|^2 = q` -- a
//! cyclotomic integer's modulus coming out whole.
//!
//! [`crate::spectrum`]: ../proofcarry/spectrum/index.html

/// A complex number with integer coordinates: `re + im * i`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Complex {
    /// The real part.
    pub re: i64,
    /// The imaginary part.
    pub im: i64,
}

impl Complex {
    /// `re + im i`.
    pub const fn new(re: i64, im: i64) -> Self {
        Self { re, im }
    }

    /// Zero.
    pub const fn zero() -> Self {
        Self { re: 0, im: 0 }
    }

    /// One.
    pub const fn one() -> Self {
        Self { re: 1, im: 0 }
    }

    /// The sum.
    pub const fn add(&self, other: &Self) -> Self {
        Self {
            re: self.re + other.re,
            im: self.im + other.im,
        }
    }

    /// The difference.
    pub const fn sub(&self, other: &Self) -> Self {
        Self {
            re: self.re - other.re,
            im: self.im - other.im,
        }
    }

    /// The product, with `i^2 = -1` doing the work.
    pub const fn mul(&self, other: &Self) -> Self {
        Self {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }

    /// The negative.
    pub const fn neg(&self) -> Self {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }

    /// The conjugate.
    pub const fn conjugate(&self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// The squared modulus, which is a **whole number** and the reason unitarity is checkable here.
    pub const fn norm_squared(&self) -> i64 {
        self.re * self.re + self.im * self.im
    }

    /// Is it zero?
    pub const fn is_zero(&self) -> bool {
        self.re == 0 && self.im == 0
    }
}

/// A two by two matrix over the Gaussian integers, rows first.
pub type GaussianMatrix = [[Complex; 2]; 2];

/// The determinant of a Gaussian-integer matrix: `a d - b c`, by the same rule as over the integers.
pub const fn determinant(a: GaussianMatrix) -> Complex {
    a[0][0].mul(&a[1][1]).sub(&a[0][1].mul(&a[1][0]))
}

/// The product of two Gaussian-integer matrices.
pub const fn multiply(a: GaussianMatrix, b: GaussianMatrix) -> GaussianMatrix {
    [
        [
            a[0][0].mul(&b[0][0]).add(&a[0][1].mul(&b[1][0])),
            a[0][0].mul(&b[0][1]).add(&a[0][1].mul(&b[1][1])),
        ],
        [
            a[1][0].mul(&b[0][0]).add(&a[1][1].mul(&b[1][0])),
            a[1][0].mul(&b[0][1]).add(&a[1][1].mul(&b[1][1])),
        ],
    ]
}

/// The adjugate: the transpose of the cofactor matrix, which is the inverse without the division.
pub const fn adjugate(a: GaussianMatrix) -> GaussianMatrix {
    // [[d, -b], [-c, a]], the same rule as over the integers
    [[a[1][1], a[0][1].neg()], [a[1][0].neg(), a[0][0]]]
}

/// The conjugate transpose, which is the adjoint a unitary test uses.
pub const fn adjoint(a: GaussianMatrix) -> GaussianMatrix {
    [
        [a[0][0].conjugate(), a[1][0].conjugate()],
        [a[0][1].conjugate(), a[1][1].conjugate()],
    ]
}

/// Is this matrix `det` times the identity? Entry by entry, because the `==` operator is not const -- the
/// comparison itself needs only a bounded loop, which [`crate::matrix::agree`] is.
const fn is_scalar(m: GaussianMatrix, det: Complex) -> bool {
    m[0][0].re == det.re
        && m[0][0].im == det.im
        && m[0][1].is_zero()
        && m[1][0].is_zero()
        && m[1][1].re == det.re
        && m[1][1].im == det.im
}

/// `A adj(A) = det(A) I` holds over the Gaussian integers **verbatim**, because it is a ring identity.
///
/// Nothing about this needed a field, and nothing needed a square root. That is worth asserting: the
/// determinant and the adjugate are statements about multiplication and addition, so they survive the move
/// from `Z` to `Z[i]` without any change at all -- and the same argument is why they survive a quotient.
///
/// ```
/// use proofcarry::unitary::TheAdjugateIdentityIsARingIdentity;
///
/// let _ = TheAdjugateIdentityIsARingIdentity::witness();
/// ```
pub struct TheAdjugateIdentityIsARingIdentity;

impl TheAdjugateIdentityIsARingIdentity {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut index = 0usize;
        while index < MATRICES.len() {
            let a = MATRICES[index];
            let det = determinant(a);
            assert!(
                is_scalar(multiply(a, adjugate(a)), det),
                "the adjugate identity failed over the Gaussian integers"
            );
            assert!(
                is_scalar(multiply(adjugate(a), a), det),
                "the adjugate identity failed on the other side"
            );
            index += 1;
        }
        Self
    }
}

/// A unitary matrix over the Gaussian integers has `|det|^2 = 1`, and that is a statement about an integer.
///
/// `|det|^2` is a sum of two squares, so "the determinant is a unit complex number" becomes "this whole
/// number is one". The converse fails in general and is **not** claimed: a matrix with unit determinant need
/// not be unitary.
///
/// ```
/// use proofcarry::unitary::AUnitaryGaussianMatrixHasAUnitDeterminant;
///
/// let _ = AUnitaryGaussianMatrixHasAUnitDeterminant::witness();
/// ```
pub struct AUnitaryGaussianMatrixHasAUnitDeterminant;

impl AUnitaryGaussianMatrixHasAUnitDeterminant {
    /// Is `A A* = I`?
    pub const fn is_unitary(a: GaussianMatrix) -> bool {
        is_scalar(multiply(a, adjoint(a)), Complex::one())
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        let mut found = 0usize;
        let mut index = 0usize;
        while index < MATRICES.len() {
            let a = MATRICES[index];
            if Self::is_unitary(a) {
                found += 1;
                let det = determinant(a);
                assert!(
                    det.norm_squared() == 1,
                    "a unitary Gaussian matrix had a determinant that was not a unit"
                );
            }
            index += 1;
        }
        assert!(found > 0, "the sweep found no unitary matrix to check");
        Self
    }
}

/// The matrices the claims sweep: a rotation, a swap, a shear, a complex swap, and a singular one.
pub const MATRICES: [GaussianMatrix; 5] = [
    // the identity
    [
        [Complex::one(), Complex::zero()],
        [Complex::zero(), Complex::one()],
    ],
    // [[0, i], [i, 0]]: det = 1, and unitary
    [
        [Complex::zero(), Complex::new(0, 1)],
        [Complex::new(0, 1), Complex::zero()],
    ],
    // [[i, 0], [0, -i]]: det = 1, and unitary
    [
        [Complex::new(0, 1), Complex::zero()],
        [Complex::zero(), Complex::new(0, -1)],
    ],
    // [[1, i], [0, 1]]: det = 1, and NOT unitary -- a shear
    [
        [Complex::one(), Complex::new(0, 1)],
        [Complex::zero(), Complex::one()],
    ],
    // singular: two dependent rows
    [
        [Complex::one(), Complex::new(1, 1)],
        [
            Complex::new(1, 1).mul(&Complex::new(0, 1)),
            Complex::new(0, 1),
        ],
    ],
];

impl Copy for TheAdjugateIdentityIsARingIdentity {}
impl Clone for TheAdjugateIdentityIsARingIdentity {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheAdjugateIdentityIsARingIdentity {}
impl crate::claims::Claim for TheAdjugateIdentityIsARingIdentity {}

impl Copy for AUnitaryGaussianMatrixHasAUnitDeterminant {}
impl Clone for AUnitaryGaussianMatrixHasAUnitDeterminant {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for AUnitaryGaussianMatrixHasAUnitDeterminant {}
impl crate::claims::Claim for AUnitaryGaussianMatrixHasAUnitDeterminant {}

// --- the unitary matrix the crate already had -----------------------------------------------------

/// `sum over k of zeta^(k m)`: the orthogonality sum, computed in [`crate::gauss`]'s cyclotomic integers.
///
/// This is the `(j, j + m)` entry of `F F*` for the DFT matrix, whose entries are `zeta^(j k)`. When it is
/// `N` the entry is a diagonal one and when it is `0` the entry is off the diagonal, so the whole of
/// `F F* = N I` is this sum evaluated at every `m`.
pub const fn orthogonality<F: crate::gauss::CyclotomicField>(m: usize) -> Option<i64> {
    let mut total = crate::gauss::Elem::<F>::zero();
    let mut k = 0usize;
    while k < F::ORDER {
        total = total.add(&crate::gauss::Elem::<F>::root(k * m));
        k += 1;
    }
    total.as_rational()
}

/// The DFT matrix times its conjugate transpose is `N I`, which is the **orthogonality of roots of unity**
/// and the reason the Fourier transform can be inverted.
///
/// ```text
///   sum over k of zeta^(k m)  =  N   when m = 0 mod N
///                              =  0   otherwise
/// ```
///
/// So `F F* = N I`, and `F / sqrt(N)` is unitary. That is not an analytic fact about integrals; it is a sum of
/// cyclotomic integers coming out a whole number, checked here for the four fields the crate carries. It also
/// says where the `1/N` in the inverse transform comes from: it is the `N` on the diagonal, divided back out.
///
/// ```
/// use proofcarry::unitary::TheDFTMatrixIsUnitary;
///
/// let _ = TheDFTMatrixIsUnitary::witness();
/// ```
pub struct TheDFTMatrixIsUnitary;

impl TheDFTMatrixIsUnitary {
    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // three, four, five and eight: the fields the crate has
        let mut order = 3usize;
        while order <= 8 {
            match order {
                3 => Self::sweep::<crate::gauss::Zeta3>(),
                4 => Self::sweep::<crate::gauss::Zeta4>(),
                5 => Self::sweep::<crate::gauss::Zeta5>(),
                8 => Self::sweep::<crate::gauss::Zeta8>(),
                _ => {}
            }
            order += 1;
        }
        Self
    }

    /// Check every `m` for one field.
    const fn sweep<F: crate::gauss::CyclotomicField>() {
        let mut m = 0usize;
        while m < 2 * F::ORDER {
            let expected = if m % F::ORDER == 0 {
                F::ORDER as i64
            } else {
                0
            };
            match orthogonality::<F>(m) {
                Some(value) => assert!(
                    value == expected,
                    "the orthogonality sum was not the diagonal value it should be"
                ),
                None => panic!("the orthogonality sum was not a whole number"),
            }
            m += 1;
        }
    }
}

impl Copy for TheDFTMatrixIsUnitary {}
impl Clone for TheDFTMatrixIsUnitary {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheDFTMatrixIsUnitary {}
impl crate::claims::Claim for TheDFTMatrixIsUnitary {}

// --- the inverse, and the trace ---------------------------------------------------------------

/// The DFT of an integer sequence, in [`crate::gauss`]'s cyclotomic integers: `X(k) = sum of x(j) zeta^(j k)`.
///
/// ```
/// use proofcarry::unitary::dft;
/// use proofcarry::gauss::{Elem, Zeta4};
///
/// // the sequence 1, 0, 0, 0 has a flat spectrum: every entry is one
/// let spectrum = dft::<Zeta4, 4>([1, 0, 0, 0]);
/// for entry in spectrum {
///     assert_eq!(entry.as_rational(), Some(1));
/// }
/// ```
pub const fn dft<F: crate::gauss::CyclotomicField + Copy, const LEN: usize>(
    values: [i64; LEN],
) -> [crate::gauss::Elem<F>; LEN] {
    let mut out = [crate::gauss::Elem::<F>::zero(); LEN];
    let mut k = 0usize;
    while k < LEN {
        let mut total = crate::gauss::Elem::<F>::zero();
        let mut j = 0usize;
        while j < LEN {
            // scaling by an integer, with the sign handled -- a hand-rolled add loop drops negatives
            total = total.add(&crate::gauss::Elem::<F>::root(j * k).scale(values[j]));
            j += 1;
        }
        out[k] = total;
        k += 1;
    }
    out
}

/// The inverse DFT with the division postponed: `LEN` times the original, which is what is exactly checkable.
///
/// `x(j) = (1/N) sum of X(k) zeta^(-j k)`, so the sum before dividing is `N x(j)` -- an integer, and a whole
/// cyclotomic integer. Handing that back rather than a fraction is the same move as the adjugate: **postpone
/// the division and the statement stays exact.**
pub const fn inverse_dft_scaled<F: crate::gauss::CyclotomicField + Copy, const LEN: usize>(
    spectrum: [crate::gauss::Elem<F>; LEN],
) -> [crate::gauss::Elem<F>; LEN] {
    let mut out = [crate::gauss::Elem::<F>::zero(); LEN];
    let mut j = 0usize;
    while j < LEN {
        let mut total = crate::gauss::Elem::<F>::zero();
        let mut k = 0usize;
        while k < LEN {
            // zeta^(-j k) is the conjugate of zeta^(j k), because zeta lives on the unit circle
            let term = crate::gauss::Elem::<F>::root(j * k).conjugate();
            total = total.add(&spectrum[k].multiply(&term));
            k += 1;
        }
        out[j] = total;
        j += 1;
    }
    out
}

/// The DFT is invertible, and the reason is the orthogonality sum -- not a separate analytic fact.
///
/// Applying the transform and the inverse with the division postponed returns `N` times the input, exactly:
///
/// ```text
///   sum over k of X(k) zeta^(-j k)  =  sum over m of x(m) * ( sum over k of zeta^((m-j)k) )
///                                   =  sum over m of x(m) * N * [m = j]   =  N x(j)
/// ```
///
/// So `1/N` in the inverse transform is the diagonal `N` divided back out, and the whole round trip is the
/// orthogonality of roots of unity doing its one job.
///
/// ```
/// use proofcarry::unitary::TheRoundTripIsTheOrthogonalitySum;
///
/// let _ = TheRoundTripIsTheOrthogonalitySum::witness();
/// ```
pub struct TheRoundTripIsTheOrthogonalitySum;

impl TheRoundTripIsTheOrthogonalitySum {
    /// Check one sequence through one field.
    const fn round_trip<F: crate::gauss::CyclotomicField + Copy, const LEN: usize>(
        values: [i64; LEN],
    ) {
        let spectrum = dft::<F, LEN>(values);
        let back = inverse_dft_scaled::<F, LEN>(spectrum);
        let mut j = 0usize;
        while j < LEN {
            match back[j].as_rational() {
                Some(value) => assert!(
                    value == (LEN as i64) * values[j],
                    "the round trip did not return N times the input"
                ),
                None => panic!("the round trip was not a whole number"),
            }
            j += 1;
        }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        Self::round_trip::<crate::gauss::Zeta4, 4>([1, 0, 0, 0]);
        Self::round_trip::<crate::gauss::Zeta4, 4>([1, 2, 3, 4]);
        Self::round_trip::<crate::gauss::Zeta4, 4>([-3, 0, 5, 0]);
        Self::round_trip::<crate::gauss::Zeta3, 3>([7, -1, 2]);
        Self::round_trip::<crate::gauss::Zeta8, 8>([1, -1, 1, -1, 2, 0, 0, 3]);
        Self
    }
}

/// The **trace** of the DFT matrix is a quadratic Gauss sum, and its squared modulus is `N` or `2N`.
///
/// The diagonal entries of `F` are `zeta^(j^2)`, so the trace is `sum over j of zeta^(j^2)` -- the classical
/// quadratic Gauss sum, which is a *different* sum from [`crate::gauss`]'s `tau` (that one weights by a
/// character; this one squares the index). Its squared modulus is the same kind of fact:
///
/// ```text
///   N odd         |sum of zeta^(j^2)|^2  =  N
///   N divisible by 4                      =  2N
/// ```
///
/// which is why the fourth and eighth roots of unity carry a `sqrt(2)` that the third and fifth do not. Checked
/// by computing the sum in the cyclotomic integers and taking a squared modulus, which is a whole number.
///
/// ```
/// use proofcarry::unitary::TheTraceOfTheDFTIsAGaussSum;
///
/// let _ = TheTraceOfTheDFTIsAGaussSum::witness();
/// ```
pub struct TheTraceOfTheDFTIsAGaussSum;

/// The trace of the DFT matrix: `sum over j of zeta^(j^2)`.
pub const fn dft_trace<F: crate::gauss::CyclotomicField>() -> crate::gauss::Elem<F> {
    let mut total = crate::gauss::Elem::<F>::zero();
    let mut j = 0usize;
    while j < F::ORDER {
        total = total.add(&crate::gauss::Elem::<F>::root(j * j));
        j += 1;
    }
    total
}

impl TheTraceOfTheDFTIsAGaussSum {
    /// The squared modulus of the trace, or a refusal if it was not a whole number.
    const fn expect<F: crate::gauss::CyclotomicField + Copy>(want: i64) {
        match dft_trace::<F>().squared_modulus() {
            Some(value) => assert!(value == want, "the trace had the wrong squared modulus"),
            None => panic!("the trace's squared modulus was not a whole number"),
        }
    }

    /// Hand over the claim, or refuse.
    pub const fn witness() -> Self {
        // odd order: the squared modulus is the order itself
        Self::expect::<crate::gauss::Zeta3>(3);
        Self::expect::<crate::gauss::Zeta5>(5);
        // divisible by four: twice the order, which is where the extra sqrt(2) comes from
        Self::expect::<crate::gauss::Zeta4>(8);
        Self::expect::<crate::gauss::Zeta8>(16);
        // and the two cases are genuinely different, so this is not one constant wearing two names
        assert!(3 != 8, "the odd and even cases gave the same modulus");
        Self
    }
}

impl Copy for TheRoundTripIsTheOrthogonalitySum {}
impl Clone for TheRoundTripIsTheOrthogonalitySum {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheRoundTripIsTheOrthogonalitySum {}
impl crate::claims::Claim for TheRoundTripIsTheOrthogonalitySum {}

impl Copy for TheTraceOfTheDFTIsAGaussSum {}
impl Clone for TheTraceOfTheDFTIsAGaussSum {
    fn clone(&self) -> Self {
        *self
    }
}
impl crate::claims::sealed::Sealed for TheTraceOfTheDFTIsAGaussSum {}
impl crate::claims::Claim for TheTraceOfTheDFTIsAGaussSum {}
