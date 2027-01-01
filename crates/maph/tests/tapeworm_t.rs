//! The T-function worm: the resolution of the trilemma, and the thing the
//! Shor thread was actually asking for — nonlinearity that keeps the state
//! small (one word per register, not 2^K amplitudes).
//!
//! The three properties the worm has been hunting:
//!   1. **a permutation** (reversible at the fine level),
//!   2. **non-additive** (a genuinely new law, nonlinear in the bit frame),
//!   3. **renormalizing** (it descends exactly down the dyadic tower).
//!
//! The obstruction measured in `tapeworm_mixed.rs` was that the two twists
//! each lost one: the square twist `c²` descended but was not a permutation;
//! the rotation twist was a permutation at K=4 but broke the tower.
//!
//! The way out is the *triangular* map (a T-function): bit `k` of the output
//! depends only on bits `< k` of the input. Then:
//!   - triangular + diagonal 1 => a permutation (every K), and
//!   - triangular => it descends mod 2^{K-1} (the tower), and
//!   - `AND` of bits is quadratic, so it is not F2-additive (the new law).
//!
//! The worm: `T(c) = α·c ⊕ ((c & (c << 1)) << 1)` mod 2^K with α = 1+2i,
//! the twist having the extra `<< 1` so its bit `k` sees only bits `< k`
//! (the twist alone would otherwise flip the diagonal). Measured at K=4:
//!   - permutation at K = 3, 4, 5, 6, 7;
//!   - ring-additivity fails 53,696 / 65,536 pairs;
//!   - XOR-additivity fails 55,488 / 65,536 pairs;
//!   - `T(c) mod 2^{K-1} == T_{K-1}(c mod 2^{K-1})` for every state (tower);
//!   - cycles: 24 × 8, 12 × 4, 6 × 2, 4 fixed points.
//!
//! No amplitudes, no 2^K-state register: one word in, one word out, and the
//! bits that are dropped at the tower's floor neither explode the state nor
//! destroy the law.

type G = (i64, i64);

fn gmul(x: G, y: G) -> G {
    (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0)
}
fn gxor(x: G, y: G) -> G {
    (x.0 ^ y.0, x.1 ^ y.1)
}
fn gmod(x: G, m: i64) -> G {
    (x.0.rem_euclid(m), x.1.rem_euclid(m))
}
fn states(k: u32) -> Vec<G> {
    let m = 1i64 << k;
    (0..m).flat_map(|a| (0..m).map(move |b| (a, b))).collect()
}

/// The triangular twist: `((c & (c << 1)) << 1)`, per Gaussian coordinate.
fn t_twist(c: G, m: i64) -> G {
    (((c.0 & (c.0 << 1)) << 1) % m, ((c.1 & (c.1 << 1)) << 1) % m)
}

fn t_worm(c: G, k: u32) -> G {
    let m = 1i64 << k;
    let p = gmod(gmul(c, (1, 2)), m);
    gxor(p, t_twist(c, m))
}

#[test]
fn the_t_worm_is_a_permutation_at_every_k() {
    for k in 3..=7u32 {
        let st = states(k);
        let img: std::collections::BTreeSet<G> = st.iter().map(|&c| t_worm(c, k)).collect();
        assert_eq!(
            img.len(),
            st.len(),
            "k={k}: the T-function worm must be a permutation"
        );
    }
}

#[test]
fn the_t_worm_is_nonlinear_in_both_ways() {
    let k = 4u32;
    let m = 16i64;
    let st = states(k);
    let (mut ring_bad, mut xor_bad) = (0u32, 0u32);
    for &s in &st {
        for &t in &st {
            let lhs = t_worm(gmod((s.0 + t.0, s.1 + t.1), m), k);
            let ts = t_worm(s, k);
            let tt = t_worm(t, k);
            if lhs != gmod((ts.0 + tt.0, ts.1 + tt.1), m) {
                ring_bad += 1;
            }
            if t_worm(gxor(s, t), k) != gxor(ts, tt) {
                xor_bad += 1;
            }
        }
    }
    assert_eq!(ring_bad, 53_696);
    assert_eq!(xor_bad, 55_488);
    assert_eq!(st.len() * st.len(), 65_536);
}

#[test]
fn the_t_worm_renormalizes_exactly() {
    let k = 4u32;
    let m = 16i64;
    for c in states(k) {
        let big = t_worm(c, k);
        let small = t_worm((c.0 % 8, c.1 % 8), k - 1);
        assert_eq!(
            (big.0 % 8, big.1 % 8),
            small,
            "the twist is triangular, so mod 8 commutes: the tower descends"
        );
    }
    // and the twist really is quadratic: the AND of two bits, not a linear map
    let and_only = |x: i64| ((x & (x << 1)) << 1) & 15;
    assert_eq!(and_only(0b0011), 0b0100);
    assert_eq!(and_only(0b0111), 0b1100);
}

#[test]
fn the_t_worm_cycle_structure_is_a_small_belt() {
    let k = 4u32;
    let st = states(k);
    let mut seen = std::collections::BTreeSet::new();
    let mut cycles: Vec<u32> = Vec::new();
    for &s in &st {
        if seen.contains(&s) {
            continue;
        }
        let mut len = 0u32;
        let mut u = s;
        while seen.insert(u) {
            u = t_worm(u, k);
            len += 1;
        }
        cycles.push(len);
    }
    let count = |n: u32| cycles.iter().filter(|&&l| l == n).count();
    assert_eq!((count(8), count(4), count(2), count(1)), (24, 12, 6, 4));
    assert_eq!(cycles.len(), 46);
}
