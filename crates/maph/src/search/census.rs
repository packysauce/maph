//! The facet-class census: structural fingerprints of a certified family.
//!
//! The certified facet classes of a Bell polytope carry an addressing structure:
//! the tight-vertex masks behave like routed addresses, with a hierarchy of
//! coarse blocks, band-shaped regions, and a sparse alphabet of phase digits
//! under the scenario's outcome cycles. This module measures all of it from
//! the masks alone:
//!
//! - the **containment hierarchy** — which class's mask sits inside which,
//!   up to how many bits (the "subnet" relations);
//! - the **strategy-grid rectangle covers** — how many maximal all-tight
//!   rectangles each mask decomposes into (band structure);
//! - the **flag-trit decomposition** — each outcome coordinate is one anchor
//!   plus a cycled orbit (a 3-cycle with a fixed point for four outcomes; a
//!   full cycle over every outcome for three), and a mask is
//!   *closure-complete* on a coordinate when every cycled block is either
//!   wholly tight or wholly slack: it is blind to the cycle's phase;
//! - the **phase alphabet** — the cross-class vocabulary of grid blocks that
//!   discriminate cycle phases. If this alphabet is small and structured,
//!   facet generation reduces to enumerating legal (band, phase) signatures
//!   instead of sweeping.

use serde::Serialize;

/// One coordinate's flag-trit reading.
#[derive(Debug, Clone, Serialize)]
pub struct TritCoord {
    /// the outcome the cycled blocks are anchored on (the fixed point; zero
    /// for anchor-free full cycles)
    pub anchor: usize,
    /// cycled blocks wholly tight or wholly slack
    pub closed: usize,
    /// total cycled blocks on this coordinate
    pub total: usize,
}

impl TritCoord {
    /// The share of cycled blocks closed under the cycle.
    pub fn closure(&self) -> f64 {
        if self.total == 0 {
            1.0
        } else {
            self.closed as f64 / self.total as f64
        }
    }
}

/// One facet class's census row.
#[derive(Debug, Clone, Serialize)]
pub struct ClassRow {
    pub id: usize,
    /// tight vertices (the mask's popcount)
    pub m: usize,
    /// (class id, defect): this class's mask sits inside that class's, up to
    /// `defect` bits, listed for defects up to two
    pub inside: Vec<(usize, usize)>,
    /// greedy maximal-rectangle cover size in the strategy grid
    pub cover: usize,
    /// the flag-trit reading of the row (party-A) coordinate
    pub trit_a: TritCoord,
    /// the flag-trit reading of the column (party-B) coordinate
    pub trit_b: TritCoord,
    /// grid blocks that discriminate a cycle phase on either coordinate
    pub phase_cells: usize,
}

/// The whole-family census report.
#[derive(Debug, Clone, Serialize)]
pub struct CensusReport {
    pub scenario: (usize, usize, usize, usize),
    pub classes: Vec<ClassRow>,
    /// (class id, count): classes containing at least two others up to two
    /// bits — the aggregates of the hierarchy, sorted by count
    pub contains: Vec<(usize, usize)>,
    /// the distinct phase-discriminating block positions across all classes,
    /// as (grid line, strategy prefix) pairs, per coordinate
    pub phase_alphabet_a: Vec<(usize, usize)>,
    pub phase_alphabet_b: Vec<(usize, usize)>,
}

/// The tight cells of one mask in the strategy grid: vertex `v` indexes the
/// pair `(row, col)` with `row` the first party's strategy (one per
/// deterministic behaviour) and `col` the second's.
fn cells(words: &[u64], _rows: usize, cols: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (wi, &w) in words.iter().enumerate() {
        for j in 0..64 {
            if (w >> j) & 1 == 1 {
                let v = wi * 64 + j;
                out.push((v / cols, v % cols));
            }
        }
    }
    out
}

/// How many bits of `a` fall outside `b` — the containment defect of `a`
/// inside `b`.
pub fn containment_defect(a: &[u64], b: &[u64]) -> usize {
    a.iter()
        .zip(b.iter())
        .map(|(&x, &y)| (x & !y).count_ones() as usize)
        .sum()
}

/// The greedy maximal-rectangle cover count: from every remaining cell grow
/// the widest tight run along its row, extend downward while the whole run
/// stays tight, take the largest rectangle, remove it, repeat. A
/// band-structured mask covers in a handful of rectangles; a phase-resolved
/// one shatters.
pub fn rectangle_cover(cells: &[(usize, usize)], rows: usize, cols: usize) -> usize {
    let mut remaining: std::collections::HashSet<(usize, usize)> = cells.iter().copied().collect();
    let mut rects = 0usize;
    while !remaining.is_empty() {
        let tight = |r: usize, c: usize| remaining.contains(&(r, c));
        let mut best: Option<(usize, usize, usize, usize, usize)> = None; // (area, r0, r1, c0, c1)
        for &(r0, c0) in &remaining {
            let mut c1 = c0;
            while c1 + 1 < cols && tight(r0, c1 + 1) {
                c1 += 1;
            }
            let mut r1 = r0;
            'grow: while r1 + 1 < rows {
                for c in c0..=c1 {
                    if !tight(r1 + 1, c) {
                        break 'grow;
                    }
                }
                r1 += 1;
            }
            let area = (r1 - r0 + 1) * (c1 - c0 + 1);
            if best.map(|(a, ..)| area > a).unwrap_or(true) {
                best = Some((area, r0, r1, c0, c1));
            }
        }
        let Some((_, r0, r1, c0, c1)) = best else {
            break;
        };
        for r in r0..=r1 {
            for c in c0..=c1 {
                remaining.remove(&(r, c));
            }
        }
        rects += 1;
    }
    rects
}

/// The cycled low digits for one coordinate's outcome count: for four
/// outcomes, the three non-anchor digits (a 3-cycle with a fixed point); for
/// three, the full digit set (the cycle covers every outcome, anchor-free);
/// for two or fewer, nothing — there is no phase structure to read.
fn cycled_digits(outcomes: usize, anchor: usize) -> Vec<usize> {
    match outcomes {
        4 => (0..4).filter(|&o| o != anchor).collect(),
        3 => vec![0, 1, 2],
        _ => Vec::new(),
    }
}

/// The flag-trit reading of one coordinate. A strategy is a mixed-radix
/// number over the settings, each digit an outcome; the reading cycles the
/// last setting's digit (place value one) and fixes the prefix. Every cycled
/// block shares a grid line and a prefix; the reading counts how many such
/// blocks are wholly tight or wholly slack.
pub fn trit_reading(
    cells: &[(usize, usize)],
    anchor: usize,
    coordinate: char,
    rows: usize,
    cols: usize,
    outcomes: usize,
) -> TritCoord {
    let tight: std::collections::HashSet<(usize, usize)> = cells.iter().copied().collect();
    let cycled = cycled_digits(outcomes, anchor);
    let (lines, strat_span) = match coordinate {
        'b' => (rows, cols),
        _ => (cols, rows),
    };
    let mut closed = 0usize;
    let mut total = 0usize;
    for line in 0..lines {
        for prefix in 0..strat_span / outcomes.max(1) {
            let ins = cycled
                .iter()
                .filter(|&&o| {
                    let s = prefix * outcomes + o;
                    let cell = match coordinate {
                        'b' => (line, s),
                        _ => (s, line),
                    };
                    tight.contains(&cell)
                })
                .count();
            if ins == 0 || ins == cycled.len() {
                closed += 1;
            }
            total += 1;
        }
    }
    TritCoord {
        anchor,
        closed,
        total,
    }
}

/// The best anchor for one coordinate: the fixed outcome maximising closure.
/// For anchor-free outcome counts the reading is identical across choices.
pub fn best_anchor(
    cells: &[(usize, usize)],
    coordinate: char,
    rows: usize,
    cols: usize,
    outcomes: usize,
) -> TritCoord {
    let mut best: Option<TritCoord> = None;
    for anchor in 0..outcomes.max(1) {
        let reading = trit_reading(cells, anchor, coordinate, rows, cols, outcomes);
        if best
            .as_ref()
            .map(|b| reading.closed > b.closed)
            .unwrap_or(true)
        {
            best = Some(reading);
        }
    }
    best.expect("at least one anchor exists")
}

/// The phase-discriminating blocks of one coordinate under its anchor: the
/// cycled blocks that are neither wholly tight nor wholly slack, as
/// `(grid line, strategy prefix)` pairs.
fn phase_blocks(
    cells: &[(usize, usize)],
    anchor: usize,
    coordinate: char,
    rows: usize,
    cols: usize,
    outcomes: usize,
) -> Vec<(usize, usize)> {
    let tight: std::collections::HashSet<(usize, usize)> = cells.iter().copied().collect();
    let cycled = cycled_digits(outcomes, anchor);
    let (lines, strat_span) = match coordinate {
        'b' => (rows, cols),
        _ => (cols, rows),
    };
    let mut out = Vec::new();
    for line in 0..lines {
        for prefix in 0..strat_span / outcomes.max(1) {
            let ins = cycled
                .iter()
                .filter(|&&o| {
                    let s = prefix * outcomes + o;
                    let cell = match coordinate {
                        'b' => (line, s),
                        _ => (s, line),
                    };
                    tight.contains(&cell)
                })
                .count();
            if ins != 0 && ins != cycled.len() {
                out.push((line, prefix));
            }
        }
    }
    out
}

/// Run the whole census over a family of tight-vertex masks for one scenario.
pub fn census(scenario: (usize, usize, usize, usize), masks: &[Vec<u64>]) -> CensusReport {
    let (sa, oa, sb, ob) = scenario;
    let rows = oa.pow(sa as u32);
    let cols = ob.pow(sb as u32);
    let mut classes = Vec::new();
    for (i, mask) in masks.iter().enumerate() {
        let cells = cells(mask, rows, cols);
        let trit_a = best_anchor(&cells, 'a', rows, cols, oa);
        let trit_b = best_anchor(&cells, 'b', rows, cols, ob);
        let phase_cells = (trit_a.total - trit_a.closed) + (trit_b.total - trit_b.closed);
        let my_m: usize = mask.iter().map(|w| w.count_ones() as usize).sum();
        let mut inside = Vec::new();
        for (j, other) in masks.iter().enumerate() {
            if i == j {
                continue;
            }
            let defect = containment_defect(mask, other);
            let other_m: usize = other.iter().map(|w| w.count_ones() as usize).sum();
            if defect <= 2 && my_m <= other_m + 2 {
                inside.push((j + 1, defect));
            }
        }
        inside.sort();
        classes.push(ClassRow {
            id: i + 1,
            m: my_m,
            inside,
            cover: rectangle_cover(&cells, rows, cols),
            trit_a,
            trit_b,
            phase_cells,
        });
    }

    // the aggregates: who contains the most others, up to two bits
    let mut contains = Vec::new();
    for (j, _) in masks.iter().enumerate() {
        let fits = classes
            .iter()
            .filter(|c| c.id != j + 1 && c.inside.iter().any(|&(id, _)| id == j + 1))
            .count();
        if fits >= 2 {
            contains.push((j + 1, fits));
        }
    }
    contains.sort_by(|a, b| b.1.cmp(&a.1));

    // the phase alphabets: the cross-class vocabulary of discriminating blocks
    let mut alphabet_a = Vec::new();
    let mut alphabet_b = Vec::new();
    for mask in masks {
        let cells = cells(mask, rows, cols);
        let ra = best_anchor(&cells, 'a', rows, cols, oa);
        let rb = best_anchor(&cells, 'b', rows, cols, ob);
        for block in phase_blocks(&cells, ra.anchor, 'a', rows, cols, oa) {
            if !alphabet_a.contains(&block) {
                alphabet_a.push(block);
            }
        }
        for block in phase_blocks(&cells, rb.anchor, 'b', rows, cols, ob) {
            if !alphabet_b.contains(&block) {
                alphabet_b.push(block);
            }
        }
    }
    alphabet_a.sort();
    alphabet_b.sort();

    CensusReport {
        scenario,
        classes,
        contains,
        phase_alphabet_a: alphabet_a,
        phase_alphabet_b: alphabet_b,
    }
}
