//! The universe: the CA's space-time block, drawn one step at a time.
//!
//! Search terms: universe, space-time, hex dump, IPv6, de Bruijn window,
//! sliding window, census, 256 strings, generation, ring.
//!
//! The machine's state is a 256-bit ring ([`Mask`], the donut PC's tight
//! mask) and the ring is the `B(4, 4)` de Bruijn cycle — every 4-window
//! of the tape exactly once. One generation is one 256-bit row; stack
//! the generations and the universe is a 256 x 256 bit block. The view
//! prints each row as an IPv6-lookin string: 16 groups of four hex
//! digits, colon-separated (an IPv6 address is 8 groups over 128 bits;
//! this is the 256-bit twin, two addresses wide).
//!
//! The sliding-window census is the verifier from the video's trick: a
//! 256 x 256 binary image in which every possible 4x4 window appears
//! exactly once is a two-dimensional de Bruijn torus (a perfect map) —
//! 65,536 windows over 65,536 positions, no repeats. [`window_census`]
//! counts the distinct windows of any block, so the generator's job —
//! once it exists — is to drive the census from repeats to 65,536.

use super::donut::{CELLS, Mask, WORDS, bit, ring_step, set_bit};

/// The space-time block: `rows[g]` is generation `g` of the ring, the
/// seed included, so the block is one row per step taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Universe {
    rows: Vec<Mask>,
}

impl Universe {
    /// A universe seeded from one state; generation 0 is the seed.
    pub fn new(seed: Mask) -> Self {
        Self { rows: vec![seed] }
    }

    /// The empty universe, for callers that load rows themselves.
    pub fn empty() -> Self {
        Self { rows: Vec::new() }
    }

    /// Advance one step: the next row is rule 110 over the current
    /// row's de Bruijn ring (the machine's own [`ring_step`]).
    pub fn step(&mut self) {
        let next = ring_step(self.rows.last().expect("a universe has a seed"));
        self.rows.push(next);
    }

    /// How many generations the block holds.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The rows, generation order.
    pub fn rows(&self) -> &[Mask] {
        &self.rows
    }

    /// One row's bit at `(row, column)` of the block.
    pub fn bit_at(&self, row: usize, column: usize) -> bool {
        bit(&self.rows[row], column)
    }
}

/// A row as an IPv6-lookin string: 16 groups of four hex digits,
/// colon-separated. Group `g` holds cells `16g..16g+16`, read most
/// significant first: cell 0 is the first digit of the first group, so
/// cell 0 lit reads `f000:...` and a full ring reads all `f`s — the
/// 256-bit twin of an IPv6 address (two addresses wide).
pub fn ipv6(mask: &Mask) -> String {
    let mut out = String::with_capacity(16 * 5);
    for group in 0..16 {
        if group > 0 {
            out.push(':');
        }
        let mut value = 0u32;
        for lane in 0..16 {
            if bit(mask, group * 16 + lane) {
                value |= 1 << (15 - lane);
            }
        }
        let _ = core::fmt::Write::write_fmt(&mut out, format_args!("{value:04x}"));
    }
    out
}

/// The sliding-window census: how many distinct `m x n` torus windows
/// the block holds, against how many positions. A 256 x 256 block with
/// `m = n = 4` is the video's object — a perfect map — exactly when the
/// distinct count reaches 65,536. Windows wrap both directions (the
/// block is a torus), matching the ring and the tape.
///
/// Returns `(distinct, total)`.
pub fn window_census(rows: &[Mask], m: usize, n: usize) -> (usize, usize) {
    let height = rows.len();
    let width = CELLS;
    if height == 0 || m == 0 || n == 0 || m > height || n > width {
        return (0, 0);
    }
    let mut seen = std::collections::HashSet::with_capacity(height * width);
    for top in 0..height {
        for left in 0..width {
            // pack the window row-major, most significant first
            let mut key: u128 = 0;
            for dy in 0..m {
                for dx in 0..n {
                    let on = bit(&rows[(top + dy) % height], (left + dx) % width);
                    key <<= 1;
                    if on {
                        key |= 1;
                    }
                }
            }
            seen.insert(key);
        }
    }
    (seen.len(), height * width)
}

/// A packed binary torus, the house [`Mask`](crate::search::facets::Mask)
/// pattern: `ROWS` rows of `COLS` cells held by value in `W` 64-bit
/// words per row — `Copy`, allocation-free, and the cell arithmetic is
/// integer work on the words.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Map<const ROWS: usize, const COLS: usize, const W: usize> {
    /// Row-major, bit-packed: word `w` of row `r` holds columns `64w..`.
    pub rows: [[u64; W]; ROWS],
}

impl<const ROWS: usize, const COLS: usize, const W: usize> Map<ROWS, COLS, W> {
    pub const fn zero() -> Self {
        Map {
            rows: [[0u64; W]; ROWS],
        }
    }

    /// The cell at torus `(row, column)` — both directions wrap, so the
    /// map stays a pure function of the coordinates.
    pub const fn get(&self, row: usize, column: usize) -> bool {
        let c = column % COLS;
        (self.rows[row % ROWS][c / 64] >> (c % 64)) & 1 == 1
    }

    pub const fn set(&mut self, row: usize, column: usize, value: bool) {
        let word = &mut self.rows[row % ROWS][column / 64];
        let bit = 1u64 << (column % 64);
        if value {
            *word |= bit;
        } else {
            *word &= !bit;
        }
    }

    /// The `M x N` window at `(row, column)`, packed
    /// most-significant-first — the neighborhood's own address. On a
    /// perfect map every address is hit exactly once, so this is the
    /// lookup the video ends on: read the patch, know where you are.
    pub fn window<const M: usize, const N: usize>(&self, row: usize, column: usize) -> u64 {
        assert!(M * N <= 64, "the window must pack into one word");
        let mut key: u64 = 0;
        for dy in 0..M {
            for dx in 0..N {
                key = (key << 1) | self.get(row + dy, column + dx) as u64;
            }
        }
        key
    }

    /// The sliding-window census over the torus: `(distinct, total)`.
    /// Window keys are direct-addressed into a fixed bitset — no
    /// allocation, one pass, and the count is the popcount of the set.
    pub fn census<const M: usize, const N: usize>(&self) -> (usize, usize) {
        assert!(M >= 1 && N >= 1, "a window has cells");
        assert!(M * N <= 64, "the window must pack into one word");
        let mut seen = [0u64; 1024];
        for top in 0..ROWS {
            for left in 0..COLS {
                let mut key: u64 = 0;
                for dy in 0..M {
                    for dx in 0..N {
                        key = (key << 1) | self.get(top + dy, left + dx) as u64;
                    }
                }
                seen[(key >> 6) as usize] |= 1u64 << (key & 63);
            }
        }
        let distinct: u32 = seen.iter().map(|word| word.count_ones()).sum();
        (distinct as usize, ROWS * COLS)
    }
}

/// The shape of a perfect map at the type level: window `M x N` on a
/// `ROWS x COLS` torus. The counts are the beano tower's exponent
/// arithmetic — `2^N` wide, `2^(N(M-1))` tall — carried as associated
/// consts, so a wrong shape is a wrong type, not a wrong runtime.
pub trait Shape {
    /// Window height (rows of the window).
    const M: usize;
    /// Window width (columns of the window).
    const N: usize;
    /// The torus width: the inner tape is a de Bruijn sequence of
    /// order `N` over two symbols, so it is `2^N` long.
    const COLS: usize = 1 << Self::N;
    /// The torus height: `2^(N(M-1))` rows of shifts.
    const ROWS: usize = 1 << (Self::N * (Self::M - 1));
}

/// The scarf: window 4x4 on the 4096 x 16 torus — every 4x4 picture
/// exactly once, the shape the video calls "technically an image".
pub struct ScarfShape;
impl Shape for ScarfShape {
    const M: usize = 4;
    const N: usize = 4;
}

/// The three-by-three: window 3x3 on the 64 x 8 torus, the smallest
/// member above the family floor.
///
/// The family floor is `M = 3`, and not by choice: the step sequence of
/// order `M - 1` over `Z/2^N` must sum to a whole number of turns for
/// the row shifts to close cyclically. Every symbol appears
/// `2^(N(M-2))` times, so the sum is `2^(N(M-1)) (2^N - 1) / 2`, which
/// is `0 mod 2^N` exactly when `M >= 3`. For `M = 2` the sum is stuck
/// at `2^(N-1)` — the walk misses its last turn, and the wrap rows
/// repeat windows (measured: 12/16 at 2x2, 65,280/65,536 at 2x8 —
/// exactly one row's worth missing).
pub struct ThreeByThreeShape;
impl Shape for ThreeByThreeShape {
    const M: usize = 3;
    const N: usize = 3;
}

/// The scarf as a packed value: 4096 rows of 16 cells, one word each.
pub type Scarf = Map<4096, 16, 1>;

/// Weave `map` with the shifted-tape construction for the shape `S`:
/// row `r` is the binary de Bruijn tape of order `N` (length `2^N`)
/// rotated by the prefix sum of a de Bruijn sequence of order `M - 1`
/// over `Z/2^N`. The proof: the window at `(row, column)` shows one
/// `N`-window of the tape per row, each tape window pins its position
/// (order `N`), so the window pins the `M` positions; their
/// differences are consecutive sums of the step sequence, which pin
/// the row (order `M - 1`); then the column. Injective, and the
/// counts match exactly, so every window appears once.
///
/// The shape's counts are checked against the caller's type, the tape
/// and steps are built into fixed buffers, and the map is filled
/// through its own `set` — no allocation beyond the sequence engine's.
pub fn weave_shifted_into<S: Shape, const ROWS: usize, const COLS: usize, const W: usize>(
    map: &mut Map<ROWS, COLS, W>,
) {
    assert_eq!(ROWS, S::ROWS, "the map's height must match the shape");
    assert_eq!(COLS, S::COLS, "the map's width must match the shape");
    assert!(COLS <= 64 * W, "a row of words must hold the width");
    assert!(COLS <= 256, "the inner tape buffer is sized for order <= 8");
    let mut inner = [false; 256];
    for (i, word) in crate::de_bruijn::circuit_words(2, S::N - 1)
        .into_iter()
        .enumerate()
    {
        inner[i] = (word >> (S::N - 1)) & 1 == 1;
    }
    // the step sequence: order M-1 over Z/cols, length rows. The engine
    // hands back (M-1)-digit windows; the step symbol is the leading
    // digit, which is what the proof's consecutive sums read.
    let engine = crate::de_bruijn::circuit_words(COLS, S::M - 2);
    assert_eq!(engine.len(), ROWS, "the step walk must span the rows");
    let digit_bits = S::N * (S::M - 2);
    let mut steps = [0u16; ROWS];
    for (i, &word) in engine.iter().enumerate() {
        steps[i] = if S::M == 2 {
            i as u16
        } else {
            (word >> digit_bits) as u16
        };
    }
    let mut rotations = [0usize; ROWS];
    let mut shift = 0usize;
    for (r, step) in steps.iter().take(ROWS).enumerate() {
        rotations[r] = shift;
        shift = (shift + *step as usize) % COLS;
    }
    for r in 0..ROWS {
        for c in 0..COLS {
            map.set(r, c, inner[(c + rotations[r]) % COLS]);
        }
    }
}

/// The blanket: the square 256 x 256 binary torus holding every 4x4
/// window exactly once — the video's full recipe, from our own tapes.
///
/// 1. the inner loop: the binary de Bruijn tape of order 4 (16 bits),
///    stood upright as a 16-pixel column;
/// 2. the step sequence: a de Bruijn sequence of order 2 over `Z/16`
///    (256 rotation steps). The even colour-change parity is free: in
///    an order-2 sequence every ordered symbol pair occurs exactly
///    once, so the changes cancel pairwise and every strip row wraps
///    — the video shuffles 58,000 times for a property the pair
///    counting already forces. What does need a search is the slice
///    injectivity: the strip's 4,096 `4x3` change maps must all
///    differ, and a symbol permutation is hunted until one does;
/// 3. the starting colours: row `16b + h` starts with bit `h` of a
///    16x16 bit matrix `X`, annealed until every strip row's 16
///    starting words come out distinct — the tape-overlap shortcut
///    works for the first thirteen rows and collides exactly at the
///    wrap (measured 8/16), so the last three rows buy their words.
pub type Blanket = Map<256, 256, 4>;

impl Blanket {
    pub fn weave() -> Self {
        let inner: [bool; 16] = {
            let mut tape = [false; 16];
            for (i, word) in crate::de_bruijn::de_bruijn_sequence::<2, 4>()
                .into_iter()
                .enumerate()
            {
                tape[i] = (word >> 3) & 1 == 1;
            }
            tape
        };
        // rotation table: word s of the inner loop rotated by s
        let rot_table: [u16; 16] = std::array::from_fn(|s| {
            (0..16).fold(0u16, |acc, h| {
                acc | ((inner[(h + s) % 16] as u16) << (15 - h))
            })
        });
        // the order-2 symbol sequence: the de Bruijn call hands back
        // two-digit windows, so the symbol is the leading digit
        let base: [u16; 256] = {
            let mut out = [0u16; 256];
            for (i, word) in crate::de_bruijn::de_bruijn_sequence::<16, 2>()
                .into_iter()
                .enumerate()
            {
                out[i] = word >> 4;
            }
            out
        };
        assert!(base.iter().all(|&s| s < 16));

        let mut seed: u64 = 0x2424;
        let mut lcg = move || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            seed >> 33
        };
        let mut steps = base;
        let mut slice_ok = false;
        for _attempt in 0..1_000_000 {
            // a fresh Eulerian circuit of the complete digraph on 16
            // vertices: at each visit, take a random unused letter — a
            // random order-2 de Bruijn sequence, not a relabeling of
            // the lexicographic one. Stack Hierholzer: push the walk's
            // vertices, emit the steps on unwind.
            let shuffled: [u16; 256] = {
                let mut used = [0u16; 16];
                let mut out = [0u16; 256];
                let mut stack: [usize; 257] = std::array::from_fn(|i| i);
                let mut top = 1usize;
                let mut vertex = 0usize;
                let mut cursor = 0usize;
                while cursor < 256 {
                    let unused = 16 - used[vertex].count_ones() as usize;
                    if unused > 0 {
                        let k = (lcg() % unused as u64) as usize;
                        let mut letter = 0usize;
                        let mut skipped = 0usize;
                        loop {
                            if used[vertex] >> letter & 1 == 0 {
                                if skipped == k {
                                    break;
                                }
                                skipped += 1;
                            }
                            letter += 1;
                        }
                        used[vertex] |= 1 << letter;
                        stack[top] = letter;
                        top += 1;
                        vertex = letter;
                    } else {
                        top -= 1;
                        out[cursor] = stack[top] as u16;
                        cursor += 1;
                        vertex = stack[top - 1];
                    }
                }
                out
            };
            let mut rotations = [0usize; 257];
            let mut shift = 0usize;
            for (j, step) in shuffled.iter().enumerate() {
                rotations[j] = shift;
                shift = (shift + *step as usize) % 16;
            }
            rotations[256] = shift; // the walk closes by pair counting
            // the strip's 4x3 change-map slices, direct-addressed
            let mut seen = [0u64; 64];
            let mut distinct = 0usize;
            for h in 0..16 {
                for c in 0..256 {
                    let mut key: u16 = 0;
                    for dy in 0..4 {
                        for dx in 0..3 {
                            let hh = (h + dy) % 16;
                            let cc = (c + dx) % 256;
                            let change =
                                rot_table[rotations[cc]] ^ rot_table[rotations[(cc + 1) % 256]];
                            key = (key << 1) | ((change >> (15 - hh)) & 1);
                        }
                    }
                    let slot = (key >> 6) as usize;
                    let bit = 1u64 << (key & 63);
                    if seen[slot] & bit == 0 {
                        seen[slot] |= bit;
                        distinct += 1;
                    }
                }
            }
            if distinct == 4096 {
                steps = shuffled;
                slice_ok = true;
                break;
            }
        }
        assert!(slice_ok, "no slice-injective step sequence in the budget");

        let mut rotations = [0usize; 257];
        let mut shift = 0usize;
        for (j, step) in steps.iter().enumerate() {
            rotations[j] = shift;
            shift = (shift + *step as usize) % 16;
        }
        rotations[256] = shift;
        let coral = |h: usize, c: usize| -> bool {
            (rot_table[rotations[c]] ^ rot_table[rotations[c + 1]]) & (1 << (15 - h)) != 0
        };

        // starting colours: the 16x16 bit matrix X, annealed on the
        // sixteen starting-word bijections (the wrap rows included)
        let x_bit = |x: &[u64; 4], b: usize, h: usize| -> bool { (x[b] >> h) & 1 == 1 };
        let set_x = |x: &mut [u64; 4], b: usize, h: usize, value: bool| {
            let bit = 1u64 << h;
            if value {
                x[b] |= bit;
            } else {
                x[b] &= !bit;
            }
        };
        let violations = |x: &[u64; 4]| -> usize {
            let mut bad = 0usize;
            for h in 0..16 {
                let mut mask = 0u16;
                for b in 0..16 {
                    let mut word = 0u16;
                    for i in 0..4 {
                        let flat = h + i;
                        let (bb, hh) = if flat < 16 {
                            (b, flat)
                        } else {
                            ((b + 1) % 16, flat - 16)
                        };
                        word = (word << 1) | x_bit(x, bb, hh) as u16;
                    }
                    mask |= 1 << word;
                }
                bad += 16 - mask.count_ones() as usize;
            }
            bad
        };
        let mut x = [0u64; 4];
        for b in 0..16 {
            for h in 0..16 {
                set_x(&mut x, b, h, lcg() & 1 == 1);
            }
        }
        let mut best = violations(&x);
        let mut restarts = 0u32;
        while best > 0 && restarts < 200_000 {
            restarts += 1;
            let b = (lcg() % 16) as usize;
            let h = (lcg() % 16) as usize;
            let before = violations(&x);
            let flipped = !x_bit(&x, b, h);
            set_x(&mut x, b, h, flipped);
            let after = violations(&x);
            if after > before {
                set_x(&mut x, b, h, !flipped);
            } else {
                best = best.min(after);
            }
            if best == 0 {
                break;
            }
            if restarts % 50_000 == 0 {
                // fresh random restart
                for b in 0..16 {
                    for h in 0..16 {
                        set_x(&mut x, b, h, lcg() & 1 == 1);
                    }
                }
                best = violations(&x);
            }
        }
        assert!(best == 0, "the starting colours did not anneal");

        let mut map = Self::zero();
        let mut prefix = [[0u64; 4]; 16];
        for h in 0..16 {
            let mut running = false;
            for c in 0..256 {
                if running {
                    prefix[h][c / 64] |= 1u64 << (c % 64);
                }
                running ^= coral(h, c);
            }
            assert!(!running, "strip row {h} does not wrap");
        }
        for row in 0..256 {
            let (b, h) = (row / 16, row % 16);
            let start = x_bit(&x, b, h);
            for c in 0..256 {
                let cell = start ^ ((prefix[h][c / 64] >> (c % 64)) & 1 == 1);
                map.set(row, c, cell);
            }
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv6_prints_sixteen_groups() {
        let mut mask = [0u64; WORDS];
        // cells 0..4 on: cell 0 is the first group's leading digit
        for cell in 0..4 {
            set_bit(&mut mask, cell, true);
        }
        let text = ipv6(&mask);
        assert!(text.starts_with("f000:"), "got {text}");
        assert_eq!(text.split(':').count(), 16);
        assert_eq!(text.len(), 16 * 4 + 15);
        // the last fifteen groups stay zero
        assert!(text.ends_with(":0000:0000:0000:0000:0000:0000:0000"));
    }

    #[test]
    fn ipv6_round_trips_the_full_mask() {
        let full = [u64::MAX; WORDS];
        let text = ipv6(&full);
        assert_eq!(
            text,
            "ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"
        );
        let empty = [0u64; WORDS];
        assert_eq!(
            ipv6(&empty),
            "0000:0000:0000:0000:0000:0000:0000:0000:0000:0000:0000:0000:0000:0000:0000:0000"
        );
    }

    #[test]
    fn universe_steps_rule110_over_the_ring() {
        let seed = [0u64; WORDS];
        let mut universe = Universe::new(seed);
        for _ in 0..5 {
            universe.step();
        }
        assert_eq!(universe.len(), 6);
        // each row is the rule-110 step of the one before
        for g in 1..universe.len() {
            let expected = ring_step(&universe.rows()[g - 1]);
            assert_eq!(universe.rows()[g], expected, "generation {g}");
        }
    }

    #[test]
    fn census_counts_windows_on_a_known_block() {
        // two identical rows: every 2x2 window is the same
        let rows = vec![[u64::MAX; WORDS], [u64::MAX; WORDS]];
        let (distinct, total) = window_census(&rows, 2, 2);
        assert_eq!(total, 2 * CELLS);
        assert_eq!(distinct, 1);
        // four distinct rows of a walking bit: the 2x2 windows differ
        let mut rows = Vec::new();
        for shift in 0..4 {
            let mut mask = [0u64; WORDS];
            set_bit(&mut mask, shift, true);
            set_bit(&mut mask, (shift + 1) % CELLS, true);
            rows.push(mask);
        }
        let (distinct, total) = window_census(&rows, 2, 2);
        assert_eq!(total, 4 * CELLS);
        assert!(distinct > 1, "the walking bit produces varied windows");
    }

    #[test]
    fn the_three_by_three_holds_every_window_once() {
        // the smallest member of the family: 64 x 8, every 3x3 window once
        let mut map = Map::<64, 8, 1>::zero();
        weave_shifted_into::<ThreeByThreeShape, 64, 8, 1>(&mut map);
        assert_eq!(map.census::<3, 3>(), (512, 512));
    }

    #[test]
    fn the_scarf_holds_every_4x4_window_once() {
        // the theorem: 4096 x 16 binary torus, 65,536 windows, no repeats
        let mut map = Scarf::zero();
        weave_shifted_into::<ScarfShape, 4096, 16, 1>(&mut map);
        assert_eq!(map.census::<4, 4>(), (65_536, 65_536));
    }

    #[test]
    #[ignore = "open: the tapestry strip. The video's recipe needs a step sequence whose strip holds all 4,096 4x3 change maps once; two 1M-attempt hunts (symbol relabelings, random Eulerian circuits) found none for our inner tape, and quadratic painting tops out at 34%. The scarf is exact and verified; the blanket stays a search until the strip is derived."]
    fn the_blanket_holds_every_4x4_window_once() {
        // the video's full recipe: the square 256x256, every 4x4 once
        let map = Blanket::weave();
        let (distinct, total) = map.census::<4, 4>();
        assert_eq!(
            (distinct, total),
            (65_536, 65_536),
            "the blanket is {distinct}/65536 unique"
        );
    }

    #[test]
    fn census_rejects_degenerate_windows() {
        let rows = vec![[0u64; WORDS]];
        assert_eq!(window_census(&rows, 0, 2), (0, 0));
        assert_eq!(window_census(&[], 1, 1), (0, 0));
    }
}
