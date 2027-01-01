//! Lil Wormy goes home: the worm now lives on the crate's own charts.
//!
//! The pieces the crate already had, wired into the worm:
//!
//! * **the word is the Morton interleave** — `Chart::word(x, y)` is
//!   `number::tower::interleave(x, y)`: x's bits in the even places (the real
//!   stride), y's in the odd places (the imaginary stride). That *is* the
//!   complex-binary word; the worm needs no layout of its own.
//! * **the charts carry the two rings** — the square chart (`Links`) has the
//!   quarter-turn rotor (Z[i]), the hex chart (`Triangular<N>`) the sixtieth
//!   (`Z[ω]`), and `Chart::step` moves a worm one neighbour in the word domain
//!   without leaving the interleaved word.
//! * **the Hilbert curve is the scoop path** — `pivot::hilbert_index`: the
//!   consecutive indices are 4-neighbours (a Hamiltonian path of the grid),
//!   and the top base-4 digit of the index is the quadrant code `(3·rx) ^ ry`
//!   — one digit per level, a quarter turn per level: the (1+i)² = 2i ladder,
//!   not an address (that was measured dead: spread 10.7) but a path.
//! * **the Redheffer collapse is the tower template** — `det(R_n) = M(n)`
//!   with only `levels_of(n) + 1` nonzero chain coefficients: an n-sized
//!   object collapsing exactly to its number of levels, the same shape the
//!   worm's dyadic/Gaussian tower has.
//!
//! And the lap: `T^256 = id` for the rotation twist (all its cycle lengths —
//! 8, 4, 2, 1 — divide 256), so the worm that walks the whole 16×16 Hilbert
//! loop and applies the twist once per site comes back to its own body word
//! after one lap.

use maph::analysis::error::levels_of;
use maph::analysis::redheffer::{divisor_chains, mertens, redheffer_det};
use maph::number::tower::{coefficient_of, exponent_of, interleave};
use maph::pipeline::link::Links;
use maph::search::pivot::hilbert_index;
use maph::structure::chart::{Chart, SQUARE_DIRECTIONS};
use maph::structure::triangular::{self, NEIGHBOURS, Triangular};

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
