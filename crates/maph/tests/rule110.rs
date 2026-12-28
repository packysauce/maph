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
