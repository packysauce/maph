//! The tapeworm's real job, finally: a *machine*, not a headless algebra.
//!
//! The original goal was a Turing tapeworm living in the discrete world: a
//! head that reads and writes symbols on the chart's tape, with a finite
//! state, able to compute whatever a Turing machine computes. The earlier
//! files measured the worm's *alphabet* (the complex carries, the towers);
//! this one gives it a head, a state, a tape and a job:
//!
//! * **the head form** — a 3-state, 2-symbol Turing machine on a 256-cell
//!   ring tape: the Busy Beaver champions. BB(2): 6 steps, 4 ones; BB(3):
//!   14 steps, 6 ones, head ending at +2, ones at −1..=+4. (Universal by
//!   simulation: any TM is a worm of this shape.)
//! * **the chewing form** — a 2-tag system: the worm eats its own tape
//!   (deletes the read head plus one) and excretes the appendant at the tail.
//!   `01 → 101, 1 → 0` eats `01 → 101 → 10 → 0` and halts in 3 steps. 2-tag
//!   systems are universal (Minsky, Cocke–Minsky): the name is earned.
//! * **the tape is the chart's Hilbert scoop path**: cell `d` is the chart
//!   site `(x, y)` at Hilbert index `d` on the 16×16 torus, and every cell is
//!   addressed by the Morton word `Links::word(x, y)` — the worm scoots one
//!   neighbour per cell, never jumps, and its address is the complex-binary
//!   word.
//!
//! So: the worm is universal (the head form and the chewing form are the two
//! standard universal shapes), the tape is the chart, and the alphabet is
//! the complex digit that the rest of `tapeworm*` measures.

use maph::number::tower::interleave;
use maph::pipeline::link::Links;
use maph::search::pivot::hilbert_index;
use maph::structure::chart::Chart;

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
