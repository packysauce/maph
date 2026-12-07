//! Complex-valued matrices: a ring identity that survives the move to Z[i], and a unitary one.

#![allow(clippy::needless_range_loop)] // the index is the exponent under test, not an address
use maph::unitary::{
    AUnitaryGaussianMatrixHasAUnitDeterminant, Complex, MATRICES, TheDFTMatrixIsUnitary, adjoint,
    adjugate, determinant, multiply, orthogonality,
};

const UNITARY: AUnitaryGaussianMatrixHasAUnitDeterminant =
    AUnitaryGaussianMatrixHasAUnitDeterminant::witness();
const DFT: TheDFTMatrixIsUnitary = TheDFTMatrixIsUnitary::witness();

#[test]
fn every_claim_evaluates_at_compile_time() {
    let _ = (UNITARY, DFT);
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
    use maph::gauss::Root;
    // the diagonal value is the order, and every off-diagonal entry is zero
    for m in 0..12usize {
        let expected3 = if m % 3 == 0 { 3 } else { 0 };
        assert_eq!(orthogonality::<Root<3>>(m), Some(expected3));
        let expected8 = if m % 8 == 0 { 8 } else { 0 };
        assert_eq!(orthogonality::<Root<8>>(m), Some(expected8));
    }
    assert_eq!(orthogonality::<Root<4>>(0), Some(4));
    assert_eq!(orthogonality::<Root<5>>(1), Some(0));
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

// --- the inverse, and the trace -----------------------------------------------------------------

use maph::gauss::Root;
use maph::unitary::{
    TheRoundTripIsTheOrthogonalitySum, TheTraceOfTheDFTIsAGaussSum, dft, dft_trace,
    inverse_dft_scaled,
};

const ROUND_TRIP: TheRoundTripIsTheOrthogonalitySum = TheRoundTripIsTheOrthogonalitySum::witness();
const TRACE: TheTraceOfTheDFTIsAGaussSum = TheTraceOfTheDFTIsAGaussSum::witness();

#[test]
fn the_dft_claims_evaluate_at_compile_time() {
    let _ = (ROUND_TRIP, TRACE);
}

#[test]
fn the_transform_and_its_inverse_return_n_times_the_input() {
    // including negative entries, which is where a hand-rolled scaling loop silently drops terms
    for sequence in [[1, 0, 0, 0], [3, -1, 4, -1], [-2, -3, -4, -5]] {
        let back = inverse_dft_scaled::<Root<4>, 4>(dft::<Root<4>, 4>(sequence));
        for j in 0..4usize {
            assert_eq!(
                back[j].as_rational(),
                Some(4 * sequence[j]),
                "entry {j} of {sequence:?}"
            );
        }
    }
}

#[test]
fn the_trace_is_the_quadratic_gauss_sum_and_splits_by_parity() {
    // The parity law at every order from three to sixteen, against the value the law computes from the order --
    // not a literal typed beside the sweep. `Root<Q>` is a field for any `Q`, so the window is every one of them.
    macro_rules! agrees {
        ($order:literal) => {{
            let want = TheTraceOfTheDFTIsAGaussSum::expected_squared_modulus($order);
            assert_eq!(
                dft_trace::<Root<$order>>().squared_modulus(),
                Some(want),
                "order {}",
                $order
            );
        }};
    }
    agrees!(3);
    agrees!(4);
    agrees!(5);
    agrees!(6);
    agrees!(7);
    agrees!(8);
    agrees!(9);
    agrees!(10);
    agrees!(11);
    agrees!(12);
    agrees!(13);
    agrees!(14);
    agrees!(15);
    agrees!(16);

    // the three cases, named: five is odd, four is divisible by four, six is two mod four
    assert_eq!(TheTraceOfTheDFTIsAGaussSum::expected_squared_modulus(5), 5);
    assert_eq!(TheTraceOfTheDFTIsAGaussSum::expected_squared_modulus(4), 8);
    assert_eq!(TheTraceOfTheDFTIsAGaussSum::expected_squared_modulus(6), 0);

    // the negative control: a wrong value is refused, so the check is one that can fail
    assert!(TheTraceOfTheDFTIsAGaussSum::trace_modulus_is::<Root<4>>(8));
    assert!(!TheTraceOfTheDFTIsAGaussSum::trace_modulus_is::<Root<4>>(4));
    assert!(!TheTraceOfTheDFTIsAGaussSum::trace_modulus_is::<Root<6>>(6));
}

#[test]
fn a_flat_spectrum_comes_from_a_single_spike() {
    // the delta sequence transforms to all ones, in every field
    for entry in dft::<Root<4>, 4>([1, 0, 0, 0]) {
        assert_eq!(entry.as_rational(), Some(1));
    }
    for entry in dft::<Root<3>, 3>([1, 0, 0]) {
        assert_eq!(entry.as_rational(), Some(1));
    }
    // and a constant sequence transforms to a single spike at zero
    let constant = dft::<Root<4>, 4>([2, 2, 2, 2]);
    assert_eq!(constant[0].as_rational(), Some(8));
    for k in 1..4usize {
        assert_eq!(constant[k].as_rational(), Some(0), "bin {k}");
    }
}

#[test]
fn scaling_by_a_negative_integer_is_not_the_same_as_not_scaling() {
    use maph::gauss::Elem;
    // the bug that the round trip caught: a loop adding `times` copies does nothing when times < 0
    let root = Elem::<Root<4>>::root(1);
    assert_eq!(
        root.scale(3).as_rational(),
        root.scale(1).add(&root.scale(2)).as_rational()
    );
    assert_eq!(root.scale(-1).add(&root.scale(1)).as_rational(), Some(0));
    assert_ne!(root.scale(-1).as_rational(), Some(0));
    assert_eq!(root.scale(0).as_rational(), Some(0));
}
