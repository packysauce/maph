//! The dyadic renormalization tower: truncation facts, the two wire
//! directions, determinism.

use maph::pipeline::nca::{Nca, ScalarField, preset};
use maph::pipeline::renorm::{MANTISSA_BITS, Tower, guard_for_level, truncate};

fn worms() -> Nca {
    preset("worms").expect("the worms preset").0
}

#[test]
fn the_mantissa_truncation_is_idempotent_and_relative_bounded() {
    let values = [0.001f32, 0.1, 0.3, 0.5, 0.75, 0.999, 1.0, 1.5, 6.5, 31.9];
    for guard in 1..=MANTISSA_BITS {
        for x in values {
            let t = truncate(x, guard);
            assert_eq!(truncate(t, guard), t, "idempotent at guard {guard} x {x}");
            let bound = if guard == MANTISSA_BITS {
                0.0
            } else {
                x * 2f32.powi(-(guard as i32))
            };
            assert!(
                (x - t).abs() <= bound + 1e-7 * x,
                "relative bound at guard {guard} x {x}: got {}",
                (x - t).abs()
            );
            // the low mantissa bits are zero
            let dropped = MANTISSA_BITS - guard;
            if dropped > 0 {
                assert_eq!(
                    t.to_bits() & ((1u32 << dropped) - 1),
                    0,
                    "low bits at guard {guard}"
                );
            }
            // scale-covariant: truncating 2x is 2 * truncating x
            assert_eq!(
                truncate(2.0 * x, guard),
                2.0 * t,
                "scale at guard {guard} x {x}"
            );
        }
    }
    // the guard ladder loses three bits per rung, never below one
    assert_eq!(
        (0..=8).map(guard_for_level).collect::<Vec<_>>(),
        vec![23, 20, 17, 14, 11, 8, 5, 2, 1]
    );
}

#[test]
fn the_tower_is_made_of_dyadic_boards() {
    let tower = Tower::new(8, worms(), 1);
    let sides: Vec<usize> = tower.rungs.iter().map(|r| r.side).collect();
    assert_eq!(sides, vec![8, 4, 2, 1]);
    assert_eq!(tower.total_cells(), 64 + 16 + 4 + 1);
    for r in &tower.rungs {
        assert_eq!(r.field.width, r.side);
        assert_eq!(r.field.height, r.side);
        assert_eq!(r.field.cells.len(), r.side * r.side);
    }
    // a side-256 tower is 4/3 of the leaf board (87381 cells)
    let wide = Tower::new(256, worms(), 1);
    assert_eq!(wide.rungs.len(), 9);
    assert_eq!(wide.total_cells(), 87381);
    // default wires are present
    assert_eq!(wide.up, 0.5);
    assert_eq!(wide.down, 0.25);
}

#[test]
fn up_is_the_truncated_block_mean() {
    let mut tower = Tower::new(4, worms(), 7);
    tower.up = 1.0;
    tower.down = 0.0;
    let stepped: Vec<ScalarField> = tower.rungs.iter().map(|r| r.field.step(&r.rule)).collect();
    let error = tower.step();
    // rung 1 is exactly the truncated 2x2 block means of the stepped rung 0
    for py in 0..2 {
        for px in 0..2 {
            let mut sum = 0.0f32;
            for dy in 0..2 {
                for dx in 0..2 {
                    sum += stepped[0].cells[(2 * py + dy) * 4 + 2 * px + dx];
                }
            }
            let rep = truncate(sum * 0.25, tower.rungs[1].guard);
            assert_eq!(
                tower.rungs[1].field.cells[py * 2 + px],
                rep,
                "parent ({px},{py})"
            );
        }
    }
    // rung 2 is exactly the truncated mean of the stepped rung 1 (the up pass
    // reads pure stepped children, not mixed ones)
    let mut sum = 0.0f32;
    for i in 0..4 {
        sum += stepped[1].cells[i];
    }
    assert_eq!(
        tower.rungs[2].field.cells[0],
        truncate(sum * 0.25, tower.rungs[2].guard)
    );
    // the fine rung had no up wire and no down wire: exactly its own step
    assert_eq!(tower.rungs[0].field, stepped[0]);
    // the recorded truncation errors stay under 2^-guard (values in [0,1])
    for j in 1..tower.rungs.len() {
        let bound = 2f32.powi(-(tower.rungs[j].guard as i32));
        assert!(
            error[j] <= bound + 1e-7,
            "rung {j} truncation error {} above bound {bound}",
            error[j]
        );
    }
}

#[test]
fn down_broadcasts_the_mixed_parent() {
    let mut tower = Tower::new(8, worms(), 3);
    tower.up = 0.0;
    tower.down = 1.0;
    let stepped: Vec<ScalarField> = tower.rungs.iter().map(|r| r.field.step(&r.rule)).collect();
    tower.step();
    // the top rung has nothing above it and no up wire: its own step exactly
    assert_eq!(tower.rungs[3].field, stepped[3]);
    // every lower rung is the broadcast of the rung above it after the tick
    for j in 0..3 {
        let p = tower.rungs[j + 1].side;
        let c = tower.rungs[j].side;
        for y in 0..c {
            for x in 0..c {
                let parent = tower.rungs[j + 1].field.cells[(y / 2) * p + (x / 2)];
                assert_eq!(
                    tower.rungs[j].field.cells[y * c + x],
                    parent,
                    "rung {j} at ({x},{y})"
                );
            }
        }
    }
}

#[test]
fn coupled_ticks_are_deterministic_bounded_and_felt() {
    let mut a = Tower::new(16, worms(), 0xabc);
    let mut b = Tower::new(16, worms(), 0xabc);
    for _ in 0..12 {
        a.step();
        b.step();
    }
    assert_eq!(a.rungs, b.rungs, "same seed, same tower");
    for r in &a.rungs {
        for &v in &r.field.cells {
            assert!(
                (0.0..=1.0).contains(&v),
                "rung {} value {v} out of [0,1]",
                r.level
            );
        }
    }
    // the wires are felt: with coupling 0 the fine board evolves differently
    let mut open = Tower::new(16, worms(), 5);
    open.up = 0.0;
    open.down = 0.0;
    let mut wired = Tower::new(16, worms(), 5);
    wired.up = 0.5;
    wired.down = 0.5;
    for _ in 0..8 {
        open.step();
        wired.step();
    }
    assert_ne!(
        open.rungs[0].field.cells, wired.rungs[0].field.cells,
        "the wires must reach the fine board"
    );
}
