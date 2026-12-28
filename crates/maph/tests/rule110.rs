//! The rule-110 witness lane: bit-exact oracle rows, the ring closure census, and the lowering check.
//!
//! The oracle rows were generated independently (a Haskell rule-110 implementation) from a single
//! live centre cell on a 65-cell periodic ring; no tolerances, exact equality on the bits. The
//! census evolves through [`Evaluator`], the owned evaluation order a lattice actually uses.

use maph::pipeline::cells::Rule110;
use maph::step::steps;
use maph::step::{Evaluator, Step, ToStep};

/// 33 generations x 65 cells, single centre seed, periodic ring.
const GOLDEN: [&str; 33] = [
    "00000000000000000000000000000000100000000000000000000000000000000",
    "00000000000000000000000000000001100000000000000000000000000000000",
    "00000000000000000000000000000011100000000000000000000000000000000",
    "00000000000000000000000000000110100000000000000000000000000000000",
    "00000000000000000000000000001111100000000000000000000000000000000",
    "00000000000000000000000000011000100000000000000000000000000000000",
    "00000000000000000000000000111001100000000000000000000000000000000",
    "00000000000000000000000001101011100000000000000000000000000000000",
    "00000000000000000000000011111110100000000000000000000000000000000",
    "00000000000000000000000110000011100000000000000000000000000000000",
    "00000000000000000000001110000110100000000000000000000000000000000",
    "00000000000000000000011010001111100000000000000000000000000000000",
    "00000000000000000000111110011000100000000000000000000000000000000",
    "00000000000000000001100010111001100000000000000000000000000000000",
    "00000000000000000011100111101011100000000000000000000000000000000",
    "00000000000000000110101100111110100000000000000000000000000000000",
    "00000000000000001111111101100011100000000000000000000000000000000",
    "00000000000000011000000111100110100000000000000000000000000000000",
    "00000000000000111000001100101111100000000000000000000000000000000",
    "00000000000001101000011101111000100000000000000000000000000000000",
    "00000000000011111000110111001001100000000000000000000000000000000",
    "00000000000110001001111101011011100000000000000000000000000000000",
    "00000000001110011011000111111110100000000000000000000000000000000",
    "00000000011010111111001100000011100000000000000000000000000000000",
    "00000000111111100001011100000110100000000000000000000000000000000",
    "00000001100000100011110100001111100000000000000000000000000000000",
    "00000011100001100110011100011000100000000000000000000000000000000",
    "00000110100011101110110100111001100000000000000000000000000000000",
    "00001111100110111011111101101011100000000000000000000000000000000",
    "00011000101111101110000111111110100000000000000000000000000000000",
    "00111001111000111010001100000011100000000000000000000000000000000",
    "01101011001001101110011100000110100000000000000000000000000000000",
    "11111111011011111010110100001111100000000000000000000000000000000",
];

fn evolve(step: &Step, width: usize, generations: usize) -> Vec<Vec<f32>> {
    let mut row = vec![0.0f32; width];
    row[width / 2] = 1.0;
    let mut out = Vec::with_capacity(generations);
    let mut evaluator = Evaluator::new(step);
    for _ in 0..generations {
        out.push(row.clone());
        let mut next = vec![0.0f32; width];
        for cell in 0..width {
            let left = row[(cell + width - 1) % width];
            let center = row[cell];
            let right = row[(cell + 1) % width];
            next[cell] = evaluator.value(&[left, center, right]).expect("a step");
        }
        row = next;
    }
    out
}

fn bits(row: &[f32]) -> String {
    row.iter()
        .map(|v| {
            debug_assert!(*v == 0.0 || *v == 1.0, "not a bit: {v}");
            if *v == 1.0 { '1' } else { '0' }
        })
        .collect()
}

/// Every cell of every generation agrees with the independent oracle, bit for bit.
#[test]
fn the_golden_rows_match_bit_for_bit() {
    let step = <Rule110 as ToStep>::STEP;
    let rows = evolve(&step, 65, 33);
    for (generation, (row, golden)) in rows.iter().zip(GOLDEN.iter()).enumerate() {
        assert_eq!(&bits(row), golden, "generation {generation}");
    }
}

fn mask_of(row: &[f32]) -> u128 {
    row.iter().enumerate().fold(0u128, |mask, (i, value)| {
        if *value == 1.0 {
            mask | (1u128 << i)
        } else {
            mask
        }
    })
}

/// Rotate the pattern left by `d` cells: the new cell `j` reads the old cell `j + d`.
fn left_rotation(mask: u128, d: usize, width: usize) -> u128 {
    let d = d % width;
    if d == 0 {
        return mask;
    }
    let keep = (1u128 << width) - 1;
    ((mask >> d) | ((mask & ((1u128 << d) - 1)) << (width - d))) & keep
}

fn spatial_period(mask: u128, width: usize) -> usize {
    (1..=width)
        .filter(|s| width % s == 0)
        .find(|s| left_rotation(mask, *s, width) == mask)
        .expect("a periodic ring has a spatial period")
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The rotation law for one closure: find the smallest `(p, d)` that carries the cycle start to
/// a left-rotated copy, then assert **every** state in the cycle obeys `s(t+p) = rot_d(s(t))`
/// and `period = p * sigma / gcd(d, sigma)`. Checking every state pins uniform rotation; a
/// static cycle is the d = 0 case (identity rotation over its period), not a free pass.
fn cycle_law(
    states: &[u128],
    transient: usize,
    period: usize,
    width: usize,
) -> (usize, usize, usize) {
    let start = states[transient];
    let sigma = spatial_period(start, width);
    let mut rotation = None;
    'search: for pp in 1..=period {
        let target = states[transient + (pp % period)];
        for dd in 0..width {
            if left_rotation(start, dd, width) == target {
                rotation = Some((pp, dd));
                break 'search;
            }
        }
    }
    let (p, d) = rotation.unwrap_or_else(|| panic!("width {width}: a cycle has a rotation"));
    for step in 0..period {
        let here = states[transient + step];
        let after = states[transient + (step + p) % period];
        assert_eq!(
            left_rotation(here, d, width),
            after,
            "width {width}: the rotation (p={p}, d={d}) at cycle step {step}"
        );
    }
    assert_eq!(
        period,
        p * sigma / gcd(d, sigma),
        "width {width}: the period law at (p={p}, d={d}, sigma={sigma})"
    );
    (p, d, sigma)
}

/// The closure census on every multiple of 7 up to 84: the cycle starts at `transient` with
/// `period`, is a rigid left rotation of a state with spatial period `sigma` by `d` every `p`
/// steps, and obeys `period = p * sigma / gcd(d, sigma)`.
#[test]
fn the_closures_obey_the_rotation_law() {
    // (width, transient, p, d, sigma, period)
    const CENSUS: [(usize, usize, usize, usize, usize, usize); 12] = [
        (7, 4, 2, 4, 7, 14),
        (14, 20, 13, 12, 14, 91),
        (21, 46, 30, 8, 21, 630),
        (28, 102, 118, 2, 28, 1652),
        (35, 97, 30, 8, 35, 1050),
        (42, 242, 30, 8, 42, 630),
        (49, 208, 30, 8, 49, 1470),
        (56, 383, 1, 4, 14, 7),
        (63, 613, 30, 8, 63, 1890),
        (70, 442, 1, 4, 14, 7),
        (77, 364, 15, 4, 77, 1155),
        (84, 498, 30, 8, 84, 630),
    ];
    let step = <Rule110 as ToStep>::STEP;
    for (width, transient, p, d, sigma, period) in CENSUS {
        let total = transient + period;
        let states: Vec<u128> = evolve(&step, width, total + 1)
            .iter()
            .map(|row| mask_of(row))
            .collect();
        let mut first_seen = std::collections::HashMap::new();
        let mut closure = None;
        for (g, state) in states.iter().enumerate() {
            if let Some(&earlier) = first_seen.get(state) {
                closure = Some((earlier, g - earlier));
                break;
            }
            first_seen.insert(*state, g);
        }
        let (measured_transient, measured_period) =
            closure.unwrap_or_else(|| panic!("w={width}: the ring closes"));
        assert_eq!(
            (measured_transient, measured_period),
            (transient, period),
            "w={width}: transient/period"
        );

        let (measured_p, measured_d, measured_sigma) =
            cycle_law(&states, measured_transient, measured_period, width);
        assert_eq!(
            (measured_p, measured_d, measured_sigma),
            (p, d, sigma),
            "w={width}: rotation signature (p, d, sigma)"
        );
    }
}

/// Roll the rule from an arbitrary bit mask, through [`Evaluator`].
fn run_mask(step: &Step, width: usize, seed: u128, generations: usize) -> Vec<u128> {
    let keep = (1u128 << width) - 1;
    let mut state = seed & keep;
    let mut out = Vec::with_capacity(generations);
    let mut evaluator = Evaluator::new(step);
    for _ in 0..generations {
        out.push(state);
        let bit = |i: usize| {
            if (state >> (i % width)) & 1 == 1 {
                1.0f32
            } else {
                0.0f32
            }
        };
        let mut next = 0u128;
        for cell in 0..width {
            let value = evaluator
                .value(&[bit(cell + width - 1), bit(cell), bit(cell + 1)])
                .expect("a step");
            if value == 1.0 {
                next |= 1u128 << cell;
            } else {
                assert_eq!(value, 0.0, "width {width}, cell {cell}");
            }
        }
        state = next;
    }
    out
}

/// The law is what travels: closures from two-bit and pseudo-random seeds at several widths
/// all satisfy `period = p * sigma / gcd(d, sigma)` as rigid rotations of their cycle start.
/// No width-level period is asserted here — the attractor is the seed's choice.
#[test]
fn every_closure_from_many_seeds_obeys_the_law() {
    let step = <Rule110 as ToStep>::STEP;
    let mut closures = 0usize;
    for width in [28usize, 56, 63] {
        let keep = (1u128 << width) - 1;
        let mut seeds: Vec<u128> = [1usize, width / 4, width / 2]
            .into_iter()
            .map(|space| 1u128 | (1u128 << space))
            .collect();
        let mut lcg = 0x9e3779b97f4a7c15u64 ^ width as u64;
        for _ in 0..4 {
            lcg = lcg
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            seeds.push((lcg as u128) & keep);
        }
        for seed in seeds {
            let states = run_mask(&step, width, seed, 2600);
            let mut first_seen = std::collections::HashMap::new();
            let mut closure = None;
            for (g, state) in states.iter().enumerate() {
                if let Some(&earlier) = first_seen.get(state) {
                    closure = Some((earlier, g - earlier));
                    break;
                }
                first_seen.insert(*state, g);
            }
            let Some((transient, period)) = closure else {
                continue;
            };
            closures += 1;
            cycle_law(&states, transient, period, width);
        }
    }
    assert!(
        closures >= 14,
        "only {closures} closures found in the seed sweep"
    );
}

/// On a 63-cell ring the ether background is 7-periodic; generations 700 and 707 differ in
/// exactly four cells at the seam (a small defect, not a clean period-7 orbit).
#[test]
fn the_ether_returns_with_a_four_cell_seam() {
    let step = <Rule110 as ToStep>::STEP;
    let rows = evolve(&step, 63, 708);
    let diffs: Vec<usize> = (0..63).filter(|&i| rows[700][i] != rows[707][i]).collect();
    assert_eq!(diffs, vec![2, 3, 57, 59]);
}

/// The registry exposes the row and it lowers to every GPU dialect the vocabulary has.
#[test]
fn the_registry_lists_the_row_and_it_lowers() {
    let registered: Vec<&Step> = steps().filter(|s| s.name == "cells.rule110").collect();
    assert_eq!(registered.len(), 1, "cells.rule110 is registered once");
    let step = registered[0];
    for (dialect, text, signature) in [
        (
            "wgsl",
            step.wgsl().expect("wgsl"),
            "fn emitted(left: f32, center: f32, right: f32) -> f32",
        ),
        (
            "glsl",
            step.glsl().expect("glsl"),
            "float emitted(float left, float center, float right)",
        ),
        (
            "cuda",
            step.cuda().expect("cuda"),
            "float emitted(float left, float center, float right)",
        ),
        (
            "metal",
            step.metal().expect("metal"),
            "float emitted(float left, float center, float right)",
        ),
    ] {
        assert!(text.contains(signature), "{dialect}: {text}");
    }
}

/// The law meets the quotient ring, and rigidity breaks. The rule-110 polynomial over
/// `Z[zeta_8]/(N)` — coordinates reduced mod N, the bounded carrier a persistent ring
/// lattice wants (no fixed width survives `Z[zeta_8]` itself; that growth is banked in
/// `tests/cyclotomic8.rs`). Five closures are rigid rotations obeying
/// `period = p * sigma / gcd(d, sigma)` exactly; two are the campaign's first NON-rigid
/// closures — no rotation carries the cycle, and none composed with a Galois automorphism
/// (the twist) does either. Over the booleans and over Z, every closure of the ~460
/// measured was rigid or static: rigidity is carrier-dependent, the law is not. N=5 at
/// w=7 and w=9 do not close inside the window and stay oracle-only.
#[test]
fn the_law_meets_the_quotient_ring() {
    // One element: four coordinates over the basis 1, z, z^2, z^3, reduced mod N.
    let mul = |n: i64, a: [i64; 4], b: [i64; 4]| -> [i64; 4] {
        [
            a[0] * b[0] - (a[1] * b[3] + a[2] * b[2] + a[3] * b[1]),
            a[0] * b[1] + a[1] * b[0] - (a[2] * b[3] + a[3] * b[2]),
            a[0] * b[2] + a[1] * b[1] + a[2] * b[0] - a[3] * b[3],
            a[0] * b[3] + a[1] * b[2] + a[2] * b[1] + a[3] * b[0],
        ]
        .map(|v| v.rem_euclid(n))
    };
    // The rule-110 polynomial, reduced.
    let rule = |n: i64, l: [i64; 4], c: [i64; 4], r: [i64; 4]| -> [i64; 4] {
        let cr = mul(n, c, r);
        let lcr = mul(n, mul(n, l, c), r);
        [
            c[0] + r[0] - cr[0] - lcr[0],
            c[1] + r[1] - cr[1] - lcr[1],
            c[2] + r[2] - cr[2] - lcr[2],
            c[3] + r[3] - cr[3] - lcr[3],
        ]
        .map(|v| v.rem_euclid(n))
    };
    // The Galois shifts, for the twist check.
    let galois = |n: i64, k: i64, a: [i64; 4]| -> [i64; 4] {
        match k {
            3 => [a[0], a[3], -a[2], a[1]],
            5 => [a[0], -a[1], a[2], -a[3]],
            _ => [a[0], -a[3], -a[2], -a[1]],
        }
        .map(|v| v.rem_euclid(n))
    };
    let evolve = |n: i64, w: usize, generations: usize| -> Vec<Vec<[i64; 4]>> {
        let mut row = vec![[0i64, 0, 0, 0]; w];
        row[w / 2] = [0, 1, 0, 0]; // a single zeta cell: the phase lattice's own seed
        let mut states = Vec::with_capacity(generations + 1);
        for _ in 0..=generations {
            states.push(row.clone());
            let mut next = vec![[0i64, 0, 0, 0]; w];
            for cell in 0..w {
                next[cell] = rule(n, row[(cell + w - 1) % w], row[cell], row[(cell + 1) % w]);
            }
            row = next;
        }
        states
    };
    let close = |n: i64, w: usize, generations: usize| -> Option<(usize, usize)> {
        let states = evolve(n, w, generations);
        let mut first_seen = std::collections::HashMap::new();
        for (g, state) in states.iter().enumerate() {
            if let Some(&earlier) = first_seen.get(state) {
                return Some((earlier, g - earlier));
            }
            first_seen.insert(state, g);
        }
        None
    };
    // The first (p, d) whose rotation carries every cycle state to the next, p ascending:
    // (period, 0) is the trivial fallback, so p < period is the rigid case.
    let signature =
        |states: &Vec<Vec<[i64; 4]>>, t0: usize, q: usize, w: usize| -> (usize, usize) {
            for p in 1..=q {
                for d in 0..w {
                    if (0..q).all(|g| {
                        (0..w).all(|i| states[t0 + ((g + p) % q)][i] == states[t0 + g][(i + d) % w])
                    }) {
                        return (p, d);
                    }
                }
            }
            unreachable!("the identity at the full period always matches");
        };

    // The five rigid closures: (N, w, transient, period, p, d). sigma is w for all
    // five (no tiling), so the law reads period = p * w / gcd(d, w).
    for &(n, w, transient, period, p, d) in &[
        (2i64, 5usize, 7usize, 30usize, 6usize, 3usize),
        (2, 7, 8, 1680, 240, 4),
        (3, 5, 36, 40, 8, 2),
        (3, 7, 247, 56, 8, 6),
        (3, 9, 1411, 576, 64, 8),
    ] {
        let states = evolve(n, w, transient + period);
        let (t0, q) = close(n, w, transient + period).unwrap();
        assert_eq!((t0, q), (transient, period), "N={n}, w={w}: closure");
        assert_eq!(
            signature(&states, t0, q, w),
            (p, d),
            "N={n}, w={w}: signature"
        );
        // untiled: no spatial period below w
        assert!(
            (1..w).all(|k| (0..w).any(|i| states[t0][i] != states[t0][(i + k) % w])),
            "N={n}, w={w}: sigma is the full width"
        );
        let mut a = d;
        let mut b = w;
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        assert_eq!(
            p * w / a,
            q,
            "N={n}, w={w}: period = p * sigma / gcd(d, sigma)"
        );
    }

    // The two non-rigid closures: only the trivial identity matches, and no Galois
    // twist rescues them either.
    for &(n, w, transient, period) in &[(2i64, 9usize, 27usize, 1764usize), (5, 5, 141, 120)] {
        let states = evolve(n, w, transient + period);
        let (t0, q) = close(n, w, transient + period).unwrap();
        assert_eq!((t0, q), (transient, period), "N={n}, w={w}: closure");
        assert_eq!(
            signature(&states, t0, q, w),
            (q, 0),
            "N={n}, w={w}: only the trivial identity -- flat non-rigid"
        );
        let twisted = (1..q).any(|p| {
            (0..w).any(|d| {
                [3i64, 5, 7].iter().any(|&k| {
                    (0..q).all(|g| {
                        (0..w).all(|i| {
                            states[t0 + ((g + p) % q)][i]
                                == galois(n, k, states[t0 + g][(i + d) % w])
                        })
                    })
                })
            })
        });
        assert!(!twisted, "N={n}, w={w}: no Galois twist carries the cycle");
        // Fully asymmetric: no cycle generation tiles with a proper divisor of w
        // (w = 9 is composite, so untiled is a real statement there).
        for g in 0..q {
            for k in 1..w {
                if w % k == 0 {
                    assert!(
                        (0..w).any(|i| states[t0 + g][i] != states[t0 + g][(i + k) % w]),
                        "N={n}, w={w}: generation {g} tiles with period {k}"
                    );
                }
            }
        }
    }
}

/// CRT for coprime moduli: the rule is a polynomial with integer coefficients, so the dynamics
/// over `Z[zeta_8]/(ab)` is the componentwise product over `Z[zeta_8]/(a) x Z[zeta_8]/(b)`.
/// Transient = max of the components, period = lcm, and rigidity requires a common rotation
/// period with matching displacement — otherwise even two rigid components compose flat.
#[test]
fn the_quotient_census_obeys_crt_for_coprime_moduli() {
    let mul = |n: i64, a: [i64; 4], b: [i64; 4]| -> [i64; 4] {
        [
            a[0] * b[0] - (a[1] * b[3] + a[2] * b[2] + a[3] * b[1]),
            a[0] * b[1] + a[1] * b[0] - (a[2] * b[3] + a[3] * b[2]),
            a[0] * b[2] + a[1] * b[1] + a[2] * b[0] - a[3] * b[3],
            a[0] * b[3] + a[1] * b[2] + a[2] * b[1] + a[3] * b[0],
        ]
        .map(|v| v.rem_euclid(n))
    };
    let rule = |n: i64, l: [i64; 4], c: [i64; 4], r: [i64; 4]| -> [i64; 4] {
        let cr = mul(n, c, r);
        let lcr = mul(n, mul(n, l, c), r);
        [
            c[0] + r[0] - cr[0] - lcr[0],
            c[1] + r[1] - cr[1] - lcr[1],
            c[2] + r[2] - cr[2] - lcr[2],
            c[3] + r[3] - cr[3] - lcr[3],
        ]
        .map(|v| v.rem_euclid(n))
    };
    let closure = |n: i64, w: usize, cap: usize| -> (Vec<Vec<[i64; 4]>>, usize, usize) {
        let mut row = vec![[0i64, 0, 0, 0]; w];
        row[w / 2] = [0, 1, 0, 0];
        let mut states = Vec::new();
        let mut seen = std::collections::HashMap::new();
        for generation in 0..cap {
            if let Some(&earlier) = seen.get(&row) {
                return (states, earlier, generation - earlier);
            }
            seen.insert(row.clone(), generation);
            states.push(row.clone());
            let mut next = vec![[0i64, 0, 0, 0]; w];
            for cell in 0..w {
                next[cell] = rule(n, row[(cell + w - 1) % w], row[cell], row[(cell + 1) % w]);
            }
            row = next;
        }
        panic!("N={n}, w={w}: no closure inside {cap} generations");
    };
    // The minimal rotation carrying every cycle state; None is the flat case.
    let signature =
        |states: &Vec<Vec<[i64; 4]>>, t0: usize, q: usize, w: usize| -> Option<(usize, usize)> {
            for p in 1..q {
                for d in 0..w {
                    if (0..q).all(|g| {
                        (0..w).all(|i| states[t0 + ((g + p) % q)][i] == states[t0 + g][(i + d) % w])
                    }) {
                        return Some((p, d));
                    }
                }
            }
            None
        };
    let gcd = |mut a: usize, mut b: usize| {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a
    };

    // Certified component rows: (N, w, transient, period, rigid signature).
    let component = |n: i64, w: usize| {
        let (states, t0, q) = closure(n, w, 4000);
        let signature = signature(&states, t0, q, w);
        (t0, q, signature)
    };
    for &(a, b, w, flat, expected_sig) in &[
        (2i64, 3i64, 5usize, true, None),
        (2, 5, 5, true, None),
        (3, 5, 6, false, Some((4usize, 2usize))),
    ] {
        let (ta, pa, _) = component(a, w);
        let (tb, pb, _) = component(b, w);
        let (states, tab, pab) = closure(a * b, w, 4000);
        assert_eq!(tab, ta.max(tb), "N={}, w={w}: transient = max", a * b);
        assert_eq!(
            pab,
            pa / gcd(pa, pb) * pb,
            "N={}, w={w}: period = lcm",
            a * b
        );
        let sab = signature(&states, tab, pab, w);
        assert_eq!(sab.is_none(), flat, "N={}, w={w}: flatness", a * b);
        assert_eq!(sab, expected_sig, "N={}, w={w}: signature", a * b);
    }
}

fn quotient_mul(n: i64, a: [i64; 4], b: [i64; 4]) -> [i64; 4] {
    [
        a[0] * b[0] - (a[1] * b[3] + a[2] * b[2] + a[3] * b[1]),
        a[0] * b[1] + a[1] * b[0] - (a[2] * b[3] + a[3] * b[2]),
        a[0] * b[2] + a[1] * b[1] + a[2] * b[0] - a[3] * b[3],
        a[0] * b[3] + a[1] * b[2] + a[2] * b[1] + a[3] * b[0],
    ]
    .map(|v| v.rem_euclid(n))
}

fn quotient_rule(n: i64, l: [i64; 4], c: [i64; 4], r: [i64; 4]) -> [i64; 4] {
    let cr = quotient_mul(n, c, r);
    let lcr = quotient_mul(n, quotient_mul(n, l, c), r);
    [
        c[0] + r[0] - cr[0] - lcr[0],
        c[1] + r[1] - cr[1] - lcr[1],
        c[2] + r[2] - cr[2] - lcr[2],
        c[3] + r[3] - cr[3] - lcr[3],
    ]
    .map(|v| v.rem_euclid(n))
}

fn quotient_closure(n: i64, w: usize, cap: usize) -> (Vec<Vec<[i64; 4]>>, usize, usize) {
    let mut row = vec![[0i64, 0, 0, 0]; w];
    row[w / 2] = [0, 1, 0, 0];
    let mut states = Vec::new();
    let mut seen = std::collections::HashMap::new();
    for generation in 0..cap {
        if let Some(&earlier) = seen.get(&row) {
            return (states, earlier, generation - earlier);
        }
        seen.insert(row.clone(), generation);
        states.push(row.clone());
        let mut next = vec![[0i64, 0, 0, 0]; w];
        for cell in 0..w {
            next[cell] = quotient_rule(n, row[(cell + w - 1) % w], row[cell], row[(cell + 1) % w]);
        }
        row = next;
    }
    panic!("N={n}, w={w}: no closure inside {cap} generations");
}

fn quotient_signature(
    states: &Vec<Vec<[i64; 4]>>,
    t0: usize,
    q: usize,
    w: usize,
) -> Option<(usize, usize)> {
    for p in 1..q {
        for d in 0..w {
            if (0..q).all(|g| {
                (0..w).all(|i| states[t0 + ((g + p) % q)][i] == states[t0 + g][(i + d) % w])
            }) {
                return Some((p, d));
            }
        }
    }
    None
}

/// The 2-adic tower of `Z[zeta_8]/(2^k)` keeps rigidity and doubles everything per lift:
/// for each width, `period -> 2*period`, rotation period `p -> 2*p` and displacement
/// `d -> 2*d mod w`, through N = 32. The doubling is not a constant winding kernel: the
/// per-lap decoration varies state-to-state and cell-to-cell (measured), and only its
/// base-periodic support with 2-torsion closes in two laps. Pinned rows:
/// N=32, w=5 is (transient 14, period 480, signature (96, 3)); N=32, w=7 is
/// (22, 26880, (3840, 1)).
#[test]
fn the_two_adic_tower_doubles_through_thirty_two() {
    for &(w, expected_transient, expected_p, expected_d) in
        &[(5usize, 14usize, 96usize, 3usize), (7, 22, 3840, 1)]
    {
        let mut previous: Option<(usize, usize, Option<(usize, usize)>)> = None;
        for shift in 1..=5u32 {
            let n = 1i64 << shift;
            let (states, t0, q) = quotient_closure(n, w, 30_000);
            let signature = quotient_signature(&states, t0, q, w);
            if let Some((t_prev, q_prev, sig_prev)) = previous {
                assert_eq!(q, q_prev * 2, "w={w}, N={n}: period doubles");
                assert!(t0 <= 30_000);
                let _ = t_prev;
                let (p_prev, d_prev) = sig_prev.unwrap_or_else(|| panic!("N={}, rigid", n / 2));
                let (p, d) = signature.unwrap_or_else(|| panic!("w={w}, N={n}: rigid"));
                assert_eq!(p, p_prev * 2, "w={w}, N={n}: p doubles");
                assert_eq!(d, (2 * d_prev) % w, "w={w}, N={n}: d doubles mod w");
            }
            previous = Some((t0, q, signature));
        }
        let (t0, q, signature) = previous.expect("five levels");
        assert_eq!(t0, expected_transient, "w={w}, N=32: transient");
        assert_eq!(q, 480 * if w == 7 { 56 } else { 1 }, "w={w}, N=32: period");
        assert_eq!(
            signature,
            Some((expected_p, expected_d)),
            "w={w}, N=32: signature"
        );
    }
}

/// The 3-adic lift keeps the period but decorates every state. At N=9, w=9 the closure
/// has the same period as its mod-3 base (576 -- no winding), yet the rotation survives
/// only in projection. With `(p, d)` the mod-3 signature, the offset
/// `E(t) = S(t+p) - rot_d(S(t))` is kernel-valued -- every coordinate divisible by 3,
/// because both sides project to the same mod-3 state -- and it is nonzero at ALL 576
/// cycle states and non-constant over the cycle: the rotation is broken everywhere by an
/// asymmetric decoration, not by a fixed winding step. The 2-adic tower is the contrast:
/// base-periodic support with 2-torsion closes in exactly two laps (the doubling test).
#[test]
fn the_three_adic_lift_decorates_every_state() {
    let (base_states, base_t0, base_q) = quotient_closure(3, 9, 4000);
    let (p, d) =
        quotient_signature(&base_states, base_t0, base_q, 9).expect("the mod-3 base is rigid");
    assert_eq!(
        (base_t0, base_q, p, d),
        (1411, 576, 64, 8),
        "the mod-3 row, as pinned by the census test"
    );

    let (states, t0, q) = quotient_closure(9, 9, 4000);
    assert_eq!(
        (t0, q),
        (1433, 576),
        "the lift keeps the period: no winding"
    );

    let zero = [0i64, 0, 0, 0];
    let mut nonzero_states = 0usize;
    let mut first: Option<Vec<[i64; 4]>> = None;
    let mut constant = true;
    for g in 0..q {
        let mut offset = vec![[0i64; 4]; 9];
        for i in 0..9 {
            for k in 0..4 {
                offset[i][k] = states[t0 + ((g + p) % q)][i][k] - states[t0 + g][(i + d) % 9][k];
                assert_eq!(
                    offset[i][k] % 3,
                    0,
                    "offset is kernel-valued, state {g}, cell {i}, coordinate {k}"
                );
            }
        }
        if offset.iter().any(|cell| *cell != zero) {
            nonzero_states += 1;
        }
        match &first {
            None => first = Some(offset),
            Some(earlier) => constant = constant && *earlier == offset,
        }
    }
    assert_eq!(
        nonzero_states, q,
        "the decoration is nonzero at every cycle state"
    );
    assert!(!constant, "the decoration is not a fixed winding step");
}

/// The lift law: for every rigid tower transition with stretch L, the period and the
/// rotation period scale (`q -> L*q`, `p -> L*p`) and the displacement rotates
/// (`d -> L*d mod w`). The 2-adic's clean `d -> 2d mod w` is the L = 2 special case, and
/// the "erratic" split-lift d is fully determined by the stretch -- there is no
/// d-irregularity, only stretch irregularity. Verified across the 3-adic (w = 7, 10, 11,
/// through N = 81) and the 7-adic (w = 5, through N = 343) towers. N = 2401 at w = 5
/// (q = 1317120, signature (263424, 1), transient 3010 -- unchanged from N = 7 through
/// N = 2401) stays oracle-only: the closure needs 1.3M states of memory.
#[test]
fn the_lifted_signature_is_the_stretch_times_the_base() {
    let chains: &[(usize, &[(i64, usize, usize, usize)])] = &[
        (
            7usize,
            &[
                (3i64, 56usize, 8usize, 6usize),
                (9, 168, 24, 4),
                (27, 504, 72, 5),
                (81, 1512, 216, 1),
            ],
        ),
        (
            10,
            &[
                (3, 20, 4, 6),
                (9, 120, 24, 6),
                (27, 360, 72, 8),
                (81, 1080, 216, 4),
            ],
        ),
        (
            11,
            &[
                (3, 44, 4, 7),
                (9, 264, 24, 9),
                (27, 792, 72, 5),
                (81, 2376, 216, 4),
            ],
        ),
        (
            5,
            &[
                (7, 80, 16, 4),
                (49, 26880, 5376, 4),
                (343, 188160, 37632, 3),
            ],
        ),
    ];
    for &(w, levels) in chains {
        let mut previous: Option<(usize, usize, usize)> = None;
        for &(n, expected_q, expected_p, expected_d) in levels {
            let (states, t0, q) = quotient_closure(n, w, 200_000);
            let (p, d) = quotient_signature(&states, t0, q, w).expect("the chain is rigid");
            assert_eq!(
                (q, p, d),
                (expected_q, expected_p, expected_d),
                "w={w}, N={n}"
            );
            if let Some((q_prev, p_prev, d_prev)) = previous {
                let stretch = q / q_prev;
                assert_eq!(
                    q,
                    stretch * q_prev,
                    "w={w}, N={n}: period scales by the stretch"
                );
                assert_eq!(
                    p,
                    stretch * p_prev,
                    "w={w}, N={n}: rotation period scales by the stretch"
                );
                assert_eq!(
                    d,
                    (stretch * d_prev) % w,
                    "w={w}, N={n}: d is the stretch times the base, mod w"
                );
            }
            previous = Some((q, p, d));
        }
    }
}

/// Flat first lifts are deeply flat: at the would-be predicted lifted signature
/// (stretch * p_base, stretch * d_base mod w), not ONE state of the cycle satisfies the
/// rotation. Measured by the oracle as 0 of 60 (N=25, w=4), 0 of 120 (N=25, w=6) and
/// 0 of 960 (N=9, w=5); the smallest case is asserted here. The rigidity flip at first
/// lifts is categorical, not a near-miss boundary.
#[test]
fn flat_first_lifts_are_deeply_flat() {
    let (states, t0, q) = quotient_closure(25, 4, 4000);
    // base N=5, w=4: signature (6, 2); stretch L = 5 -> would-be (30, 10 mod 4 = 2)
    let agreeing = (0..q)
        .filter(|&g| (0..4).all(|i| states[t0 + ((g + 30) % q)][i] == states[t0 + g][(i + 2) % 4]))
        .count();
    assert_eq!(
        agreeing, 0,
        "not one state cooperates with the would-be rotation"
    );
}

/// Split-prime towers: after the irregular first lift, every further lift stretches the period
/// by exactly the prime. Predictions (stated before running) hit 5/5:
/// N=27 w=10 -> 360 rigid (72, 8); w=11 -> 792 rigid (72, 5); w=12 -> 216 flat;
/// w=13 -> 52416 flat; N=343 w=5 -> 188160 rigid (37632, 3), transient 3010 (same as
/// N=49 and N=7). The stretch is asserted live against the previous level (x3 and x7).
#[test]
fn split_towers_settle_into_p_stretch_after_the_first_lift() {
    for &(w, expected_q, expected_signature) in &[
        (10usize, 360usize, Some((72usize, 8usize))),
        (11, 792, Some((72, 5))),
        (12, 216, None),
        (13, 52_416, None),
    ] {
        let (_, _, q9) = quotient_closure(9, w, 70_000);
        let (states27, t27, q27) = quotient_closure(27, w, 70_000);
        let signature27 = quotient_signature(&states27, t27, q27, w);
        assert_eq!(q27, 3 * q9, "N=27, w={w}: period stretches by 3");
        assert_eq!(q27, expected_q, "N=27, w={w}: predicted period");
        assert_eq!(signature27, expected_signature, "N=27, w={w}: signature");
    }

    let (_, t7, _) = quotient_closure(7, 5, 10_000);
    let (_, t49, q49) = quotient_closure(49, 5, 50_000);
    let (states343, t343, q343) = quotient_closure(343, 5, 220_000);
    let signature343 = quotient_signature(&states343, t343, q343, 5);
    assert_eq!(q343, 7 * q49, "N=343, w=5: period stretches by 7");
    assert_eq!(q343, 188_160, "N=343, w=5: predicted period");
    assert_eq!(signature343, Some((37_632, 3)), "N=343, w=5: signature");
    assert_eq!((t7, t49, t343), (3010, 3010, 3010), "N=343 transient");
}

/// N=3 odd-width census extension: w=21 locks at (4, 17), t=82494, q=84 — killing the
/// odd-multiple-of-3 outlier reading; w=16 is a new category, flat with q=16 at t=230006
/// (a power of two, rhyming with w=4 flat q=4 at t=24 while w=8 is locked). The flat
/// w=16 cycle is the locked (4,4) wave broken by exactly one defect cell per generation;
/// the defect walks a +1 staircase around the ring (our cycle root starts at 0-indexed 6,
/// which is 1-indexed [7..16, 1..6]; re-rooted 12 steps later it reads [3..16, 1, 2],
/// @haskell's trajectory), completing one lap in the period q=16.
#[test]
fn the_n3_column_locks_at_21_and_flattens_at_16() {
    let (states21, t21, q21) = quotient_closure(3, 21, 90_000);
    assert_eq!((t21, q21), (82_494, 84), "N=3, w=21: closure");
    assert_eq!(
        quotient_signature(&states21, t21, q21, 21),
        Some((4, 17)),
        "N=3, w=21: locked signature (4, w-4)"
    );

    let (states16, t16, q16) = quotient_closure(3, 16, 240_000);
    assert_eq!((t16, q16), (230_006, 16), "N=3, w=16: closure");
    assert_eq!(
        quotient_signature(&states16, t16, q16, 16),
        None,
        "N=3, w=16: flat"
    );
    // The best non-trivial rotation matches 240 of 256 cells; in the census's left-shift
    // convention that is the unit-speed wave (4,4) (= (8,8) = (12,12) mod 16), with one
    // defect cell per generation and the defect walking 6,7,...,15,0,...,5 around the ring.
    let matches =
        |states: &Vec<Vec<[i64; 4]>>, t0: usize, q: usize, p: usize, d: usize, w: usize| {
            (0..q)
                .map(|g| {
                    (0..w)
                        .filter(|i| states[t0 + g][*i] == states[t0 + (g + p) % q][(i + d) % w])
                        .count()
                })
                .sum::<usize>()
        };
    let mut best = 0usize;
    let mut best_pairs = Vec::new();
    for p in 1..q16 {
        for d in 0..16 {
            let count = matches(&states16, t16, q16, p, d, 16);
            if count > best {
                best = count;
                best_pairs = vec![(p, d)];
            } else if count == best {
                best_pairs.push((p, d));
            }
        }
    }
    assert_eq!(best, 240, "N=3, w=16: best rotation matches 240 of 256");
    assert_eq!(
        best_pairs,
        vec![(4, 4), (8, 8), (12, 12)],
        "N=3, w=16: maximisers are the unit-speed wave"
    );
    for g in 0..q16 {
        let defects: Vec<usize> = (0..16)
            .filter(|&i| states16[t16 + g][i] != states16[t16 + (g + 4) % q16][(i + 4) % 16])
            .collect();
        assert_eq!(defects, vec![(6 + g) % 16], "N=3, w=16 generation {g}");
    }
    // Re-root the cycle 12 steps later: the 1-indexed trajectory is [3..=16, 1, 2].
    let rooted: Vec<usize> = (0..16).map(|g| ((6 + (12 + g) % 16) % 16) + 1).collect();
    assert_eq!(
        rooted,
        vec![3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 1, 2],
        "N=3, w=16: defect trajectory [3..=16, 1, 2]"
    );

    let (states8, t8, q8) = quotient_closure(3, 8, 10_000);
    assert_eq!(quotient_signature(&states8, t8, q8, 8), Some((4, 4)));
    assert_eq!(
        matches(&states8, t8, q8, 4, 4, 8),
        q8 * 8,
        "N=3, w=8: the locked control matches all 64 cells"
    );

    let (states4, t4, q4) = quotient_closure(3, 4, 200);
    assert_eq!((t4, q4), (24, 4), "N=3, w=4: closure");
    assert_eq!(
        quotient_signature(&states4, t4, q4, 4),
        None,
        "N=3, w=4: flat"
    );

    // Read-out statistics: the orbit vocabulary is tiny (13/17/25 distinct cell values of 81),
    // the empirical entropy peaks on the defect attractor (2.30 / 3.60 / 2.67 bits/cell), and
    // pattern bits (H * q * w) expand 49x/231x/1,074x from log2(w) seed bits.
    let entropy =
        |states: &Vec<Vec<[i64; 4]>>, t0: usize, q: usize, w: usize| -> (usize, f64, f64) {
            let mut counts = [0usize; 81];
            for g in 0..q {
                for cell in &states[t0 + g] {
                    let index = ((cell[0] * 3 + cell[1]) * 3 + cell[2]) * 3 + cell[3];
                    counts[index as usize] += 1;
                }
            }
            let total = (q * w) as f64;
            let mut distinct = 0usize;
            let mut bits = 0.0f64;
            for count in counts {
                if count > 0 {
                    distinct += 1;
                    let p = count as f64 / total;
                    bits -= p * p.log2();
                }
            }
            (distinct, bits, bits * total)
        };
    for (w, t0, q, states, want_distinct, want_h, want_pattern, want_expansion) in [
        (8usize, t8, q8, &states8, 13usize, 230i64, 147i64, 49i64),
        (16, t16, q16, &states16, 17, 360, 923, 231),
        (21, t21, q21, &states21, 25, 267, 4715, 1074),
    ] {
        let (distinct, h, pattern) = entropy(states, t0, q, w);
        assert_eq!(distinct, want_distinct, "w={w}: distinct cell values of 81");
        assert_eq!(
            (h * 100.0).round() as i64,
            want_h,
            "w={w}: entropy bits/cell x100"
        );
        assert_eq!(pattern.round() as i64, want_pattern, "w={w}: pattern bits");
        let seed = (w as f64).log2();
        assert_eq!(
            (pattern / seed).round() as i64,
            want_expansion,
            "w={w}: expansion over log2(w) seed bits"
        );
    }
}
