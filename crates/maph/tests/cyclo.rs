//! The cyclotomic carrier's tests — Q(ζ_N) over exact rationals. The
//! headline receipt: `check_root(N, ζ)` passes through THIS module's own
//! multiplication and reduction, so the two Fourier laws are verified by the
//! machine's arithmetic, not assumed of it.

use maph::Frac;
use maph::number::ring::Ring;
use maph::search::cyclo::*;
use maph::search::fourier_ring::{check_root, dft_raw, idft_raw};

fn pow<const N: usize>(base: Cyclo<N>, e: u32) -> Cyclo<N> {
    let mut out = Cyclo::<N>::ONE;
    let mut e = e;
    let mut base = base;
    while e > 0 {
        if e & 1 == 1 {
            out = out.times(base);
        }
        base = base.times(base);
        e >>= 1;
    }
    out
}

fn minus_one<const N: usize>() -> Cyclo<N> {
    let mut c = [Frac::ZERO; MAX_PHI];
    c[0] = Frac::new(-1, 1);
    Cyclo { coeffs: c }
}

#[test]
fn the_cyclotomic_polynomials_are_the_knowns() {
    // Φ₃ = x² + x + 1; Φ₄ = x² + 1; Φ₈ = x⁴ + 1; Φ₁₂ = x⁴ − x² + 1
    assert_eq!(cyclotomic_poly(3), vec![1, 1, 1]);
    assert_eq!(cyclotomic_poly(4), vec![1, 0, 1]);
    assert_eq!(cyclotomic_poly(8), vec![1, 0, 0, 0, 1]);
    assert_eq!(cyclotomic_poly(12), vec![1, 0, -1, 0, 1]);
    assert_eq!(cyclotomic_poly(1), vec![-1, 1]);
}

#[test]
fn the_generator_satisfies_its_own_defining_relation() {
    // ζ^N == 1 through the module's own multiplication and reduction
    let z3: Cyclo<3> = Cyclo::root();
    assert!(!pow(z3, 3).is_zero());
    assert_eq!(pow(z3, 3), Cyclo::<3>::ONE);
    let z8: Cyclo<8> = Cyclo::root();
    assert_eq!(pow(z8, 8), Cyclo::<8>::ONE);
    assert_eq!(
        pow(z8, 4),
        minus_one::<8>(),
        "ζ₈⁴ = −1, the quat ring's half-turn"
    );
    let z12: Cyclo<12> = Cyclo::root();
    assert_eq!(pow(z12, 12), Cyclo::<12>::ONE);
}

#[test]
fn the_two_laws_hold_over_the_cyclotomic_arithmetic() {
    // check_root(N, ζ) — the orthogonality executed through our own `times`
    assert!(check_root(3, Cyclo::<3>::root()).is_ok());
    assert!(check_root(4, Cyclo::<4>::root()).is_ok());
    assert!(check_root(8, Cyclo::<8>::root()).is_ok());
    assert!(
        check_root(12, Cyclo::<12>::root()).is_ok(),
        "the quat ring, the coprime hologram's home"
    );
    // and a wrong-order root is refused: ζ₄ used at n = 8 (its order is 4)
    assert!(check_root(8, Cyclo::<4>::root()).is_err());
}

#[test]
fn the_round_trip_is_exact_in_fractions() {
    // the 8-point transform over Q(ζ₈): idft ∘ dft = 8·x, exact in fractions
    let n = 8usize;
    let w = Cyclo::<8>::root();
    let xs: Vec<Cyclo<8>> = (0..n)
        .map(|i| {
            let mut c = [Frac::ZERO; MAX_PHI];
            c[0] = Frac::new(i as i128 + 1, (i % 3 + 1) as i128);
            Cyclo { coeffs: c }
        })
        .collect();
    let fwd = dft_raw(n, w, &xs);
    let back = idft_raw(n, w, &fwd);
    let eight = Cyclo::<8>::from_frac(Frac::new(8, 1));
    for i in 0..n {
        assert_eq!(back[i], xs[i].times(eight), "the exact round-trip at {i}");
    }
}
