//! The renormalizing tapeworm: the MSB window, the low quotient, and where the
//! nonlinearity comes from.
//!
//! A worm on a 16-bit word (a *bunch → mix → shift → unbunch* step, with the
//! shift `>> 4` throwing the low four bits away as exhaust). Three facts:
//!
//! 1. **The MSB window is not a hom.** For the obvious fine rules (`x ^ (x << 1)`
//!    over F2, `3x mod 2^16` over Z) every one of the 4096 coarse classes has
//!    two or three coarse images: bits climb upward and the top bits hear the
//!    low bits. So `>> 4` does not descend to a coarse map at all — the exhaust
//!    leaks back through the boundary, and that is the "bits went away" noise.
//! 2. **The low quotient is the exact renormalization.** `mod 2^12` commutes
//!    with both rules: the coarse rule is the same rule at the lower modulus,
//!    and iterating gives the dyadic tower (16 → 12 → 8 → 4), bijective at
//!    every rung.
//! 3. **The nonlinear coarse world needs a triangular worm.** Multiply the top
//!    block by 3 and leave the low four bits alone: bijective (3 is odd),
//!    descends under `>> 4` exactly, and the induced coarse rule `c ↦ 3c mod
//!    2^12` is not F2-additive (carries inside the block): 15,925,272 of
//!    16,777,216 pairs disagree (851,944 are carry-free), witness c=1, d=2: coarse(1 ^ 2) = 9 against
//!    coarse(1) ^ coarse(2) = 5. The carries are the nonlinearity; the window
//!    is only a window once the worm is triangular.
//!
//! And the order of two measurements in different bases (the same truncation
//! in the rotated basis) does not commute: 65,280 of 65,536 states disagree,
//! and the bits each order throws away differ on 61,440 of them.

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
