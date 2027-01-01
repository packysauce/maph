//! The mixed tapeworm: the rule stops being a ring homomorphism.
//!
//! Take the Gaussian block worm (α = 1+2i, or a twisted α) and XOR a bit-level
//! twist into it — the digit algebra and the carry algebra finally talk:
//!
//! * **the square twist** `T(c) = α·c ⊕ c² (mod 2^K)` (α = 1+2i): not additive
//!   in either algebra (ring additivity fails on 3392/4096 pairs at K=3, XOR
//!   additivity on 3072/4096; 60800 and 59712 at K=4), **not a permutation**,
//!   but it still descends one level exactly at every state — the tower
//!   survives because c² is a polynomial (a quotient-compatible twist).
//! * **the rotation twist** `T(c) = α·c ⊕ rot₂(c) (mod 2^K)` (α = 1+4i,
//!   rot₂ = each coordinate's bits rotated left by 2): **a permutation at
//!   K = 4** (the only K up to 7 where it is), ring failures 61572/65536, XOR
//!   failures 39936/65536, cycle structure = thirty 8-cycles, three 4-cycles,
//!   one 2-cycle, two fixed points. And it **breaks the tower**: 240 of 256
//!   states disagree with the one-level-smaller rule, and every one of the 64
//!   MSB coarse classes splits (max spread 4) — the dropped bits come back
//!   into the top (a rotation is not a quotient map).
//!
//! So: the twist that renormalizes stays reversible-ish (poly) but dies as a
//! permutation; the twist that permutes (rotate the dropped bits back to the
//! top) kills the tower. That is the trade the complex binary has to pay at
//! the first step past the ring.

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
fn rot(x: i64, r: u32, k: u32) -> i64 {
    let m = 1i64 << k;
    ((x << r) | (x >> (k - r))) & (m - 1)
}
fn states(k: u32) -> Vec<G> {
    let m = 1i64 << k;
    (0..m).flat_map(|a| (0..m).map(move |b| (a, b))).collect()
}

fn square_twist(c: G, k: u32) -> G {
    let m = 1i64 << k;
    let p = gmod(gmul(c, (1, 2)), m);
    let q = gmod(gmul(c, c), m);
    gxor(p, q)
}

fn rotation_twist(c: G, k: u32) -> G {
    let m = 1i64 << k;
    let p = gmod(gmul(c, (1, 4)), m);
    let s = (rot(c.0, 2, k), rot(c.1, 2, k));
    gxor(p, s)
}

#[test]
fn the_square_twist_keeps_the_tower_but_is_not_a_permutation() {
    let k = 3u32;
    let m = 1i64 << k;
    let st = states(k);
    let img: std::collections::BTreeSet<G> = st.iter().map(|&c| square_twist(c, k)).collect();
    assert!(
        img.len() < st.len(),
        "the square twist must collide (not a permutation)"
    );

    let (mut ring_bad, mut xor_bad) = (0u32, 0u32);
    for &s in &st {
        for &t in &st {
            let add = gmod((s.0 + t.0, s.1 + t.1), m);
            let lhs = square_twist(add, k);
            let ts = square_twist(s, k);
            let tt = square_twist(t, k);
            if lhs != gmod((ts.0 + tt.0, ts.1 + tt.1), m) {
                ring_bad += 1;
            }
            if square_twist(gxor(s, t), k) != gxor(ts, tt) {
                xor_bad += 1;
            }
        }
    }
    assert_eq!(ring_bad, 3392);
    assert_eq!(xor_bad, 3072);
    assert_eq!(st.len() * st.len(), 4096);

    // K=4 numbers
    let st4 = states(4);
    let m4 = 16i64;
    let (mut rb, mut xb) = (0u32, 0u32);
    for &s in &st4 {
        for &t in &st4 {
            let lhs = square_twist(gmod((s.0 + t.0, s.1 + t.1), m4), 4);
            let ts = square_twist(s, 4);
            let tt = square_twist(t, 4);
            if lhs != gmod((ts.0 + tt.0, ts.1 + tt.1), m4) {
                rb += 1;
            }
            if square_twist(gxor(s, t), 4) != gxor(ts, tt) {
                xb += 1;
            }
        }
    }
    assert_eq!(rb, 60_800);
    assert_eq!(xb, 59_712);

    // the tower survives: T_4(c) mod 8 == T_3(c mod 8), every state
    for &c in &st4 {
        let big = square_twist(c, 4);
        let small = square_twist((c.0 % 8, c.1 % 8), 3);
        assert_eq!((big.0 % 8, big.1 % 8), small);
    }
}

#[test]
fn the_rotation_twist_is_a_permutation_only_at_k4() {
    assert_eq!(
        states(4)
            .iter()
            .map(|&c| rotation_twist(c, 4))
            .collect::<std::collections::BTreeSet<G>>()
            .len(),
        256,
        "rotation twist must be a permutation at K=4"
    );
    for k in [5u32, 6] {
        let n = 1i64 << (2 * k);
        let img: std::collections::BTreeSet<G> =
            states(k).iter().map(|&c| rotation_twist(c, k)).collect();
        assert!(
            (img.len() as i64) < n,
            "K={k}: the rotation twist stops being a permutation"
        );
    }
}

#[test]
fn the_rotation_twist_mixes_both_algebras_and_breaks_the_tower() {
    let k = 4u32;
    let m = 16i64;
    let st = states(k);
    let (mut ring_bad, mut xor_bad) = (0u32, 0u32);
    for &s in &st {
        for &t in &st {
            let lhs = rotation_twist(gmod((s.0 + t.0, s.1 + t.1), m), k);
            let ts = rotation_twist(s, k);
            let tt = rotation_twist(t, k);
            if lhs != gmod((ts.0 + tt.0, ts.1 + tt.1), m) {
                ring_bad += 1;
            }
            if rotation_twist(gxor(s, t), k) != gxor(ts, tt) {
                xor_bad += 1;
            }
        }
    }
    assert_eq!(ring_bad, 61_572);
    assert_eq!(xor_bad, 39_936);

    // cycle structure: thirty 8-cycles, three 4-cycles, one 2-cycle, two fixed points
    let mut seen = std::collections::BTreeSet::new();
    let mut cycles = Vec::new();
    for &s in &st {
        if seen.contains(&s) {
            continue;
        }
        let mut len = 0u32;
        let mut u = s;
        while seen.insert(u) {
            u = rotation_twist(u, k);
            len += 1;
        }
        cycles.push(len);
    }
    let count = |n: u32| cycles.iter().filter(|&&l| l == n).count();
    assert_eq!((count(8), count(4), count(2), count(1)), (30, 3, 1, 2));
    assert_eq!(cycles.len(), 36);

    // the tower breaks: 240 of 256 states disagree with the one-level-smaller rule
    let mut desc_violations = 0u32;
    for &c in &st {
        let big = rotation_twist(c, 4);
        let small = rotation_twist((c.0 % 8, c.1 % 8), 3);
        if (big.0 % 8, big.1 % 8) != small {
            desc_violations += 1;
        }
    }
    assert_eq!(desc_violations, 240);

    // MSB-window: every one of the 64 coarse classes splits, max spread 4
    let mut split = 0u32;
    let mut max_spread = 0usize;
    for c in 0..8i64 {
        for d in 0..8i64 {
            let mut outs = std::collections::BTreeSet::new();
            for lo in 0..2i64 {
                for li in 0..2i64 {
                    let o = rotation_twist((c << 1 | lo, d << 1 | li), 4);
                    outs.insert((o.0 >> 1, o.1 >> 1));
                }
            }
            max_spread = max_spread.max(outs.len());
            if outs.len() > 1 {
                split += 1;
            }
        }
    }
    assert_eq!(split, 64);
    assert_eq!(max_spread, 4);
}
