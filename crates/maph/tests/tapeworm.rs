//! The tapeworm: one file, one worm.
//!
//! The whole lab lives here now: the real word and its towers, the Gaussian
//! and Eisenstein worms, the twists (square, rotation, T-function), the chart
//! (Morton word, Hilbert scoop path, the two rotors, the Redheffer collapse),
//! the machine (Busy Beaver TM, 2-tag chewing), and the Shor readout (coset
//! QFT in Z[ζ_M], phases, units, the sampler hill). Edit this file, run
//! `cargo test -p maph --test tapeworm`, commit, iterate.

use maph::analysis::error::levels_of;
use maph::analysis::redheffer::{divisor_chains, mertens, redheffer_det};
use maph::gauss::{Elem, Root};
use maph::number::tower::{coefficient_of, exponent_of, interleave};
use maph::pipeline::link::Links;
use maph::search::pivot::hilbert_index;
use maph::search::qft;

/// The kernel at the default storage width (`C = 512`).
fn coset_sum<const M: usize>(k: usize, r: usize, x0: usize) -> Elem<Root<M>> {
    qft::coset::<M, 512>(k, r, x0)
}
fn qft_sign<const M: usize>(z: &Elem<Root<M>>) -> Trit {
    qft::sign::<M, 512>(z)
}
fn transform<const M: usize>(b: &[Elem<Root<M>>; M]) -> [Elem<Root<M>>; M] {
    qft::transform::<M, 512>(b)
}
use maph::search::ternary::Trit;
use maph::structure::chart::{Chart, SQUARE_DIRECTIONS};
use maph::structure::triangular::{self, NEIGHBOURS, Triangular};
use std::f64::consts::PI;

const W: u32 = 16;

const MASK: u32 = (1 << W) - 1;

const N: u32 = 4;

const K: u32 = W - N;

fn msb(x: u32) -> u32 {
    x >> N
}

fn low(x: u32) -> u32 {
    x & ((1 << K) - 1)
}

fn rot(x: u32, k: u32) -> u32 {
    ((x << k) | (x >> (W - k))) & MASK
}

/// Rule A: the F2-linear shuffle. Rule B: the integer multiply.
fn a_rule(x: u32) -> u32 {
    x ^ ((x << 1) & MASK)
}

fn b_rule(x: u32) -> u32 {
    (3 * x) & MASK
}

/// Rule F: the triangular block worm — multiply the top block by 3, keep the
/// low N bits as they are.
fn f_rule(x: u32) -> u32 {
    (((3 * (x >> N)) & ((1 << K) - 1)) << N) | (x & ((1 << N) - 1))
}

#[test]
fn the_msb_window_is_not_a_hom() {
    for (name, f, spread) in [("A", a_rule as fn(u32) -> u32, 2u32), ("B", b_rule, 3)] {
        let mut split = 0u32;
        for c in 0..(1u32 << K) {
            let images: std::collections::BTreeSet<u32> =
                (0..(1u32 << N)).map(|l| msb(f((c << N) | l))).collect();
            if images.len() > 1 {
                split += 1;
            }
            assert!(
                images.len() <= spread as usize,
                "{name}: coarse class {c} has {} images, more than the {spread} the boundary can carry",
                images.len()
            );
        }
        assert_eq!(
            split,
            1 << K,
            "{name}: every coarse class should split (bits climb up), none stayed whole"
        );
    }
}

#[test]
fn the_low_quotient_descends_exactly() {
    for (name, f) in [("A", a_rule as fn(u32) -> u32), ("B", b_rule)] {
        for x in 0..(1u32 << W) {
            let lhs = low(f(x));
            let rhs = f(low(x)) & ((1 << K) - 1);
            assert_eq!(lhs, rhs, "{name}: mod 2^K did not commute at x = {x}");
        }
    }
}

#[test]
fn the_block_worm_descends_and_is_nonlinear() {
    // bijective: 3 is odd, so the top block map is a permutation
    let mut seen = vec![false; 1 << W];
    for x in 0..(1u32 << W) {
        let y = f_rule(x) as usize;
        assert!(!seen[y], "F is not injective at {x}");
        seen[y] = true;
    }

    // descends under >> N: for a coarse class, every lift agrees
    for c in 0..(1u32 << K) {
        let target = (3 * c) & ((1 << K) - 1);
        for l in 0..(1u32 << N) {
            assert_eq!(
                msb(f_rule((c << N) | l)),
                target,
                "F's coarse image is not a function of the coarse class"
            );
        }
    }

    // nonlinear over F2: carries inside the 12-bit block
    let mut violations = 0u32;
    for c in 0..(1u32 << K) {
        for d in 0..(1u32 << K) {
            let lhs = (3 * (c ^ d)) & ((1 << K) - 1);
            let rhs = ((3 * c) ^ (3 * d)) & ((1 << K) - 1);
            if lhs != rhs {
                violations += 1;
            }
        }
    }
    assert_eq!(
        violations, 15_925_272,
        "the coarse rule 3c mod 2^K should fail additivity on 15,925,272 of the 16,777,216 pairs"
    );
    assert_eq!(
        (1u32 << (2 * K)) - violations,
        851_944,
        "the pairs that agree are the carry-free ones — the count is part of the receipt"
    );
    assert_eq!((3 * (1u32 ^ 2)) & ((1 << K) - 1), 9);
    assert_eq!(((3 * 1) ^ (3 * 2)) & ((1 << K) - 1), 5);
}

#[test]
fn the_tower_is_the_same_worm_at_every_scale() {
    for w in [16u32, 12, 8, 4] {
        let k = w - N;
        let mut seen = vec![false; 1 << k];
        for c in 0..(1u32 << k) {
            let y = ((3 * c) & ((1 << k) - 1)) as usize;
            assert!(!seen[y], "W={w}: 3c mod 2^{k} is not a permutation");
            seen[y] = true;
        }
    }
}

#[test]
fn two_bases_do_not_commute() {
    let ta = |x: u32| x & !((1 << N) - 1);
    let tb = |x: u32| rot(ta(rot(x, W - N)), W - N);
    let mut differ = 0u32;
    let mut exhaust_differ = 0u32;
    let exa = |x: u32| x & ((1 << N) - 1);
    let exb = |x: u32| rot(ta(x), W - N) & ((1 << N) - 1);
    for x in 0..(1u32 << W) {
        if ta(tb(x)) != tb(ta(x)) {
            differ += 1;
        }
        if exa(x) != exb(x) {
            exhaust_differ += 1;
        }
    }
    assert_eq!(differ, 65280);
    assert_eq!(exhaust_differ, 61440);
}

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

fn gxor(x: G, y: G) -> G {
    (x.0 ^ y.0, x.1 ^ y.1)
}

fn gmod(x: G, m: i64) -> G {
    (x.0.rem_euclid(m), x.1.rem_euclid(m))
}

fn grot(x: i64, r: u32, k: u32) -> i64 {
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
    let s = (grot(c.0, 2, k), grot(c.1, 2, k));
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

fn manhattan(a: (u32, u32), b: (u32, u32)) -> u32 {
    (a.0 as i64 - b.0 as i64).unsigned_abs() as u32
        + (a.1 as i64 - b.1 as i64).unsigned_abs() as u32
}

#[test]
fn the_word_is_the_morton_interleave() {
    assert_eq!(Links::word(5, 9), interleave(5, 9));
    assert_eq!(Triangular::<16>::word(5, 9), interleave(5, 9));
    for x in 0..8usize {
        for y in 0..8usize {
            assert_eq!(Links::word(x, y), interleave(x as u32, y as u32));
            let w = interleave(x as u32, y as u32);
            assert_eq!(
                coefficient_of(w),
                x as u32,
                "the real stride is the even bits"
            );
            assert_eq!(
                exponent_of(w),
                y as u32,
                "the imaginary stride is the odd bits"
            );
            assert_eq!(Links::site(w), (x, y));
            assert_eq!(Triangular::<16>::site(w), (x, y));
        }
    }
    // on the 256-side square torus the round trip is exact at the wrap
    let w = Links::word(200, 17);
    assert_eq!(Links::site(w), (200, 17));
}

#[test]
fn lil_wormy_scoots_in_the_word_domain() {
    for x in 0..4usize {
        for y in 0..4usize {
            let w = Links::word(x, y);
            for dir in 0..4usize {
                let (nx, ny) = Links::neighbour(x, y, dir);
                assert_eq!(Links::step(w, dir), Links::word(nx, ny));
            }
            let wh = Triangular::<16>::word(x, y);
            for dir in 0..6usize {
                let (nx, ny) = Triangular::<16>::neighbour(x, y, dir);
                assert_eq!(
                    Triangular::<16>::step(wh, dir),
                    Triangular::<16>::word(nx, ny)
                );
            }
        }
    }
    // the step wraps at the torus edge
    assert_eq!(Links::step(Links::word(255, 0), 0), Links::word(0, 0));
}

#[test]
fn the_rotors_are_the_two_rings() {
    // square: the four directions are the quarter-turn orbit of (1, 0)
    let quarter = |x: i32, y: i32| (-y, x); // the Gaussian ×i
    for k in 0..4usize {
        let mut v = (1i32, 0i32);
        for _ in 0..k {
            v = quarter(v.0, v.1);
        }
        assert_eq!(v, (SQUARE_DIRECTIONS[k % 4].0, SQUARE_DIRECTIONS[k % 4].1));
    }
    // hex: the six directions are the sixtieth-turn orbit of (1, 0)
    for k in 0..6usize {
        let mut v = (1i32, 0i32);
        for _ in 0..k {
            v = triangular::turn(v.0, v.1);
        }
        assert_eq!(v, (NEIGHBOURS[k % 6].0, NEIGHBOURS[k % 6].1));
    }
    // the two rings' colour bookkeeping: 16 ≡ 1 (mod 3) so the hex chart twists,
    // 18 ≡ 0 (mod 3) so it closes
    assert!(!Triangular::<16>::colour_closes());
    assert_eq!(Triangular::<16>::twist(), 1);
    assert!(Triangular::<18>::colour_closes());
    assert_eq!(Triangular::<18>::twist(), 0);
    // 120° is the colour-preserving turn
    assert_eq!(triangular::turn_third(1, 0), (-1, 1));
}

#[test]
fn the_hilbert_curve_is_the_scoop_path() {
    for bits in [3u32, 4] {
        let n = 1u32 << bits;
        let total = (n * n) as usize;
        let mut by_index = vec![(0u32, 0u32); total];
        let mut seen = vec![false; total];
        for x in 0..n {
            for y in 0..n {
                let d = hilbert_index(x, y, bits) as usize;
                assert!(!seen[d], "bits={bits}: index {d} repeats");
                seen[d] = true;
                by_index[d] = (x, y);
                // the top base-4 digit is the quadrant code
                let rx = x >> (bits - 1);
                let ry = y >> (bits - 1);
                assert_eq!((d as u32) >> (2 * bits - 2), (3 * rx) ^ ry);
            }
        }
        // consecutive indices are 4-neighbours: the path scoots, never jumps
        for d in 0..total - 1 {
            assert_eq!(
                manhattan(by_index[d], by_index[d + 1]),
                1,
                "bits={bits}: hilbert {d} -> {} is not a neighbour step",
                d + 1
            );
        }
    }
}

#[test]
fn the_redheffer_collapse_is_the_tower_at_its_levels() {
    for n in 1..=64usize {
        let chains = divisor_chains(n);
        assert_eq!(
            chains.len(),
            levels_of(n) + 1,
            "n={n}: the n-sized matrix collapses to levels_of(n) + 1 chains"
        );
        assert_eq!(redheffer_det(n), mertens(n), "det(R_{n}) = M({n})");
    }
    assert_eq!(mertens(10), -1);
    assert_eq!(mertens(100), 1);
    assert_eq!(mertens(1_000), 2);
    // the worm's own tower has the same count: the moduli 2^K, 2^{K-1}, ..., 1
    // are levels_of(2^K) + 1 = K + 1 rungs
    for k in 1..=6u32 {
        let rungs = (0..=k).count();
        assert_eq!(rungs, levels_of(1usize << k) + 1, "k={k}");
    }
}

#[test]
fn the_lil_worm_returns_after_one_hilbert_lap() {
    // the rotation twist T(c) = (1+4i)·c ⊕ rot2(c) mod 16: every cycle length
    // (8, 4, 2, 1) divides 256, so 256 steps of it are the identity.
    let gmul = |x: (i64, i64), y: (i64, i64)| -> (i64, i64) {
        (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0)
    };
    let rot = |x: i64| -> i64 {
        let m = 16i64;
        ((x << 2) | (x >> 2)) & (m - 1)
    };
    let t = |c: (i64, i64)| -> (i64, i64) {
        let p = gmul(c, (1, 4));
        let p = (p.0.rem_euclid(16), p.1.rem_euclid(16));
        (p.0 ^ rot(c.0), p.1 ^ rot(c.1))
    };
    // walk the 256-site Hilbert loop of the 16×16 torus: site order is the
    // Hilbert index — and the state advances once per site.
    let mut by_index = vec![(0u32, 0u32); 256];
    for x in 0..16u32 {
        for y in 0..16u32 {
            by_index[hilbert_index(x, y, 4) as usize] = (x, y);
        }
    }
    for d in 0..255usize {
        assert_eq!(manhattan(by_index[d], by_index[d + 1]), 1);
    }
    for start in [(1i64, 0i64), (3, 5), (0, 1), (15, 15)] {
        let mut z = start;
        for _ in 0..256 {
            z = t(z);
        }
        assert_eq!(z, start, "the worm did not come back after the lap");
    }
}

const RING: usize = 256;

const BLANK: u8 = 0;

const INK: u8 = 1;

const HALT: u8 = 3;

/// `table[q][symbol] = (write, move (+1 right, −1 left), next state)`.
type Table = [[(u8, i8, u8); 2]; 3];

struct Worm {
    tape: [u8; RING],
    head: usize,
    state: u8,
    steps: u32,
}

impl Worm {
    fn new() -> Self {
        Worm {
            tape: [BLANK; RING],
            head: RING / 2,
            state: 0, // A
            steps: 0,
        }
    }
    fn run(&mut self, table: &Table, limit: u32) -> u8 {
        while self.state != HALT && self.steps < limit {
            let s = self.tape[self.head] as usize;
            let (w, mv, next) = table[self.state as usize][s];
            self.tape[self.head] = w;
            self.head = (self.head as i32 + mv as i32).rem_euclid(RING as i32) as usize;
            self.state = next;
            self.steps += 1;
        }
        self.state
    }
    fn ones(&self) -> usize {
        self.tape.iter().filter(|&&v| v == INK).count()
    }
}

#[test]
fn the_worm_is_a_turing_machine_busy_beaver_2() {
    // A0→1RB, A1→1LB, B0→1LA, B1→1RH
    let table: Table = [
        [(1, 1, 1), (1, -1, 1)],
        [(1, -1, 0), (1, 1, HALT)],
        [(0, 0, 0); 2],
    ];
    let mut w = Worm::new();
    assert_eq!(w.run(&table, 100), HALT);
    assert_eq!(w.steps, 6);
    assert_eq!(w.ones(), 4);
    // ones at −2..=+1 around the start, head back at the start
    let h = RING / 2;
    for d in [-2i32, -1, 0, 1] {
        assert_eq!(w.tape[(h as i32 + d) as usize], INK, "one at {d}");
    }
    assert_eq!(w.head, h);
}

#[test]
fn the_worm_is_a_turing_machine_busy_beaver_3() {
    // A0→1RB, A1→1RH, B0→0RC, B1→1RB, C0→1LC, C1→1LA
    let table: Table = [
        [(1, 1, 1), (1, 1, HALT)],
        [(0, 1, 2), (1, 1, 1)],
        [(1, -1, 2), (1, -1, 0)],
    ];
    let mut w = Worm::new();
    assert_eq!(w.run(&table, 100), HALT);
    assert_eq!(w.steps, 14);
    assert_eq!(w.ones(), 6);
    let h = RING / 2;
    for d in -1i32..=4 {
        assert_eq!(w.tape[(h as i32 + d) as usize], INK, "one at {d}");
    }
    assert_eq!(w.head, h + 2);
    assert_eq!(w.tape[h + 5], BLANK);
}

/// One 2-tag step: read the head symbol, delete it and the next, excrete the
/// appendant at the tail. Halts when fewer than two symbols remain.
fn tag_step(tape: &mut Vec<u8>, rules: &[&[u8]; 2]) {
    let s = tape[0] as usize;
    tape.drain(0..2);
    tape.extend_from_slice(rules[s]);
}

#[test]
fn the_worm_chews_its_own_tape() {
    // rules: 0 → 101, 1 → 0
    let rules: [&[u8]; 2] = [&[1, 0, 1], &[0]];
    let mut tape = vec![0u8, 1];
    let mut steps = 0u32;
    while tape.len() >= 2 && steps < 100 {
        tag_step(&mut tape, &rules);
        steps += 1;
    }
    assert_eq!(steps, 3);
    assert_eq!(tape, vec![0]);
    assert!(tape.len() < 2, "the worm halted by running out of tape");
}

#[test]
fn the_tape_is_the_chart_hilbert_scoop_path() {
    // cell d <-> chart site at Hilbert index d on the 16x16 torus; every
    // consecutive pair is a 4-neighbour; every cell's address is the Morton word
    let mut by_index = vec![(0u32, 0u32); 256];
    for x in 0..16u32 {
        for y in 0..16u32 {
            by_index[hilbert_index(x, y, 4) as usize] = (x, y);
        }
    }
    for d in (0..256).map(|d| by_index[d]) {
        let word = Links::word(d.0 as usize, d.1 as usize);
        assert_eq!(
            word,
            interleave(d.0, d.1),
            "the cell's address is the complex-binary word"
        );
        assert_eq!(Links::site(word), (d.0 as usize, d.1 as usize));
    }
    for d in 0..255 {
        let (ax, ay) = by_index[d];
        let (bx, by) = by_index[d + 1];
        let man = (ax as i32 - bx as i32).abs() + (ay as i32 - by as i32).abs();
        assert_eq!(
            man,
            1,
            "cell {d} and {} are not neighbours on the chart",
            d + 1
        );
    }
}

fn zero<const M: usize>() -> Elem<Root<M>> {
    Elem::<Root<M>>::zero()
}

#[test]
fn the_divisible_coset_is_a_presence_mask_times_a_phase_ladder() {
    // M = 8, r | 8, every coset offset
    for r in [1usize, 2, 4] {
        for x0 in 0..r {
            for k in 0..8usize {
                let got = coset_sum::<8>(k, r, x0);
                let want = if (r * k) % 8 == 0 {
                    Elem::<Root<8>>::root((x0 * k) % 8).scale((8 / r) as i64)
                } else {
                    zero::<8>()
                };
                assert!(got == want, "M=8 r={r} x0={x0} k={k}");
            }
        }
    }
    // the support is a subcube: k with M/r | k; the low log2(M/r) bits vanish
    for r in [1usize, 2, 4] {
        for k in 0..8usize {
            let support = coset_sum::<8>(k, r, 0) != zero::<8>();
            assert_eq!(support, k % (8 / r) == 0, "support is the subcube M/r | k");
        }
    }
    // M = 16: the ladder signs/units line up the same way
    for r in [2usize, 4, 8] {
        for x0 in 0..r {
            for k in 0..16usize {
                let got = coset_sum::<16>(k, r, x0);
                let want = if (r * k) % 16 == 0 {
                    Elem::<Root<16>>::root((x0 * k) % 16).scale((16 / r) as i64)
                } else {
                    zero::<16>()
                };
                assert!(got == want, "M=16 r={r} x0={x0} k={k}");
            }
        }
    }
}

#[test]
fn the_presence_bit_is_the_cycle_closure() {
    // the walker: e starts 0, add ζ^e, step e by rk mod M; the sum is rational
    // exactly when the walk closes: Some(M/r) if it closed, Some(0) if not.
    let m = 16usize;
    for r in [1usize, 2, 4, 8] {
        for k in 0..m {
            let mut acc = Elem::<Root<16>>::zero();
            let mut e = 0usize;
            for _ in 0..(m / r) {
                acc = acc.add(&Elem::<Root<16>>::root(e));
                e = (e + r * k) % m;
            }
            let closed = (r * k) % m == 0;
            let rational = acc.as_rational();
            if closed {
                assert_eq!(
                    rational,
                    Some((m / r) as i64),
                    "r={r} k={k}: the cycle closed"
                );
            } else {
                assert_eq!(
                    rational,
                    Some(0),
                    "r={r} k={k}: the cycle summed to zero exactly"
                );
                assert!(
                    acc == zero::<16>(),
                    "not merely rational-zero: the ring element is 0"
                );
            }
        }
    }
}

#[test]
fn the_non_dividing_coset_is_shors_peaked_distribution() {
    // M = 8, r = 3: the coset {0, 3, 6}; |F(k)|² = F̄F
    let sq = |k: usize, x0: usize| -> Elem<Root<8>> {
        let f = coset_sum::<8>(k, 3, x0);
        f.conjugate().multiply(&f)
    };
    for x0 in [0usize, 1] {
        // k = 0: |F|² = 9, rational
        assert_eq!(sq(0, x0).as_rational(), Some(9));
        // k = 2, 4, 6: |F|² = 1
        for k in [2usize, 4, 6] {
            assert_eq!(sq(k, x0).as_rational(), Some(1), "x0={x0} k={k}");
        }
        // k = 1, 7: |F|² = 3 − 2√2  (√2 = ζ + ζ^{-1} = ζ − ζ³)
        let three_minus = Elem::<Root<8>>::one()
            .scale(3)
            .add(&Elem::<Root<8>>::root(1).scale(-2))
            .add(&Elem::<Root<8>>::root(3).scale(2));
        for k in [1usize, 7] {
            assert!(sq(k, x0) == three_minus, "x0={x0} k={k}");
            assert_eq!(
                sq(k, x0).as_rational(),
                None,
                "the magnitude is irrational: 3−2√2"
            );
        }
        // k = 3, 5: |F|² = 3 + 2√2  (the peak)
        let three_plus = Elem::<Root<8>>::one()
            .scale(3)
            .add(&Elem::<Root<8>>::root(1).scale(2))
            .add(&Elem::<Root<8>>::root(3).scale(-2));
        for k in [3usize, 5] {
            assert!(sq(k, x0) == three_plus, "x0={x0} k={k}");
        }
    }
    // the peak k = 3 gives 3/8; its continued fraction recovers r = 3
    let (mut num, mut den) = (3i64, 8i64);
    let (mut p_prev, mut q_prev, mut p_cur, mut q_cur) = (0i64, 1i64, 1i64, 0i64);
    let mut denominators = Vec::new();
    while den != 0 {
        let a = num / den;
        let (p_next, q_next) = (a * p_cur + p_prev, a * q_cur + q_prev);
        denominators.push(q_next);
        p_prev = p_cur;
        q_prev = q_cur;
        p_cur = p_next;
        q_cur = q_next;
        let rem = num - a * den;
        num = den;
        den = rem;
    }
    assert!(
        denominators.contains(&3),
        "continued fractions of 3/8 hit denominator 3: {denominators:?}"
    );
}

#[test]
fn the_log_phase_is_the_exponent() {
    // ζ^a · ζ^b = ζ^{a+b mod M}: the log-phase is additive
    for a in 0..8usize {
        for b in 0..8usize {
            let lhs = Elem::<Root<8>>::root(a).multiply(&Elem::<Root<8>>::root(b));
            assert!(lhs == Elem::<Root<8>>::root((a + b) % 8));
        }
    }
    // the phase ladder's log is a straight line: k ↦ x0·k mod M
    for x0 in 0..8usize {
        for k in 0..8usize {
            let phase = Elem::<Root<8>>::root((x0 * k) % 8);
            assert!(phase == Elem::<Root<8>>::root(x0 * k % 8));
            // and the log of the product is the sum of the logs
            let prod = Elem::<Root<8>>::root((x0 * k) % 8).multiply(&Elem::<Root<8>>::root(0));
            assert!(prod == phase);
        }
    }
}

#[test]
fn the_shift_is_a_phase_ramp() {
    // the shift theorem: F_{x0}(k) = ζ^{x0k} F_0(k) for every r and k
    for r in [1usize, 2, 4] {
        for x0 in 0..r {
            for k in 0..8usize {
                let lhs = coset_sum::<8>(k, r, x0);
                let ramp = Elem::<Root<8>>::root((x0 * k) % 8);
                let rhs = ramp.multiply(&coset_sum::<8>(k, r, 0));
                assert!(lhs == rhs, "M=8 r={r} x0={x0} k={k}");
            }
        }
    }
    for r in [2usize, 4, 8] {
        for x0 in 0..r {
            for k in 0..16usize {
                let lhs = coset_sum::<16>(k, r, x0);
                let ramp = Elem::<Root<16>>::root((x0 * k) % 16);
                let rhs = ramp.multiply(&coset_sum::<16>(k, r, 0));
                assert!(lhs == rhs, "M=16 r={r} x0={x0} k={k}");
            }
        }
    }
}

#[test]
fn the_walsh_hadamard_takes_a_subspace_to_its_annihilator() {
    let dim = 8usize; // F₂³
    let mut subspaces = 0u32;
    for s in 0u32..(1 << dim) {
        if s & 1 == 0 {
            continue; // 0 must be in a subspace
        }
        let members: Vec<usize> = (0..dim).filter(|&x| (s >> x) & 1 == 1).collect();
        // closure under XOR
        let mut closed = true;
        'outer: for &a in &members {
            for &b in &members {
                if (s >> (a ^ b)) & 1 == 0 {
                    closed = false;
                    break 'outer;
                }
            }
        }
        if !closed {
            continue;
        }
        subspaces += 1;
        for k in 0..dim {
            let mut sum = 0i64;
            for &x in &members {
                let sign = if (x & k).count_ones() % 2 == 0 { 1 } else { -1 };
                sum += sign;
            }
            let dual = members.iter().all(|&x| (x & k).count_ones() % 2 == 0);
            let want = if dual { members.len() as i64 } else { 0 };
            assert_eq!(sum, want, "subspace mask {s:#x}, k={k}");
            // the "not 0" bit is the whole state: the coefficients are only
            // |S| (on the dual) or 0 (off it)
            assert!(sum == 0 || sum == members.len() as i64);
        }
    }
    assert_eq!(subspaces, 16, "F₂³ has 1 + 7 + 7 + 1 = 16 subspaces");
}

fn u_mul(a: &[i128], b: &[i128]) -> Vec<i128> {
    let d = a.len();
    let mut r = vec![0i128; 2 * d - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            r[i + j] += x * y;
        }
    }
    for k in ((d)..(2 * d - 1)).rev() {
        let c = r[k];
        r[k - d] -= c;
        r[k] = 0;
    }
    r.truncate(d);
    r
}

fn u_add(a: &[i128], b: &[i128]) -> Vec<i128> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

/// `σ_a`: `ζ → ζ^a` (pow k ↦ (k·a) mod M, reduced by ζ^{M/2} = −1).
fn u_galois(a: &[i128], aa: usize, m: usize) -> Vec<i128> {
    let d = a.len();
    let mut out = vec![0i128; d];
    for k in 0..d {
        let e = (k * aa) % m;
        if e < d {
            out[e] += a[k];
        } else {
            out[e - d] -= a[k];
        }
    }
    out
}

fn u_conj(a: &[i128], m: usize) -> Vec<i128> {
    u_galois(a, m - 1, m)
}

fn u_zpow(e: usize, m: usize) -> Vec<i128> {
    let d = m / 2;
    let e = e % m;
    let mut v = vec![0i128; d];
    if e < d {
        v[e] = 1;
    } else {
        v[e - d] = -1;
    }
    v
}

fn u_coset_sum(k: usize, r: usize, m: usize) -> Vec<i128> {
    let mut acc = vec![0i128; m / 2];
    let mut x = 0usize;
    while x < m {
        acc = u_add(&acc, &u_zpow((x * k) % m, m));
        x += r;
    }
    acc
}

/// The field u_norm: `Π_{a odd} σ_a(x)` (M even: the Galois group is the odd a).
fn u_norm(a: &[i128], m: usize) -> i128 {
    let d = m / 2;
    let mut prod = vec![0i128; d];
    prod[0] = 1;
    let mut aa = 1usize;
    while aa < m {
        prod = u_mul(&prod, &u_galois(a, aa, m));
        aa += 2;
    }
    assert!(
        prod[1..].iter().all(|&v| v == 0),
        "the u_norm of a rational element must be rational"
    );
    prod[0]
}

#[test]
fn the_spectrum_of_a_shor_coset_is_2_units() {
    for m in [8usize, 16] {
        for r in 1..m {
            let j = (0..m).filter(|x| x % r == 0).count() as i128;
            for k in 0..m {
                let f = u_coset_sum(k, r, m);
                let sq = u_mul(&f, &u_conj(&f, m));
                if sq.iter().all(|&v| v == 0) {
                    continue;
                }
                if (r * k) % m == 0 {
                    // the aligned (subgroup) frequency: F = J, a plain integer
                    assert_eq!(sq[0], j * j, "m={m} r={r} k={k}: aligned value is J²");
                    assert!(sq[1..].iter().all(|&v| v == 0));
                } else {
                    let nm = u_norm(&sq, m).abs();
                    assert!(
                        nm > 0 && (nm as u128).is_power_of_two(),
                        "m={m} r={r} k={k}: u_norm {nm} is not a power of two"
                    );
                }
            }
        }
    }
}

fn sq<const M: usize>(k: usize, r: usize) -> Elem<Root<M>> {
    qft::squared_modulus::<M, 512>(k, r, 0)
}

/// Evaluate a real element of `Z[ζ_M]` (M a power of two, degree M/2) as f64.
fn value<const M: usize>(e: &Elem<Root<M>>) -> f64 {
    let d = M / 2;
    (0..d)
        .map(|k| e.coefficient(k) as f64 * (2.0 * PI * k as f64 / M as f64).cos())
        .sum()
}

fn check<const M: usize>(r: usize) {
    let j = (0..M).filter(|x| x % r == 0).count();
    // exact Parseval: Σ_k |F(k)|² = M·J
    let mut total = Elem::<Root<M>>::zero();
    for k in 0..M {
        total = total.add(&sq::<M>(k, r));
    }
    assert_eq!(
        total.as_rational(),
        Some((M * j) as i64),
        "M={M} r={r}: Parseval"
    );

    // the rounding sampler: s uniform in Z/r, k = round(sM/r)
    let mut counts = vec![0i64; M];
    for s in 0..r {
        let k = (2 * s * M + r) / (2 * r);
        counts[k.min(M - 1)] += 1;
    }

    // its support is strictly smaller than the exact support, and the exact
    // ring mass it zeroes is nonzero
    let mut off = Elem::<Root<M>>::zero();
    let mut zeroed_positive = 0u32;
    for k in 0..M {
        if counts[k] == 0 {
            let s = sq::<M>(k, r);
            if s != Elem::<Root<M>>::zero() {
                zeroed_positive += 1;
            }
            off = off.add(&s);
        }
    }
    if zeroed_positive > 0 {
        assert!(
            off != Elem::<Root<M>>::zero(),
            "M={M} r={r}: the zeroed mass must be nonzero when some positive coefficient is zeroed"
        );
    } else {
        // support coincides (the r near M cases): the weights still differ —
        // the TV band below is the witness
        assert!((0..M).all(|k| counts[k] > 0 || sq::<M>(k, r) == Elem::<Root<M>>::zero()));
    }

    // total variation, measured
    let denom = (M * j) as f64;
    let tv: f64 = 0.5
        * (0..M)
            .map(|k| (value(&sq::<M>(k, r)) / denom - counts[k] as f64 / r as f64).abs())
            .sum::<f64>();
    assert!(
        tv > 0.1 && tv < 0.3,
        "M={M} r={r}: TV {tv} out of the measured band"
    );
    println!(
        "M={M} r={r} J={j} rounding-sampler TV={tv:.4} (zeroed {zeroed_positive} positive coefficients)"
    );

    // the rejection-cost identity: acceptance 1/J
    let accept = (0..M)
        .map(|k| value(&sq::<M>(k, r)) / (j * j) as f64)
        .sum::<f64>()
        / M as f64;
    assert!(
        (accept - 1.0 / j as f64).abs() < 1e-12,
        "M={M} r={r}: acceptance must be 1/J"
    );
}

#[test]
fn the_rounding_sampler_is_not_the_distribution_and_rejection_costs_j() {
    for r in [3usize, 5, 6, 7] {
        check::<8>(r);
    }
    for r in [3usize, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15] {
        check::<16>(r);
    }
}

/// The winding number is the log base of the phase ladder: the closed coset
/// walk `e_j = j·rk mod M` takes `J` steps and makes `w = J·r·k/M` full turns
/// (an integer exactly when `M | rk`). The output word is
/// `Chart::word(w, e0)` = `tower::interleave(w, e0)`: the winding in the real
/// stride, the starting phase `x0·k mod M` in the imaginary one. So the third
/// discrete log: log-phase = exponent (base ζ), log-magnitude = valuation
/// (base 2), log-winding = the turn count (base = the ladder's step).
#[test]
fn the_winding_number_is_the_log_base_of_the_ladder() {
    for m in [8usize, 16] {
        for r in 1..m {
            let j = (0..m).filter(|x| x % r == 0).count();
            for x0 in 0..r {
                for k in 0..m {
                    if (r * k) % m != 0 {
                        continue;
                    }
                    let w = (j * r * k) / m;
                    assert_eq!(w * m, j * r * k, "the winding is the exact turn count");
                    let mut e = 0usize;
                    for _ in 0..j {
                        e = (e + r * k) % m;
                    }
                    assert_eq!(e, 0, "the closed ladder ends at exponent 0");
                    let e0 = (x0 * k) % m;
                    let word = interleave(w as u32, e0 as u32);
                    assert_eq!(coefficient_of(word) as usize, w);
                    assert_eq!(exponent_of(word) as usize, e0);
                }
            }
        }
    }
}

/// Linear systems over big structs: the Fourier matrix `F[x][y] = ζ_M^{xy}` is
/// a matrix whose entries are ring elements — the struct is `Elem<Root<M>>`,
/// 512 i64 coefficients wide, so every scalar is a "big ol struct". Its
/// inverse is `F̄/M`: `F·F̄ = M·I` exactly in Z[ζ_M] (Σ_t ζ^{t(x−y)} = M if
/// x ≡ y, else 0). So the linear solve over the struct ring is just the
/// conjugate transform and one division by M — the same 2-power denominator
/// the √2 story is made of — and the rows are the coset sums already measured.
#[test]
fn the_fourier_matrix_is_invertible_over_the_struct_ring() {
    fn check<const M: usize>() {
        for x in 0..M {
            for y in 0..M {
                let mut acc = Elem::<Root<M>>::zero();
                for t in 0..M {
                    let f_xt = Elem::<Root<M>>::root((x * t) % M);
                    let f_ty = Elem::<Root<M>>::root((t * y) % M).conjugate();
                    acc = acc.add(&f_xt.multiply(&f_ty));
                }
                if x == y {
                    assert_eq!(
                        acc.as_rational(),
                        Some(M as i64),
                        "F·F̄ on the diagonal is M"
                    );
                } else {
                    assert!(
                        acc == Elem::<Root<M>>::zero(),
                        "off-diagonal F·F̄ is exactly the zero struct (the cancellation)"
                    );
                }
            }
        }
    }
    check::<8>();
    check::<16>();
}

/// The conjugate on the real subfield is not the bar. `Z[√2]` is the quotient
/// `Z[x]/(x² − 2)` (the relation is the promise the root is a "future" of);
/// there complex conjugation is the identity — the nontrivial involution is
/// the Galois flip `√2 ↦ −√2`. On the Fourier spectrum the Galois `σ_a`
/// (`ζ ↦ ζ^a`, `a` odd) is a **frequency multiplier**: `σ_a(|F(k)|²) =
/// |F(a·k)|²`. The bar is the case `a = M−1` (`k ↦ −k`, fixed on `|F|²`
/// since it is real); the √2-flip is another unit — at M=8, `a = 3`
/// (`k ↦ 3k`), which swaps the pair `3 − 2√2 ↔ 3 + 2√2` (k = 1 ↔ 3).
#[test]
fn the_galois_conjugation_is_a_frequency_multiplier() {
    fn check<const M: usize>() {
        for r in [1usize, 2, 3, 5] {
            for a in (1..M).step_by(2) {
                for k in 0..M {
                    let lhs = sq::<M>(k, r).galois(a);
                    let rhs = sq::<M>((a * k) % M, r);
                    assert!(
                        lhs == rhs,
                        "M={M} r={r} a={a} k={k}: σ_a(|F(k)|²) must be |F(a·k)|²"
                    );
                }
            }
            // the bar (a = M−1): |F|² is real, so the conjugate is fixed
            for k in 0..M {
                let bar = sq::<M>(k, r).galois(M - 1);
                assert!(
                    bar == sq::<M>(k, r),
                    "M={M} r={r} k={k}: |F|² is fixed by the bar"
                );
            }
        }
    }
    check::<8>();
    check::<16>();
}

/// The peak is not a delta: its skirt is a Dirichlet kernel, and the
/// rounding sampler's error is the part of that skirt it throws away. A window
/// of `±w` integers around each peak, weighted by the exact local kernel
/// `|F(k)|²` (closed form, one `sin` per entry), is the "skirt sampler" and it
/// costs `O(w)` kernel values per draw — `s` is drawn uniformly from `0..r`
/// directly, no enumeration. Measured TV against the exact distribution:
/// w = 0 is the rounding sampler (0.18–0.29); w = 8 is already below 0.02 at
/// every (M, r) tried, including the worst case r = M−1 where the peaks are
/// one integer apart. So the skirt of the sampler is a 4-bit window, not a
/// wall: what remains isn't the readout's shape, it's holding `r`.
#[test]
fn the_dirichlet_skirt_is_a_short_window() {
    fn exact_p(m: usize, r: usize) -> (Vec<f64>, usize) {
        let j = (0..m).filter(|x| x % r == 0).count();
        let mut p = vec![0.0; m];
        for (k, pk) in p.iter_mut().enumerate() {
            let v = if (r * k) % m == 0 {
                (j * j) as f64
            } else {
                let a = PI * (r * k) as f64 / m as f64;
                let s = (j as f64 * a).sin() / a.sin();
                s * s
            };
            *pk = v / (m * j) as f64;
        }
        (p, j)
    }
    fn window_tv(m: usize, r: usize, p: &[f64], w: usize) -> f64 {
        let mut q = vec![0.0; m];
        for s in 0..r {
            let c = ((s * m) as f64 / r as f64).round() as usize;
            let idx: Vec<usize> = (0..=2 * w).map(|j| (c + m + j - w) % m).collect();
            let z: f64 = idx.iter().map(|&k| p[k]).sum();
            for &k in &idx {
                q[k] += p[k] / z / r as f64;
            }
        }
        0.5 * p.iter().zip(&q).map(|(a, b)| (a - b).abs()).sum::<f64>()
    }
    for (m, r) in [(8usize, 3usize), (16, 3), (16, 5), (16, 7), (16, 15)] {
        let (p, _) = exact_p(m, r);
        let tv0 = window_tv(m, r, &p, 0);
        let tv8 = window_tv(m, r, &p, 8);
        assert!(
            tv0 > 0.15,
            "M={m} r={r}: the rounding sampler is the w=0 window (got {tv0})"
        );
        assert!(
            tv8 < 0.02,
            "M={m} r={r}: an 8-wide skirt window should bring TV under 0.02 (got {tv8})"
        );
    }
}

/// Winding is the **lift** of a U(1) holonomy. A μ_M link field on the ring
/// carries an angle `e mod M`; the closed coset walk `e_t = t·d mod M`
/// (`d = rk`, `J` steps) has loop product `ζ^{Jd} = 1` — invisible to the
/// phase field. What survives is the integer lift `J·d = w·M`: the degree of
/// the map `S¹ → U(1)`, the element of `π₁(U(1)) = Z`. Gauge transforms
/// (`e_t → e_t + g(e_{t+1}) − g(e_t)` with `g` integer-valued) telescope
/// around the closed walk, so the lift `w` is gauge-invariant. That's the
/// winding: a U(1) field has only its holonomy `w_x, w_y` (H¹(T²;Z) = Z²), and
/// it wants its own stride: `tower::interleave(phase, w)` — interleave the
/// winding as another U(1) field.
#[test]
fn the_winding_is_the_lift_of_a_u1_holonomy() {
    for m in [8usize, 16] {
        for r in 1..m {
            let j = (0..m).filter(|x| x % r == 0).count();
            for k in 0..m {
                if (r * k) % m != 0 {
                    continue;
                }
                let w = j * r * k / m;
                let d = r * k; // the unreduced step: the lift tracks the exponent, not the angle
                // any integer gauge function on the M-ring
                let g: Vec<i64> = (0..m).map(|i| (3 * i * i + 5 * i) as i64).collect();
                let mut lift = 0i64;
                for t in 0..j {
                    let a = ((t * d) % m) as usize;
                    let b = (((t + 1) * d) % m) as usize;
                    let e = d as i64 + g[b] - g[a];
                    lift += e;
                }
                assert_eq!(
                    lift,
                    (w * m) as i64,
                    "M={m} r={r} k={k}: the lifted holonomy is w·M regardless of the gauge"
                );
                assert_eq!(
                    lift % m as i64,
                    0,
                    "the μ_M holonomy itself is 1 (a full turn)"
                );
                assert_eq!(lift / m as i64, w as i64, "the winding is the degree");
                // its own stride: interleave the winding with the phase word
                let addr = interleave(w as u32, d as u32);
                assert_eq!(coefficient_of(addr) as usize, w);
                assert_eq!(exponent_of(addr) as usize, d);
            }
        }
    }
}

/// The interleave is the matrix read as a base-4 word: `interleave(x, y)` has
/// digit `(x_k, y_k)` at place `4^k` (row = x in the even bits, column = y in
/// the odd bits). Swapping the two pointer fields — transposing the matrix —
/// is therefore just a one-bit shift with an alternating mask: the transpose
/// is the shift, the log is the pointer.
#[test]
fn the_matrix_transpose_is_a_one_bit_shift_of_the_interleaved_word() {
    for x in 0u32..256 {
        for y in 0u32..256 {
            let w = interleave(x, y);
            let swapped = ((w & 0xAAAA_AAAA_AAAA_AAAA) >> 1) | ((w & 0x5555_5555_5555_5555) << 1);
            assert_eq!(
                swapped,
                interleave(y, x),
                "x={x} y={y}: transpose must be the swap"
            );
        }
    }
}

/// Does the QFT kernel work? Round-trip it in the struct ring: with
/// `F[x][y] = ζ_M^{xy}`, the transform `c[k] = Σ_x ζ^{xk} b[x]` inverts
/// exactly (`b[y] = M⁻¹ Σ_k ζ^{-yk} c[k]`, computed as `M·b[y]` because the
/// ring has no division), for the coset indicator and a delta. And the
/// kernel's own phase field has uniform curvature: the plaquette holonomy
/// `F(x+1,y+1)·F(x,y) / (F(x+1,y)·F(x,y+1))` is the single flux quantum ζ.
#[test]
fn the_qft_kernel_round_trips() {
    fn check<const M: usize>() {
        let f = |x: usize, y: usize| Elem::<Root<M>>::root((x * y) % M);
        // the inverse: (F̄·F) b = M b, for a delta and for a coset indicator
        let mut b = vec![Elem::<Root<M>>::zero(); M];
        b[3 % M] = Elem::<Root<M>>::root(0);
        for x in (0..M).step_by(2) {
            b[x] = Elem::<Root<M>>::root(0);
        }
        for y in 0..M {
            let mut acc = Elem::<Root<M>>::zero();
            for k in 0..M {
                let mut ck = Elem::<Root<M>>::zero();
                for x in 0..M {
                    if b[x] == Elem::<Root<M>>::zero() {
                        continue;
                    }
                    ck = ck.add(&f(x, k));
                }
                acc = acc.add(&f(y, k).conjugate().multiply(&ck));
            }
            let want = if b[y] == Elem::<Root<M>>::zero() {
                Elem::<Root<M>>::zero()
            } else {
                let mut m = Elem::<Root<M>>::zero();
                for _ in 0..M {
                    m = m.add(&Elem::<Root<M>>::root(0));
                }
                m
            };
            assert!(acc == want, "M={M} y={y}: the round trip must give M·b[y]");
        }
        // the kernel's plaquette holonomy is one flux quantum: ζ
        for x in 0..M {
            for y in 0..M {
                let lhs = f((x + 1) % M, (y + 1) % M).multiply(&f(x, y));
                let rhs = f((x + 1) % M, y)
                    .multiply(&f(x, (y + 1) % M))
                    .multiply(&Elem::<Root<M>>::root(1));
                assert!(
                    lhs == rhs,
                    "M={M} ({x},{y}): the kernel carries one flux quantum per cell"
                );
            }
        }
    }
    check::<8>();
    check::<16>();
}

/// The kernel against a from-scratch floating-point QFT: the same numbers.
/// For an arbitrary vector `b`, `search::qft::transform` evaluated to f64 via
/// the ring basis `ζ^k` agrees with the naive complex DFT
/// `Σ_x b[x]·e^{2πi xk/M}` to 1e-9; the delta maps to the flat state (the QFT
/// of |0⟩), the flat state to `M·δ_0`, and Parseval holds:
/// `Σ_k |F b[k]|² = M Σ_x |b[x]|²` — i.e. `F/√M` is unitary.
#[test]
fn the_qft_kernel_agrees_with_a_real_qft() {
    fn eval<const M: usize>(z: &Elem<Root<M>>) -> (f64, f64) {
        let phi = M / 2; // the degree of the ring for M = 2^k, k >= 2
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for k in 0..phi {
            let c = z.coefficient(k) as f64;
            if c == 0.0 {
                continue;
            }
            let a = 2.0 * PI * k as f64 / M as f64;
            re += c * a.cos();
            im += c * a.sin();
        }
        (re, im)
    }
    fn naive(m: usize, b: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let mut out = vec![(0.0, 0.0); m];
        for (k, slot) in out.iter_mut().enumerate() {
            let (mut re, mut im) = (0.0, 0.0);
            for (x, bx) in b.iter().enumerate() {
                let a = 2.0 * PI * (x * k) as f64 / m as f64;
                let (c, s) = (a.cos(), a.sin());
                re += bx.0 * c - bx.1 * s;
                im += bx.0 * s + bx.1 * c;
            }
            *slot = (re, im);
        }
        out
    }
    fn check<const M: usize>() {
        // an arbitrary vector: three ones, not a coset
        let mut b = [Elem::<Root<M>>::zero(); M];
        let mut bn = vec![(0.0f64, 0.0f64); M];
        for &x in &[0usize, 3 % M, 5 % M] {
            b[x] = Elem::<Root<M>>::root(0);
            bn[x] = (1.0, 0.0);
        }
        let got = transform::<M>(&b);
        let want = naive(M, &bn);
        for k in 0..M {
            let (re, im) = eval(&got[k]);
            let (wr, wi) = want[k];
            assert!(
                (re - wr).abs() < 1e-9 && (im - wi).abs() < 1e-9,
                "M={M} k={k}: exact ({re}, {im}) vs naive QFT ({wr}, {wi})"
            );
        }
        // delta_0 maps to the flat state; the flat state maps to M·delta_0
        let mut d = [Elem::<Root<M>>::zero(); M];
        d[0] = Elem::<Root<M>>::root(0);
        let fd = transform::<M>(&d);
        for k in 0..M {
            assert!(fd[k] == Elem::<Root<M>>::root(0), "M={M}: delta_0 -> flat");
        }
        let ones = [Elem::<Root<M>>::root(0); M];
        let fo = transform::<M>(&ones);
        assert!(fo[0].as_rational() == Some(M as i64));
        for k in 1..M {
            assert!(fo[k] == Elem::<Root<M>>::zero(), "M={M}: flat -> M·delta_0");
        }
        // Parseval: Σ_k |F b[k]|² = M Σ_x |b[x]|²
        let mut nf = 0.0;
        for k in 0..M {
            let (re, im) = eval(&got[k]);
            nf += re * re + im * im;
        }
        let nb: f64 = bn.iter().map(|p| p.0 * p.0 + p.1 * p.1).sum();
        assert!((nf - M as f64 * nb).abs() < 1e-9, "M={M}: Parseval");
    }
    check::<8>();
    check::<16>();
}

/// Shor's readout, run for real on the smallest instances through the kernel.
///
/// `N = 15, a = 7` (order `r = 4`, `M = 16` — the aligned case) and
/// `N = 21, a = 2` (order `r = 6`, `M = 32` — `r` does not divide `M`): the
/// post-measurement `x`-coset has stride `r`, its readout weights are the
/// kernel's `|F(k)|²`, and the top frequencies through continued fractions of
/// `k/M` recover the order (with the standard `a^q ≡ -1 ⇒ r = 2q` step).
/// Everything is exact in the ring except the f64 ordering of the weights.
#[test]
fn the_kernel_runs_shors_readout_for_fifteen_and_twenty_one() {
    fn modpow(mut b: u128, mut e: u128, m: u128) -> u128 {
        let mut out = 1u128;
        b %= m;
        while e > 0 {
            if e & 1 == 1 {
                out = out * b % m;
            }
            b = b * b % m;
            e >>= 1;
        }
        out
    }
    fn cf_denominators(mut p: usize, mut q: usize) -> Vec<usize> {
        let (mut h0, mut h1) = (0i64, 1i64);
        let (mut k0, mut k1) = (1i64, 0i64);
        let mut out = Vec::new();
        while q != 0 {
            let a = (p / q) as i64;
            let h = a * h1 + h0;
            let k = a * k1 + k0;
            out.push(k as usize);
            h0 = h1;
            h1 = h;
            k0 = k1;
            k1 = k;
            let r = p % q;
            p = q;
            q = r;
        }
        out
    }
    fn recover(n: u128, a: u128, k: usize, m: usize) -> Option<usize> {
        let dens = cf_denominators(k, m);
        for &q in dens.iter().rev() {
            let q = q as u128;
            if q >= n {
                continue;
            }
            if modpow(a, q, n) == 1 {
                return Some(q as usize);
            }
            if modpow(a, 2 * q, n) == 1 {
                return Some((2 * q) as usize);
            }
        }
        None
    }

    // N = 15, a = 7, r = 4, M = 16: support k ≡ 0 (mod 4), weight 16 each
    let support: Vec<usize> = (0..16usize)
        .filter(|&k| sq::<16>(k, 4) != Elem::<Root<16>>::zero())
        .collect();
    assert_eq!(
        support,
        vec![0, 4, 8, 12],
        "the aligned support is the subcube"
    );
    for k in support.iter().copied().filter(|&k| k != 0) {
        assert_eq!(recover(15, 7, k, 16), Some(4), "k={k} recovers r = 4");
    }

    // N = 21, a = 2, r = 6, M = 32: r does not divide M; the weights are
    // irrational in the ring, so rank them by their f64 value.
    let w: Vec<f64> = (0..32usize).map(|k| value::<32>(&sq::<32>(k, 6))).collect();
    let mut order: Vec<usize> = (0..32).collect();
    order.sort_by(|&i, &j| w[j].partial_cmp(&w[i]).unwrap());
    let top: Vec<usize> = order[..6].iter().copied().collect();
    assert_eq!(
        {
            let mut t = top.clone();
            t.sort();
            t
        },
        vec![0, 5, 11, 16, 21, 27],
        "the six heaviest frequencies"
    );
    for k in [5usize, 11, 21, 27] {
        assert_eq!(recover(21, 2, k, 32), Some(6), "k={k} recovers r = 6");
    }
    assert_eq!(
        recover(21, 2, 16, 32),
        None,
        "k = 16 = M/2 is the unlucky one"
    );
}

/// The exact sampler decides with trits, not floats. For M = 32, r = 6 the
/// prefix sums of `|F(k)|²` live exactly in the ring, and `qft::sign` compares
/// them against a rational draw `a/64` — no float in the decision. The
/// histogram the trit-driven walk produces is the exact integer table the
/// distribution predicts (12 draws at each aligned frequency 0 and 16, 7 at
/// each peak, 1 at the shoulders, 0 at the exact-zero magnitudes), and the
/// ranking of the weights is exact too.
#[test]
fn the_exact_sampler_decides_with_trits() {
    const M: usize = 32;
    const R: usize = 6;
    let total = (M as i64) * 6; // Parseval: M·J = 192
    let mut prefix = vec![Elem::<Root<M>>::zero(); M + 1];
    let mut run = Elem::<Root<M>>::zero();
    for k in 0..M {
        run = run.add(&sq::<M>(k, R));
        prefix[k + 1] = run;
    }
    assert_eq!(prefix[M].as_rational(), Some(total));
    let samples = 64i64;
    let mut hist = vec![0u32; M];
    for a in 0..samples {
        let target = Elem::<Root<M>>::root(0).scale(-(a * total));
        let mut k = 0;
        while k < M {
            let diff = prefix[k + 1].scale(samples).add(&target);
            if qft_sign::<M>(&diff) == Trit::Pos {
                break;
            }
            k += 1;
        }
        hist[k] += 1;
    }
    let want = [
        12, 1, 0, 0, 1, 7, 1, 0, 0, 1, 1, 7, 1, 0, 0, 0, 12, 1, 0, 0, 1, 7, 1, 0, 0, 1, 1, 7, 1, 0,
        0, 0,
    ];
    assert!(
        hist == want,
        "the exact trit-driven histogram, got {hist:?}"
    );
    // the ranking is exact: the aligned frequency 16 outweighs the shoulder 6
    let diff = sq::<M>(16, R).add(&sq::<M>(6, R).neg());
    assert_eq!(qft_sign::<M>(&diff), Trit::Pos);
    // and the zero weights are exactly Trit::Zero
    assert_eq!(qft_sign::<M>(&sq::<M>(8, R)), Trit::Zero);
    assert_eq!(qft_sign::<M>(&sq::<M>(24, R)), Trit::Zero);
}

/// How big can the exact kernel go? One full `transform` is `M²` ring
/// multiplications over `Z[ζ_M]` (degree `φ(M) = M/2` coefficients), so the
/// cost is roughly `M⁴` integer ops; the ring's fixed `CEIL = 512` caps `M` at
/// 512. Measure the delta transform (exact answer `c[k] = ζ^k`) at each size.
#[test]
fn the_qft_size_catalog() {
    // The state is M structs of 4 KB each (Elem is [i64; 512]) — at M = 256 that
    // is a 1 MB array per vector, so the test runs on a thread with a big stack.
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(the_qft_size_catalog_body)
        .unwrap()
        .join()
        .unwrap();
}

fn the_qft_size_catalog_body() {
    use std::time::Instant;
    macro_rules! measure {
        ($M:expr) => {{
            let mut b = [Elem::<Root<$M>>::zero(); $M];
            b[1] = Elem::<Root<$M>>::root(0);
            let t0 = Instant::now();
            let c = transform::<$M>(&b);
            let dt = t0.elapsed();
            let ok = (0..$M).all(|k| c[k] == Elem::<Root<$M>>::root(k));
            println!("M = {:4}: transform {:?}  (delta -> ζ^k: {})", $M, dt, ok);
            assert!(ok);
        }};
    }
    measure!(8);
    measure!(16);
    measure!(32);
    measure!(64);
    measure!(128);
    measure!(256);
    // The packed storage width: C = ceiling_needed(M) (the second const
    // parameter of Root<M, C>), not the default 512. It only shrinks the struct.
    println!(
        "sizes: Elem<Root<256>> = {} bytes; packed Elem<Root<256, 257>, 257> = {} bytes",
        core::mem::size_of::<Elem<Root<256>>>(),
        core::mem::size_of::<Elem<Root<256, 257>, 257>>()
    );
    {
        type P = Elem<Root<256, 257>, 257>;
        let mut b = [P::zero(); 256];
        b[1] = P::root(0);
        let t0 = Instant::now();
        let c = qft::transform::<256, 257>(&b);
        let dt = t0.elapsed();
        let ok = (0..256).all(|k| c[k] == P::root(k));
        println!(
            "packed M = 256 (C = 257): transform {:?}  (delta -> ζ^k: {})",
            dt, ok
        );
        assert!(ok);
    }
    // M = 512 at the default width needs CEIL >= 513 (ceiling_needed(512)) >
    // DEFAULT_CEIL = 512: it runs only in the packed width (C = 513).
    println!(
        "packed Elem<Root<512, 513>, 513> = {} bytes",
        core::mem::size_of::<Elem<Root<512, 513>, 513>>()
    );
    if !cfg!(debug_assertions) {
        type P = Elem<Root<512, 513>, 513>;
        let mut b = [P::zero(); 512];
        b[1] = P::root(0);
        let t0 = Instant::now();
        let c = qft::transform::<512, 513>(&b);
        let dt = t0.elapsed();
        let ok = (0..512).all(|k| c[k] == P::root(k));
        println!(
            "packed M = 512 (C = 513): transform {:?}  (delta -> ζ^k: {})",
            dt, ok
        );
        assert!(ok);
    }
}

/// The biggest end-to-end run the M = 512 box allows: factor 91 = 7·13.
/// `a = 2` has order `r = 12` (even), and Shor's readout wants `M ≳ 2r² = 288`
/// — M = 512 fits. Weights are ranked by f64 (the exact trit sign reaches
/// M = 32 only: its Sturm sequence over `Frac` overflows `i128` by degree 16),
/// then the continued fractions of `k/M` recover 12 and `gcd(2^6 + 1, 91) = 7`.
/// The order `r` itself is brute-forced here: that is the quantum step, and
/// the reason no formidable semiprime can be factored with this toolkit.
#[test]
fn shor_factors_91_at_the_m512_box() {
    const M: usize = 512;
    const N: u64 = 91;
    const A: u64 = 2;
    let mut r = 1usize;
    let mut p = A % N;
    while p != 1 {
        p = p * A % N;
        r += 1;
    }
    assert_eq!(r, 12, "order of 2 mod 91");
    fn modpow(mut b: u64, mut e: u64, m: u64) -> u64 {
        let mut out = 1u64;
        while e > 0 {
            if e & 1 == 1 {
                out = out * b % m;
            }
            b = b * b % m;
            e >>= 1;
        }
        out
    }
    fn gcd(mut a: u64, mut b: u64) -> u64 {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a
    }
    fn cf(mut p: usize, mut q: usize) -> Vec<usize> {
        let (mut h0, mut h1) = (0i64, 1i64);
        let (mut k0, mut k1) = (1i64, 0i64);
        let mut out = Vec::new();
        while q != 0 {
            let a = (p / q) as i64;
            let h = a * h1 + h0;
            let k = a * k1 + k0;
            out.push(k as usize);
            h0 = h1;
            h1 = h;
            k0 = k1;
            k1 = k;
            let rem = p % q;
            p = q;
            q = rem;
        }
        out
    }
    // the packed ring at this size: Elem<Root<512, 513>, 513>
    type E = Elem<Root<512, 513>, 513>;
    let eval = |z: &E| -> f64 {
        (0..M / 2)
            .map(|k| z.coefficient(k) as f64 * (2.0 * PI * k as f64 / M as f64).cos())
            .sum()
    };
    let w: Vec<f64> = (0..M)
        .map(|k| eval(&qft::squared_modulus::<512, 513>(k, r, 0)))
        .collect();
    let mut order: Vec<usize> = (0..M).collect();
    order.sort_by(|&i, &j| w[j].partial_cmp(&w[i]).unwrap());
    let top: Vec<usize> = order.iter().copied().filter(|&k| k != 0).take(10).collect();
    let mut factor: Option<u64> = None;
    for &k in &top {
        for &q in cf(k, M).iter().rev() {
            let q = q as u64;
            if q >= N || q == 0 {
                continue;
            }
            let cand = if modpow(A, q, N) == 1 {
                Some(q)
            } else if modpow(A, 2 * q, N) == 1 {
                Some(2 * q)
            } else {
                None
            };
            if let Some(rr) = cand {
                if rr % 2 == 0 {
                    let x = modpow(A, rr / 2, N);
                    for g in [gcd((x + N - 1) % N, N), gcd(x + 1, N)] {
                        if g > 1 && g < N {
                            factor = Some(g);
                        }
                    }
                }
            }
            if factor.is_some() {
                break;
            }
        }
        if factor.is_some() {
            break;
        }
    }
    let f = factor.expect("a peak recovers the order and factors 91");
    assert!(f == 7 || f == 13, "factor {f}");
    assert_eq!(91 / f * f, 91);
}

/// The adjacent view: the phase-space (ambiguity) function of the coset state.
/// `χ(a, b) = Σ_x ψ(x)·ψ̄(x+a)·ζ_M^{b·x}` lives on `M×M` points of the Weyl
/// torus (one flux quantum per cell — the curvature we verified for the
/// kernel). For the coset indicator the support in the `a`-coordinate is the
/// difference set `C − C` (mod M): exactly the multiples of `r` when `r | M`,
/// and `J²`-sparse in general — the `b`-projection of the same object is the
/// `|F(k)|²` readout, so the period is readable in both coordinates of the
/// phase space.
#[test]
fn the_ambiguity_function_support_is_the_difference_sublattice() {
    fn check<const M: usize>(r: usize) {
        let in_coset = |x: usize| x < M && x % r == 0;
        for a in 0..M {
            let mut in_diff = false;
            for x in 0..M {
                if in_coset(x) && in_coset((x + a) % M) {
                    in_diff = true;
                }
            }
            let mut any = false;
            for b in 0..M {
                let mut acc = Elem::<Root<M>>::zero();
                for x in 0..M {
                    if in_coset(x) && in_coset((x + a) % M) {
                        acc = acc.add(&Elem::<Root<M>>::root((b * x) % M));
                    }
                }
                if acc != Elem::<Root<M>>::zero() {
                    any = true;
                }
            }
            assert_eq!(
                any, in_diff,
                "M={M} r={r} a={a}: support is the difference set"
            );
            if M % r == 0 {
                assert_eq!(
                    in_diff,
                    a % r == 0,
                    "M={M} r={r}: aligned -> multiples of r"
                );
            }
        }
    }
    check::<16>(4);
    check::<16>(6);
    check::<32>(6);
    check::<32>(8);
}

/// The Weyl pair the crate already carries in `structure::pauli` (there for
/// qubits, `M = 2`) at general order `M`: `X` (shift) and `Z` (phase), with
/// `Z X = ζ_M · X Z` — the one flux quantum. The QFT kernel is the 90° turn
/// that rotates one into the other: `F X = Z F` (so `F X F̄ = M Z`).
#[test]
fn the_kernel_rotates_the_weyl_pair() {
    fn check<const M: usize>() {
        // vectors as δ_x
        let e = |x: usize| {
            let mut v = [Elem::<Root<M>>::zero(); M];
            v[x % M] = Elem::<Root<M>>::root(0);
            v
        };
        // (here X raises: X δ_x = δ_{x+1}; Z δ_x = ζ^x δ_x)
        // F X δ_0 = F δ_1 = (ζ^k)_k = Z (F δ_0)
        let fx = transform::<M>(&e(1));
        let f0 = transform::<M>(&e(0));
        for k in 0..M {
            assert!(
                fx[k] == f0[k].multiply(&Elem::<Root<M>>::root(k)),
                "M={M}: F X = Z F at k={k}"
            );
        }
        // X Z δ_0 = δ_1, Z X δ_0 = ζ δ_1: ZX = ζ XZ, the flux quantum
        let mut zx = e(1);
        zx[1] = zx[1].multiply(&Elem::<Root<M>>::root(1));
        assert!(zx[1] == Elem::<Root<M>>::root(1), "M={M}: Z X δ_0 = ζ δ_1");
        assert!(
            !(e(1)[1] == zx[1]),
            "M={M}: the pair must not commute (ζ ≠ 1)"
        );
    }
    check::<8>();
    check::<16>();
}

/// The tapeworm metallizes: the worm's bodies are library nodes tagged
/// `#[metal]`/`#[cuda]`, they agree with the test's own reference `t_worm`,
/// and the walker emits both dialects from the same integer body.
#[test]
fn the_tapeworm_metallizes() {
    use maph::search::tapeworm::{
        inv5_mod, worm_inverse_x, worm_inverse_y, worm_twist, worm_x, worm_y,
    };
    for k in 3u32..=6 {
        let mask = (1i64 << k) - 1;
        assert_eq!((5 * inv5_mod(k)) & mask, 1, "5 inverse mod 2^{k}");
        for a in 0..=mask {
            for b in 0..=mask {
                let got = (worm_x(a, b, k), worm_y(a, b, k));
                assert_eq!(
                    got,
                    t_worm((a, b), k),
                    "worm vs reference at ({a},{b}), k={k}"
                );
                assert_eq!(
                    worm_twist(a, k),
                    t_twist((a, b), 1i64 << k).0,
                    "twist k={k}"
                );
                let back = (
                    worm_inverse_x(got.0, got.1, k),
                    worm_inverse_y(got.0, got.1, k),
                );
                assert_eq!(back, (a, b), "inverse round trip at ({a},{b}), k={k}");
            }
        }
    }
    let metal = maph::gl::metal_roots();
    assert!(metal.contains("worm_x"), "the Metal module misses worm_x");
    let at = metal.find("worm_x(").unwrap();
    println!(
        "{}",
        &metal[at.saturating_sub(120)..metal.len().min(at + 700)]
    );
    let cuda = maph::gl::cuda_roots();
    assert!(cuda.contains("worm_x"), "the CUDA module misses worm_x");
    let at = cuda.find("worm_x(").unwrap();
    println!(
        "{}",
        &cuda[at.saturating_sub(120)..cuda.len().min(at + 500)]
    );
}
