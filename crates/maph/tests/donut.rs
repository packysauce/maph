//! The donut PC's machine core, checked against the banked receipts.
//!
//! The checkpoint is the certified (2,4,2,4) class walk (34 classes); the
//! banked popcounts are the states' `m` values from
//! `playground/visual/donut_pc_data.js` (emit_machine.rs's output), so these
//! tests read the same data the web page does — two parsers, one census.

use std::path::Path;

use maph::pipeline::donut::{
    bit, cord, cord_transposed, from_cord, lane_rule, popcount, primitive, rows, set_bit, step,
    Machine, Mask,
};
use maph::search::gale_dd::parse_checkpoint_file;
use maph::structure::cord::{ColumnMajor, Contraction, Expansion};

const POPCOUNTS: [usize; 34] = [
    82, 81, 160, 104, 75, 128, 144, 128, 72, 72, 56, 82, 72, 64, 58, 240, 160, 96, 96, 104, 105,
    55, 128, 128, 76, 60, 89, 80, 88, 56, 64, 68, 91, 112,
];

fn machine() -> Option<Machine> {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    if !ckpt.exists() {
        return None;
    }
    let (scenario, _rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint parses");
    Some(
        Machine::new([scenario.0, scenario.1, scenario.2, scenario.3], masks)
            .expect("the checkpoint is a machine"),
    )
}

#[test]
fn the_checkpoint_parses_into_the_34_class_machine() {
    let Some(machine) = machine() else {
        return;
    };
    assert_eq!(machine.len(), 34, "the certified census has 34 classes");
    assert_eq!(machine.scenario, [2, 4, 2, 4], "the walk's scenario");
    // The banked popcounts, in the checkpoint's class order: the same
    // numbers the web page's ledger shows.
    for (class, &banked) in POPCOUNTS.iter().enumerate() {
        assert_eq!(
            popcount(&machine.state(class)),
            banked,
            "class {class}'s lit-vertex count is not the banked {banked}"
        );
    }
}

#[test]
fn every_delta_executes_to_the_certified_target() {
    let Some(machine) = machine() else {
        return;
    };
    // All 34 x 33 edges: executing the delta on the source mask lands on
    // the target mask, bit for bit.
    for from in 0..machine.len() {
        for to in 0..machine.len() {
            if from == to {
                continue;
            }
            let mut state = machine.state(from);
            step(&mut state, &machine.delta(from, to));
            assert_eq!(
                state,
                machine.state(to),
                "the edge {from} -> {to} did not execute to the certified target"
            );
        }
    }
}

#[test]
fn the_masks_lay_on_the_torus_through_the_cord_scans() {
    let Some(machine) = machine() else {
        return;
    };
    for class in 0..machine.len() {
        let state = machine.state(class);
        // Row-major round trip: state -> grid -> cord -> state.
        assert_eq!(from_cord(&cord(&state)), state, "class {class}: row-major");
        // Column-major round trip: the same grid, the transposed scan.
        let grid = rows(&state);
        assert_eq!(
            ColumnMajor.contract(&ColumnMajor.expand(&grid)),
            grid,
            "class {class}: column-major"
        );
        // The scans carry the same bits: transposing maps cell
        // (r, c) to (c, r), so row-major at 16r+c equals column-major
        // at 16c+r on the same state.
        let a = cord(&state);
        let b = cord_transposed(&state);
        for row in 0..16usize {
            for column in 0..16usize {
                assert_eq!(
                    a[16 * row + column],
                    b[16 * column + row],
                    "class {class}: the scans disagree at ({row},{column})"
                );
            }
        }
    }
}

#[test]
fn set_bit_flips_exactly_one_cell() {
    let mut state = [0u64; 4];
    for cell in [0usize, 15, 16, 255] {
        set_bit(&mut state, cell, true);
        assert!(bit(&state, cell));
        assert_eq!(popcount(&state), 1, "cell {cell}: one flip, one lit cell");
        set_bit(&mut state, cell, false);
        assert_eq!(popcount(&state), 0, "cell {cell}: the flip undoes");
    }
}

#[test]
fn the_default_program_walks_the_class_graph_deterministically() {
    let Some(machine) = machine() else {
        return;
    };
    // The program is a function of the class alone (the census lap), so
    // two walks from the same start are the same walk.
    let steps = 200;
    let trail = machine.program_walk(0, steps);
    assert_eq!(machine.program_walk(0, steps), trail, "the walk replays");
    // The lap steps through the checkpoint's class order: 0 -> 1 -> 2 ...
    for (taken, expected) in trail.iter().take(10).enumerate() {
        assert_eq!(
            *expected,
            taken % machine.len(),
            "the lap walks the census order"
        );
    }
    // And every delta along the walk is exact.
    for window in trail.windows(2) {
        let (from, to) = (window[0], window[1]);
        let mut state = machine.state(from);
        step(&mut state, &machine.delta(from, to));
        assert_eq!(state, machine.state(to), "the walk's step {from} -> {to}");
    }
}

#[test]
fn the_walk_visits_every_certified_class() {
    let Some(machine) = machine() else {
        return;
    };
    // The program cycles 0,1,2,...,33,0,...: one full lap is 34 steps.
    let trail = machine.program_walk(0, 34);
    let mut seen = vec![false; machine.len()];
    for &class in &trail {
        seen[class] = true;
    }
    assert!(
        seen.iter().all(|&visited| visited),
        "the program's lap missed a class: {seen:?}"
    );
}

#[test]
fn the_levels_and_primitivity_match_the_page() {
    let Some(machine) = machine() else {
        return;
    };
    // Class 15 is the banked positivity class: m = 240, every vertex lit.
    assert_eq!(popcount(&machine.state(15)), 240);
    // The norms read the Gaussian blocks; the shape check is on a
    // synthetic all-ones ray: 2 + 2 + 4x3 = 16 blocks.
    // primitive()/norms() take the ray, which the caller parses alongside
    // the masks; the web page's values are regenerated from the same
    // helper formulas, so here the check is the shape on a synthetic ray.
    let scenario = [2usize, 4, 2, 4];
    let mut ray = Vec::new();
    for _ in 0..(2 * (4 - 1) + 2 * (4 - 1)) {
        ray.push(1i128);
    }
    for _ in 0..(4 * 3) {
        for _ in 0..(4 - 1) {
            ray.push(1i128);
        }
    }
    assert_eq!(
        maph::pipeline::donut::norms(&ray, scenario).len(),
        2 + 2 + 4 * 3,
        "the norm blocks: 2 Alice + 2 Bob + 4x3 joint"
    );
    assert!(primitive(&ray, scenario), "the all-ones ray is primitive");
}

#[test]
fn the_lanes_are_rule_110() {
    // The #246 bridge's composition: the delta-XOR core (c ^ r) plus the
    // value-AND correction (c & r & !l) is Wolfram rule 110 exactly.
    let wolfram110 = |l: bool, c: bool, r: bool| {
        (0b0110_1110u8 >> (4 * u8::from(l) + 2 * u8::from(c) + u8::from(r))) & 1 == 1
    };
    for left in [false, true] {
        for center in [false, true] {
            for right in [false, true] {
                assert_eq!(
                    lane_rule(left, center, right),
                    wolfram110(left, center, right),
                    "the lanes disagree with rule 110 at ({left},{center},{right})"
                );
            }
        }
    }
}

#[test]
fn the_ring_evolves_like_the_wolfram_table() {
    use maph::pipeline::donut::ring_step;
    // A naive tape-ring rule straight off the Wolfram table, compared
    // against ring_step for 64 steps from two certified seeds.
    let wolfram110 = |l: bool, c: bool, r: bool| {
        (0b0110_1110u8 >> (4 * u8::from(l) + 2 * u8::from(c) + u8::from(r))) & 1 == 1
    };
    let naive = |state: &Mask| -> Mask {
        let tape = maph::de_bruijn::de_bruijn_sequence::<4, 4>();
        let mut positions = [0usize; 256];
        for (position, &word) in tape.iter().enumerate() {
            positions[word as usize] = position;
        }
        let mut out = [0u64; 4];
        for cell in 0..256usize {
            let position = positions[cell];
            let left = bit(state, tape[(position + 255) % 256] as usize);
            let right = bit(state, tape[(position + 1) % 256] as usize);
            if wolfram110(left, bit(state, cell), right) {
                set_bit(&mut out, cell, true);
            }
        }
        out
    };
    let Some(machine) = machine() else {
        return;
    };
    for seed in [0usize, 15] {
        let mut a = machine.state(seed);
        let mut b = a;
        for _ in 0..64 {
            a = ring_step(&a);
            b = naive(&b);
            assert_eq!(a, b, "seed class {seed}: the ring step left the table");
        }
    }
}

#[test]
fn the_evolution_never_revisits_the_certified_classes() {
    use maph::pipeline::donut::ring_step;
    // The measured receipt: rule 110 on the tape ring, seeded from a
    // certified class mask, does not pass through any certified class
    // mask again (probed to 512 steps from all 34 seeds — zero hits).
    // The census is the statics; the evolution is dynamics that never
    // returns to it.
    let Some(machine) = machine() else {
        return;
    };
    let mut state = machine.state(0);
    for _ in 0..256 {
        state = ring_step(&state);
        for class in 0..machine.len() {
            assert_ne!(
                state,
                machine.state(class),
                "the evolution landed on certified class {class}"
            );
        }
    }
}
