//! Complex-valued matrices: a ring identity that survives the move to Z[i], and a unitary one.

use proofcarry::unitary::{
    AUnitaryGaussianMatrixHasAUnitDeterminant, Complex, MATRICES,
    TheAdjugateIdentityIsARingIdentity, TheDFTMatrixIsUnitary, adjoint, adjugate, determinant,
    multiply, orthogonality,
};

const RING: TheAdjugateIdentityIsARingIdentity = TheAdjugateIdentityIsARingIdentity::witness();
const UNITARY: AUnitaryGaussianMatrixHasAUnitDeterminant =
    AUnitaryGaussianMatrixHasAUnitDeterminant::witness();
const DFT: TheDFTMatrixIsUnitary = TheDFTMatrixIsUnitary::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (RING, UNITARY, DFT);
}

#[test]
fn the_adjugate_identity_holds_entry_by_entry() {
    for a in MATRICES {
        let det = determinant(a);
        let product = multiply(a, adjugate(a));
        assert_eq!((product[0][0].re, product[0][0].im), (det.re, det.im));
        assert!(product[0][1].is_zero() && product[1][0].is_zero());
        assert_eq!((product[1][1].re, product[1][1].im), (det.re, det.im));
    }
}

#[test]
fn a_shear_has_unit_determinant_and_is_not_unitary() {
    // det = 1, and A A* is not the identity -- so the claim is not bidirectional
    let shear = [
        [Complex::one(), Complex::new(0, 1)],
        [Complex::zero(), Complex::one()],
    ];
    assert_eq!(determinant(shear).norm_squared(), 1);
    assert!(!AUnitaryGaussianMatrixHasAUnitDeterminant::is_unitary(
        shear
    ));
    // while a real swap of two complex entries is unitary
    let swap = [
        [Complex::zero(), Complex::new(0, 1)],
        [Complex::new(0, 1), Complex::zero()],
    ];
    assert!(AUnitaryGaussianMatrixHasAUnitDeterminant::is_unitary(swap));
    assert_eq!(determinant(swap).norm_squared(), 1);
    // and A A* is exactly the identity for it
    let product = multiply(swap, adjoint(swap));
    assert_eq!((product[0][0].re, product[0][0].im), (1, 0));
    assert_eq!((product[1][1].re, product[1][1].im), (1, 0));
}

#[test]
fn the_orthogonality_sum_is_the_diagonal_or_zero() {
    use proofcarry::gauss::{Zeta3, Zeta4, Zeta5, Zeta8};
    // the diagonal value is the order, and every off-diagonal entry is zero
    for m in 0..12usize {
        let expected3 = if m % 3 == 0 { 3 } else { 0 };
        assert_eq!(orthogonality::<Zeta3>(m), Some(expected3));
        let expected8 = if m % 8 == 0 { 8 } else { 0 };
        assert_eq!(orthogonality::<Zeta8>(m), Some(expected8));
    }
    assert_eq!(orthogonality::<Zeta4>(0), Some(4));
    assert_eq!(orthogonality::<Zeta5>(1), Some(0));
}

#[test]
fn the_complex_arithmetic_is_the_gaussian_one() {
    let i = Complex::new(0, 1);
    // i squared is minus one, and the norm is the whole number that makes unitarity checkable
    let squared = i.mul(&i);
    assert_eq!((squared.re, squared.im), (-1, 0));
    assert_eq!(i.norm_squared(), 1);
    assert_eq!(Complex::new(3, 4).norm_squared(), 25);
    // and a product of norms is the norm of the product, which is multiplicativity of the modulus
    let a = Complex::new(1, 2);
    let b = Complex::new(3, -1);
    assert_eq!(
        a.mul(&b).norm_squared(),
        a.norm_squared() * b.norm_squared()
    );
}
