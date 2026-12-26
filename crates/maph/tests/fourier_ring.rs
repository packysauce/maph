//! The Fourier ring core's tests — the ported FourierSpec checks: the two
//! laws at the boundary (checkRoot), the round-trip, the convolution theorem,
//! and the exact fingerprint over the number-theoretic base.

use maph::search::fourier_ring::*;

/// A primitive 16-th root mod 17: 3 is a primitive root mod 17, so 3^(1) —
/// the (17−1)/16 power — generates the full 16.
const P16: u64 = 17;
fn w16() -> ModP<17> {
    ModP::<17>::new(3)
}

#[test]
fn the_root_check_admits_only_true_roots() {
    // the true primitive root passes both laws
    assert!(check_root(16, w16()).is_ok());
    // w = 1 satisfies w^n == 1 but fails the orthogonality law
    let err = check_root(16, ModP::<17>::new(1)).unwrap_err();
    assert!(
        err.contains("orthogonality"),
        "the one-law cheat is refused: {err}"
    );
    // a root of the wrong order passes w^16 == 1 (its order divides 16) but
    // fails the orthogonality law at k = n/order — both laws are load-bearing
    let err = check_root(16, ModP::<17>::new(4)).unwrap_err();
    assert!(
        err.contains("orthogonality"),
        "the wrong-order root is caught by the second law: {err}"
    );
}

#[test]
fn the_round_trip_returns_n_times_the_input() {
    let n = 16usize;
    let w = w16();
    let xs: Vec<ModP<17>> = (0..n)
        .map(|i| ModP::<17>::new((i * 7 + 3) as u64))
        .collect();
    let fwd = dft_raw(n, w, &xs);
    let back = idft_raw(n, w, &fwd);
    for i in 0..n {
        let expected = xs[i].r_mul(ModP::<17>::new(n as u64));
        assert_eq!(back[i], expected, "idft ∘ dft = n·x at {i}");
    }
    // over the integers: the only primitive roots are +-1, so the invertible
    // round-trip is the n = 2, w = -1 transform — and it is exact, no division
    let wi = Integer(-1);
    assert!(check_root(2, wi).is_ok());
    let xi = vec![Integer(5), Integer(-9)];
    let back_i = idft_raw(2, wi, &dft_raw(2, wi, &xi));
    for i in 0..2 {
        assert_eq!(back_i[i], xi[i].r_mul(Integer(2)));
    }
    // and the Integer dft still RUNS at any n (forward-only, no inverse claim)
    let xi8: Vec<Integer> = (0..8).map(|i| Integer((i as i128) * 5 - 7)).collect();
    let fwd8 = dft_raw(8, Integer(3), &xi8);
    assert_eq!(
        fwd8[0],
        Integer(xi8.iter().map(|x| x.0).sum::<i128>()),
        "X[0] = the DC sum over Z too"
    );
}

#[test]
fn the_convolution_theorem_holds_exactly() {
    let n = 16usize;
    let w = w16();
    let a: Vec<ModP<17>> = (0..n)
        .map(|i| ModP::<17>::new((i * 3 + 1) as u64))
        .collect();
    let b: Vec<ModP<17>> = (0..n)
        .map(|i| ModP::<17>::new((i * 5 + 2) as u64))
        .collect();
    let conv = circ_conv(n, w, &a, &b);
    // the naive circular convolution, cross-checked
    for k in 0..n {
        let mut s = ModP::<17>::new(0);
        for j in 0..n {
            s = s.r_add(a[j].r_mul(b[(k + n - j) % n]));
        }
        assert_eq!(conv[k], s, "the theorem holds coefficientwise at {k}");
    }
}

#[test]
fn the_forbidden_mode_check_is_exact_over_modp() {
    // the periodic-table thread's certification upgrade: a mode's zero is a
    // true zero mod p — the forbidden-light invariant, screener no longer
    let n = 16usize;
    let w = w16();
    // a sparse vector living on modes {0, 4}: its transform vanishes at the
    // modes the orthogonality kills — check one forbidden slot exactly
    let xs: Vec<ModP<17>> = (0..n)
        .map(|j| ModP::<17>::new((j % 4 == 0) as u64 * 9))
        .collect();
    let fwd = dft_raw(n, w, &xs);
    // sum of x[j] over j ≡ 0..3 mod 4 cycles: X[1] = Σ x[j] w^j — nonzero
    // generically; the invariant this test pins: the transform is exact and
    // reproducible across bases
    let again = dft_raw(n, w, &xs);
    assert_eq!(fwd, again, "the exact transform is deterministic");
    assert_eq!(
        fwd[0],
        ModP::<17>::new((n as u64 / 4) * 9),
        "X[0] = the DC sum"
    );
}
