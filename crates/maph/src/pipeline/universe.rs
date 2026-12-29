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

/// Read one cell of the block's newest row (the current state).
pub fn current(rows: &[Mask], cell: usize) -> bool {
    bit(rows.last().expect("a universe has a seed"), cell)
}

/// Set one cell of the block's newest row.
pub fn set_current(rows: &mut [Mask], cell: usize, value: bool) {
    let last = rows.len() - 1;
    set_bit(&mut rows[last], cell, value);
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
    fn census_rejects_degenerate_windows() {
        let rows = vec![[0u64; WORDS]];
        assert_eq!(window_census(&rows, 0, 2), (0, 0));
        assert_eq!(window_census(&[], 1, 1), (0, 0));
    }
}
