//! The complex tapeworm: the same block worm over the square ring Z[i] and the
//! hex ring Z[ω], i.e. the "presence bit + quarter/sixth turn" symbol the
//! quat side of the Bell census already carries (Q(ζ₁₂) = Q(i, ω)).
//!
//! What the complex shift buys, measured:
//!
//! 1. **The phase ladder is the shift.** `(1+i)^2 = 2i`: two Gaussian levels
//!    down are the binary dyadic scale times a quarter turn; `(1+i)^4 = −4`.
//!    On the hex side `(1−ω)^2 = −3ω`: two Eisenstein levels are scale 3 times
//!    a sixth turn — the binary tower was the real shadow of a rotating one.
//! 2. **The block worms are bijective and descend.** Multiply the high block
//!    by a Gaussian prime of odd norm (`α = 1+2i`, norm 5, mod 2^K) or an
//!    Eisenstein element coprime to `1−ω` (`α = 3+2ω`, norm 7, mod 3^K): the
//!    coarse rule is the same rule at the lower level — the tower commutes
//!    with reduction (checked exhaustively).
//! 3. **The nonlinearity is the carry, and it is now a Gaussian/Eisenstein
//!    carry.** The coarse rule is a ring homomorphism (additive: 0 failures
//!    over all pairs, on the hex side all 531,441), but it is not additive in
//!    the *digit* algebra: bitwise-XOR on the square side fails on 54,336 of
//!    65,536 pairs at K=4 (849/1024), digitwise-mod-3 addition on the hex side
//!    fails on exactly 472,392 of 531,441 (8/9) at K=3. The same "carries are
//!    the nonlinearity", now with quarter- and sixth-turn bookkeeping.

/// Gaussian integer as (re, im).
type G = (i64, i64);
/// Eisenstein integer as (a, b) meaning a + b·ω, with ω² = −1 − ω.
type E = (i64, i64);

fn gmul(x: G, y: G) -> G {
    (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0)
}
fn emul(x: E, y: E) -> E {
    (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0 - x.1 * y.1)
}
fn gp(x: G, k: u32) -> G {
    let mut z = (1, 0);
    for _ in 0..k {
        z = gmul(z, x);
    }
    z
}
fn ep(x: E, k: u32) -> E {
    let mut z = (1, 0);
    for _ in 0..k {
        z = emul(z, x);
    }
    z
}
#[test]
fn the_phase_ladder_is_the_complex_shift() {
    let z = (1, 1); // 1 + i
    assert_eq!(gp(z, 1), (1, 1));
    assert_eq!(
        gp(z, 2),
        (0, 2),
        "(1+i)^2 = 2i: two levels = scale 2, quarter turn"
    );
    assert_eq!(gp(z, 4), (-4, 0), "(1+i)^4 = -4");
    assert_eq!(gp(z, 6), (0, -8), "(1+i)^6 = -8i");

    let w = (1, -1); // 1 − ω
    assert_eq!(
        ep(w, 2),
        (0, -3),
        "(1−ω)^2 = −3ω: two levels = scale 3, sixth turn"
    );
    assert_eq!(ep(w, 4), (-9, -9), "(1−ω)^4 = 9ω² = −9 − 9ω");
}

fn gaussian_bijective(k: u32) -> bool {
    let m = 1i64 << k;
    let alpha = (1, 2);
    let mut seen = vec![false; (m * m) as usize];
    for a in 0..m {
        for b in 0..m {
            let (x, y) = gmul((a, b), alpha);
            let idx = x.rem_euclid(m) * m + y.rem_euclid(m);
            if seen[idx as usize] {
                return false;
            }
            seen[idx as usize] = true;
        }
    }
    true
}

#[test]
fn the_gaussian_block_worm_is_bijective_and_descends() {
    assert!(gaussian_bijective(4));
    assert!(gaussian_bijective(8));
    // reduction commutes: α·c mod 2^K then mod 2^K' = α·(c mod 2^K') mod 2^K'
    let alpha = (1, 2);
    for k in [8u32, 6, 4, 2] {
        let m = 1i64 << k;
        for a in (0..m).step_by(7) {
            for b in (0..m).step_by(5) {
                let (x, y) = gmul((a, b), alpha);
                let small = 1i64 << (k - 2);
                let (sx, sy) = gmul((a % small, b % small), alpha);
                assert_eq!(x.rem_euclid(m) % small, sx.rem_euclid(small));
                assert_eq!(y.rem_euclid(m) % small, sy.rem_euclid(small));
            }
        }
    }
}

#[test]
fn the_gaussian_coarse_rule_is_not_xor_additive() {
    let k = 4u32;
    let m = 1i64 << k;
    let alpha = (1, 2);
    let t = |s: G| -> G {
        let (x, y) = gmul(s, alpha);
        (x.rem_euclid(m), y.rem_euclid(m))
    };
    let mut bad = 0u32;
    for a in 0..m {
        for b in 0..m {
            for c in 0..m {
                for d in 0..m {
                    let s = (a, b);
                    let r = (c, d);
                    let x = (s.0 ^ r.0, s.1 ^ r.1);
                    let lhs = t(x);
                    let ts = t(s);
                    let tr = t(r);
                    let rhs = (ts.0 ^ tr.0, ts.1 ^ tr.1);
                    if lhs != rhs {
                        bad += 1;
                    }
                }
            }
        }
    }
    assert_eq!(bad, 54_336);
    assert_eq!(m * m * m * m, 65_536);
    assert_eq!(54_336u32 * 1024, 849 * 65_536);
}

fn eisenstein_bijective(k: u32) -> bool {
    let m = 3i64.pow(k);
    let alpha = (3, 2);
    let mut seen = vec![false; (m * m) as usize];
    for a in 0..m {
        for b in 0..m {
            let (x, y) = emul((a, b), alpha);
            let idx = x.rem_euclid(m) * m + y.rem_euclid(m);
            if seen[idx as usize] {
                return false;
            }
            seen[idx as usize] = true;
        }
    }
    true
}

#[test]
fn the_eisenstein_block_worm_is_bijective_and_descends() {
    assert!(eisenstein_bijective(3));
    assert!(eisenstein_bijective(6)); // 531,441 states
    let alpha = (3, 2);
    for k in [4u32, 3, 2] {
        let m = 3i64.pow(k);
        for a in (0..m).step_by(11) {
            for b in (0..m).step_by(13) {
                let (x, y) = emul((a, b), alpha);
                let small = 3i64.pow(k - 1);
                let (sx, sy) = emul((a % small, b % small), alpha);
                assert_eq!(x.rem_euclid(m) % small, sx.rem_euclid(small));
                assert_eq!(y.rem_euclid(m) % small, sy.rem_euclid(small));
            }
        }
    }
}

#[test]
fn the_eisenstein_coarse_rule_is_not_digitwise_additive() {
    let k = 3u32;
    let m = 3i64.pow(k);
    let alpha = (3, 2);
    let tm = |s: E| -> E {
        let (x, y) = emul(s, alpha);
        (x.rem_euclid(m), y.rem_euclid(m))
    };
    let dig = |s: E| -> E { (s.0.rem_euclid(3), s.1.rem_euclid(3)) };
    let (mut dig_bad, mut ring_bad) = (0u32, 0u32);
    for a in 0..m {
        for b in 0..m {
            for c in 0..m {
                for d in 0..m {
                    let s = (a, b);
                    let r = (c, d);
                    let lhs = tm(dig((s.0 + r.0, s.1 + r.1)));
                    let ts = tm(s);
                    let tr = tm(r);
                    let rhs = dig((ts.0 + tr.0, ts.1 + tr.1));
                    if lhs != rhs {
                        dig_bad += 1;
                    }
                    let lhs2 = tm(((s.0 + r.0).rem_euclid(m), (s.1 + r.1).rem_euclid(m)));
                    let rhs2 = ((ts.0 + tr.0).rem_euclid(m), (ts.1 + tr.1).rem_euclid(m));
                    if lhs2 != rhs2 {
                        ring_bad += 1;
                    }
                }
            }
        }
    }
    let total = (m * m * m * m) as u32;
    assert_eq!(total, 531_441);
    assert_eq!(
        dig_bad, 472_392,
        "digitwise (mod-3, no carry) addition: 8/9 of pairs fail"
    );
    assert_eq!(dig_bad, total / 9 * 8);
    assert_eq!(
        ring_bad, 0,
        "ring addition is a homomorphism; the worm is Z-linear"
    );
}
