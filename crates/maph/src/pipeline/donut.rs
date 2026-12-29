//! The donut PC's machine core: the certified class masks as an executable
//! automaton on the 16x16 torus.
//!
//! Search terms: donut, program counter, PC, class graph, XOR delta, tight
//! mask, Bell polytope machine, ISA, torus grid, cord scan, moved bits.
//!
//! The web page (`playground/visual/donut_pc.html`) renders the machine; this
//! module *is* the machine. The state is the 256-bit tight-vertex mask (the
//! certified class from the (2,4,2,4) checkpoint), the instruction is the
//! delta (the moved bits between two classes), the execution is the XOR, and
//! the 256 bits lay on the 16x16 torus through the row-major cord scan. The
//! bit at torus cell (`row`, `column`) is bit `16*row + column` of the mask,
//! so the grid wraps exactly like the window's donut. Nothing here floats:
//! every step is an integer XOR over the banked masks, so the automaton is
//! exact by construction and a display that agrees with it is *verified*, not
//! styled. The checkpoint parse stays with the caller (`search::gale_dd`), so
//! this module depends only on the cord's scan and holds no file IO.
//!
//! The ISA, one line per word:
//!
//! - the state = the 256-bit mask (one certified class of 34),
//! - the instruction = the delta, `state[from] ^ state[to]` (the moved bits),
//! - the execution = the XOR (`step`),
//! - the program = the class graph, walked by [`Machine::program`] (the
//!   lowest-numbered outgoing class, deterministic) or by an operator's edge
//!   choice.

use crate::structure::cord::{ColumnMajor, Expansion, RowMajor};

/// The machine's faithful cellular automaton: **rule 110 through the
/// machine's own two lanes**, run on the de Bruijn tape ring.
///
/// The #246 bridge measured the composition bit-for-bit: the delta-XOR
/// core (the registered rule-90 step evaluated on `(center, right)`),
/// corrected by the value-indexed zero-set AND selection — together they
/// are Wolfram rule 110 exactly:
///
/// ```text
///   next = (c ^ r) ^ (c & r & !l)     the two lanes, one rule
/// ```
///
/// The ring is the tape: the 256 words of `B(4, 4)`
/// (`number::de_bruijn_sequence::<4, 4>`) as cells, each cell's
/// neighbours its shift-neighbours on the tape — so the CA's space is the
/// de Bruijn ring the donut draws, one cell per dot, and a certified
/// class mask is a legal seed.
pub fn ring_step(state: &Mask) -> Mask {
    let tape = crate::de_bruijn::de_bruijn_sequence::<4, 4>();
    let mut positions = [0usize; CELLS];
    for (position, &word) in tape.iter().enumerate() {
        positions[word as usize] = position;
    }
    let mut out = [0u64; WORDS];
    for cell in 0..CELLS {
        let position = positions[cell];
        let left = bit(state, tape[(position + CELLS - 1) % CELLS] as usize);
        let center = bit(state, cell);
        let right = bit(state, tape[(position + 1) % CELLS] as usize);
        if (center ^ right) ^ (center & right & !left) {
            set_bit(&mut out, cell, true);
        }
    }
    out
}

/// The lanes' rule on one neighbourhood — the compositing kernel
/// [`ring_step`] applies, exposed so tests can check it against the
/// Wolfram table directly.
pub fn lane_rule(left: bool, center: bool, right: bool) -> bool {
    (center ^ right) ^ (center & right & !left)
}

/// The torus side: 16x16 cells.
pub const SIDE: usize = 16;
/// The torus's cell count: 256 bits, one Bell polytope vertex per cell.
pub const CELLS: usize = SIDE * SIDE;
/// The mask's u64 words: 4 x 64 = 256 bits.
pub const WORDS: usize = 4;

/// The certified class masks as a machine.
#[derive(Clone, Debug)]
pub struct Machine {
    /// The scenario the checkpoint was walked at (`(2, 4, 2, 4)`).
    pub scenario: [usize; 4],
    /// The certified class masks, in the checkpoint's class order.
    pub states: Vec<[u64; WORDS]>,
}

/// A mask in machine form: four u64 words.
pub type Mask = [u64; WORDS];

impl Machine {
    /// Validate the parsed checkpoint into a machine: every mask four words,
    /// every class distinct. The parse (which stays in `search::gale_dd`)
    /// hands over `Vec<Vec<u64>>`; this is where the shape becomes fixed.
    pub fn new(scenario: [usize; 4], states: Vec<Vec<u64>>) -> Result<Self, String> {
        if states.is_empty() {
            return Err("a machine needs at least one class".to_string());
        }
        let mut fixed = Vec::with_capacity(states.len());
        for (class, mask) in states.iter().enumerate() {
            if mask.len() != WORDS {
                return Err(format!(
                    "class {class} carries {} words, the ISA's state is {WORDS}",
                    mask.len()
                ));
            }
            let mut word = [0u64; WORDS];
            word.copy_from_slice(mask);
            if fixed[..].contains(&word) {
                return Err(format!("class {class} repeats an earlier class's mask"));
            }
            fixed.push(word);
        }
        Ok(Self {
            scenario,
            states: fixed,
        })
    }

    /// The machine's class count.
    pub fn len(&self) -> usize {
        self.states.len()
    }

    /// Whether the machine has no classes.
    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    /// The class's state, copied out.
    pub fn state(&self, class: usize) -> Mask {
        self.states[class]
    }

    /// The instruction `from -> to`: the moved bits, `state[from] ^ state[to]`.
    ///
    /// Executing it on `state[from]` ([`step`]) lands exactly on `state[to]` —
    /// that identity is the checkpoint's own class census, restated as code.
    pub fn delta(&self, from: usize, to: usize) -> Mask {
        let mut delta = [0u64; WORDS];
        for (d, (a, b)) in delta
            .iter_mut()
            .zip(self.states[from].iter().zip(self.states[to].iter()))
        {
            *d = a ^ b;
        }
        delta
    }

    /// The classes reachable from `from` by a nonzero delta (every other
    /// class: the census's masks are distinct, so every pair is an edge).
    pub fn outgoing(&self, from: usize) -> Vec<usize> {
        (0..self.len()).filter(|&to| to != from).collect()
    }

    /// The machine's default program: the census lap. The checkpoint's
    /// class order is the certified walk's discovery order, so stepping
    /// from class `i` to class `i + 1` (mod the census) replays the whole
    /// machine through every class and loops. An operator deviates by
    /// picking any edge ([`Machine::outgoing`]); the lap is the default.
    pub fn program(&self, from: usize) -> usize {
        (from + 1) % self.len()
    }

    /// The machine's full program as a repeated function: the census lap
    /// from `start`, `steps` classes long.
    pub fn program_walk(&self, start: usize, steps: usize) -> Vec<usize> {
        let mut trail = Vec::with_capacity(steps + 1);
        let mut class = start;
        trail.push(class);
        for _ in 0..steps {
            class = self.program(class);
            trail.push(class);
        }
        trail
    }
}

/// The execution: XOR the delta into the state. Four integer ops, exact.
pub fn step(state: &mut Mask, delta: &Mask) {
    for (word, d) in state.iter_mut().zip(delta.iter()) {
        *word ^= *d;
    }
}

/// The bit at torus cell `cell` (the row-major position `16*row + column`).
pub fn bit(state: &Mask, cell: usize) -> bool {
    (state[cell / 64] >> (cell % 64)) & 1 == 1
}

/// Write the bit at torus cell `cell`.
pub fn set_bit(state: &mut Mask, cell: usize, value: bool) {
    let word = &mut state[cell / 64];
    if value {
        *word |= 1u64 << (cell % 64);
    } else {
        *word &= !(1u64 << (cell % 64));
    }
}

/// The state's lit cell count.
pub fn popcount(state: &Mask) -> usize {
    state.iter().map(|w| w.count_ones() as usize).sum()
}

/// The state as the 16x16 torus's row words: word `w`'s 64 bits pack rows
/// `4w..4w+4`, little-endian inside the word.
pub fn rows(state: &Mask) -> [u16; SIDE] {
    let mut grid = [0u16; SIDE];
    for (row, cell) in grid.iter_mut().enumerate() {
        let shift = 16 * (row % 4);
        *cell = ((state[row / 4] >> shift) & 0xffff) as u16;
    }
    grid
}

/// The state as the torus's 256 cells, in the row-major scan order.
pub fn cord(state: &Mask) -> [bool; CELLS] {
    RowMajor.expand(&rows(state))
}

/// The state as the torus's 256 cells, in the column-major scan order (the
/// transposed reading of the same grid).
pub fn cord_transposed(state: &Mask) -> [bool; CELLS] {
    ColumnMajor.expand(&rows(state))
}

/// Fold a 256-cell cord back into a state under the row-major scan (the
/// inverse of [`cord`]).
pub fn from_cord(cells: &[bool; CELLS]) -> Mask {
    use crate::structure::cord::Contraction;
    let grid: [u16; SIDE] = RowMajor.contract(cells);
    let mut state = [0u64; WORDS];
    for (row, word) in grid.iter().enumerate() {
        state[row / 4] |= (*word as u64) << (16 * (row % 4));
    }
    state
}

/// The ray's block norms, the Gaussian block read the web page's levels
/// panel shows: per Alice block, per Bob block, then the joint rows.
pub fn norms(ray: &[i128], scenario: [usize; 4]) -> Vec<i128> {
    let (sa, oa, sb, ob) = (scenario[0], scenario[1], scenario[2], scenario[3]);
    let norm = |c1: i128, c2: i128, c3: i128| -> i128 {
        let a = -c2;
        let b = c1 - c3;
        a * a + b * b
    };
    let mut out = Vec::new();
    let mut base = 0usize;
    for _ in 0..sa {
        out.push(norm(ray[base], ray[base + 1], ray[base + 2]));
        base += oa - 1;
    }
    for _ in 0..sb {
        out.push(norm(ray[base], ray[base + 1], ray[base + 2]));
        base += ob - 1;
    }
    for _ in 0..(sa * sb) {
        for _ in 0..(oa - 1) {
            out.push(norm(ray[base], ray[base + 1], ray[base + 2]));
            base += ob - 1;
        }
    }
    out
}

/// Whether every nonzero block of the ray is primitive (the web page's
/// `prim` flag): each block's `gcd(a, b)` is one, where the block is the
/// Gaussian integer `a + b i` with `a = -c2`, `b = c1 - c3`.
pub fn primitive(ray: &[i128], scenario: [usize; 4]) -> bool {
    let (sa, oa, sb, ob) = (scenario[0], scenario[1], scenario[2], scenario[3]);
    let gcd = |mut x: i128, mut y: i128| -> i128 {
        while y != 0 {
            let t = x % y;
            x = y;
            y = t;
        }
        x.abs()
    };
    let mut base = 0usize;
    for _ in 0..(sa + sb) {
        let a = -ray[base + 1];
        let b = ray[base] - ray[base + 2];
        if !(a == 0 && b == 0) && gcd(a, b) != 1 {
            return false;
        }
        base += 3;
    }
    for _ in 0..(sa * sb) {
        for _ in 0..(oa - 1) {
            let a = -ray[base + 1];
            let b = ray[base] - ray[base + 2];
            if !(a == 0 && b == 0) && gcd(a, b) != 1 {
                return false;
            }
            base += ob - 1;
        }
    }
    true
}
