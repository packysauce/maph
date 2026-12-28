//! Outcome quotient maps: the alphabet coarse-grainings a tight-vertex mask factors through.
//!
//! Search terms: outcome equivalence, coarse-graining, Pironio lifting, quotient torus, pullback,
//! effective outcomes, outcome partition.
//!
//! A class mask that only sees some blocks of each setting's outcome alphabet is the pullback of
//! a slice on a smaller torus (one coarse symbol per block). `outcome_partitions` reads those
//! blocks off the mask itself: two outcomes are equivalent at a setting when the mask is
//! invariant under swapping them (adjacent transpositions generate the setting's symmetric
//! group, so the invariant adjacent swaps generate the equivalence classes). `quotient_slice`
//! stores the smaller-torus indicator and refuses if the mask is not constant on a coarse cell;
//! `pullback_mask` expands the slice back to the full vertex set. The quat-rung forms
//! `quat_is_binary_pullback` is the fixed-size const twin used by the compile-time claim.

/// One setting's outcome alphabet split into blocks of outcomes the mask cannot tell apart.
pub type OutcomeBlocks = Vec<Vec<usize>>;

fn fibres(scenario: (usize, usize, usize, usize)) -> (usize, usize) {
    let (sa, oa, sb, ob) = scenario;
    (oa.pow(sa as u32), ob.pow(sb as u32))
}

/// Number of deterministic strategy vertices of the scenario.
pub fn vertex_count(scenario: (usize, usize, usize, usize)) -> usize {
    let (fa, fb) = fibres(scenario);
    fa * fb
}

/// Number of outcomes at coordinate `coord`: Alice's settings `0..sa`, then Bob's `0..sb`.
pub fn coordinate_outcomes(scenario: (usize, usize, usize, usize), coord: usize) -> usize {
    let (sa, oa, _sb, ob) = scenario;
    if coord < sa { oa } else { ob }
}

fn answers(scenario: (usize, usize, usize, usize), v: usize) -> Vec<usize> {
    let (sa, oa, sb, ob) = scenario;
    let (_fa_n, fb_n) = fibres(scenario);
    let fa = v / fb_n;
    let fb = v % fb_n;
    let mut out = Vec::with_capacity(sa + sb);
    for x in 0..sa {
        out.push((fa / oa.pow(x as u32)) % oa);
    }
    for y in 0..sb {
        out.push((fb / ob.pow(y as u32)) % ob);
    }
    out
}

fn swap_outcome_image(
    scenario: (usize, usize, usize, usize),
    v: usize,
    coord: usize,
    k: usize,
) -> usize {
    let (sa, oa, _sb, ob) = scenario;
    let (_fa_n, fb_n) = fibres(scenario);
    let mut fa = v / fb_n;
    let mut fb = v % fb_n;
    let (outcomes, place, alice) = if coord < sa {
        (oa, oa.pow(coord as u32), true)
    } else {
        let y = coord - sa;
        (ob, ob.pow(y as u32), false)
    };
    let value = if alice {
        (fa / place) % outcomes
    } else {
        (fb / place) % outcomes
    };
    let swapped = if value == k {
        k + 1
    } else if value == k + 1 {
        k
    } else {
        value
    };
    if alice {
        fa = fa - value * place + swapped * place;
    } else {
        fb = fb - value * place + swapped * place;
    }
    fa * fb_n + fb
}

fn mask_bit(mask: &[u64], v: usize) -> bool {
    mask.get(v / 64)
        .map(|w| (w >> (v % 64)) & 1 == 1)
        .unwrap_or(false)
}

fn root(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

/// The outcome-equivalence blocks of one coordinate: outcomes joined when the mask is
/// invariant under swapping them. Blocks are ordered by their least member.
pub fn outcome_partition(
    mask: &[u64],
    scenario: (usize, usize, usize, usize),
    coord: usize,
) -> OutcomeBlocks {
    let outcomes = coordinate_outcomes(scenario, coord);
    let n = vertex_count(scenario);
    let mut parent: Vec<usize> = (0..outcomes).collect();
    for k in 0..outcomes.saturating_sub(1) {
        let mut invariant = true;
        for v in 0..n {
            let w = swap_outcome_image(scenario, v, coord, k);
            if mask_bit(mask, v) != mask_bit(mask, w) {
                invariant = false;
                break;
            }
        }
        if invariant {
            let a = root(&mut parent, k);
            let b = root(&mut parent, k + 1);
            if a != b {
                parent[b] = a;
            }
        }
    }
    let mut roots: Vec<usize> = Vec::new();
    let mut blocks: Vec<Vec<usize>> = Vec::new();
    for o in 0..outcomes {
        let r = root(&mut parent, o);
        match roots.iter().position(|&x| x == r) {
            Some(i) => blocks[i].push(o),
            None => {
                roots.push(r);
                blocks.push(vec![o]);
            }
        }
    }
    blocks
}

/// The outcome-equivalence blocks of every coordinate, in the order needed by
/// `quotient_slice`: Alice's settings then Bob's.
pub fn outcome_partitions(
    mask: &[u64],
    scenario: (usize, usize, usize, usize),
) -> Vec<OutcomeBlocks> {
    let (sa, _oa, sb, _ob) = scenario;
    (0..sa + sb)
        .map(|coord| outcome_partition(mask, scenario, coord))
        .collect()
}

/// Number of effective (coarse) outcomes at each coordinate.
pub fn effective_outcomes(parts: &[OutcomeBlocks]) -> Vec<usize> {
    parts.iter().map(|b| b.len()).collect()
}

fn block_index(blocks: &OutcomeBlocks, outcome: usize) -> usize {
    blocks
        .iter()
        .position(|b| b.contains(&outcome))
        .expect("every outcome lies in a block")
}

fn coarse_cell(
    scenario: (usize, usize, usize, usize),
    parts: &[OutcomeBlocks],
    v: usize,
) -> (usize, usize) {
    let (sa, _oa, sb, _ob) = scenario;
    let ans = answers(scenario, v);
    let mut qa = 0usize;
    let mut stride = 1usize;
    for x in 0..sa {
        qa += block_index(&parts[x], ans[x]) * stride;
        stride *= parts[x].len();
    }
    let mut qb = 0usize;
    let mut stride = 1usize;
    for y in 0..sb {
        let coord = sa + y;
        qb += block_index(&parts[coord], ans[coord]) * stride;
        stride *= parts[coord].len();
    }
    (qa, qb)
}

/// The smaller-torus slice a mask pulls back from, together with the blocks it saw.
#[derive(Debug, Clone)]
pub struct QuotientSlice {
    /// effective outcomes per coordinate (Alice's settings then Bob's)
    pub effective: Vec<usize>,
    /// coarse Alice strategies
    pub rows: usize,
    /// coarse Bob strategies
    pub cols: usize,
    /// the outcome blocks of every coordinate
    pub blocks: Vec<OutcomeBlocks>,
    /// row-major coarse indicator, bit `row * cols + col`
    pub words: Vec<u64>,
}

impl QuotientSlice {
    /// The slice indicator at coarse cell `(row, col)`.
    pub fn bit(&self, row: usize, col: usize) -> bool {
        let i = row * self.cols + col;
        self.words
            .get(i / 64)
            .map(|w| (w >> (i % 64)) & 1 == 1)
            .unwrap_or(false)
    }

    /// Number of tight coarse cells.
    pub fn popcount(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }
}

/// Read the quotient slice for a given block partition. Refuses if the mask is not constant on a
/// coarse cell (i.e. the partition is not a true quotient of the mask).
pub fn quotient_slice(
    mask: &[u64],
    scenario: (usize, usize, usize, usize),
    parts: &[OutcomeBlocks],
) -> Result<QuotientSlice, String> {
    let (sa, _oa, sb, _ob) = scenario;
    if parts.len() != sa + sb {
        return Err(format!(
            "expected {} coordinate partitions, got {}",
            sa + sb,
            parts.len()
        ));
    }
    let effective = effective_outcomes(parts);
    let rows: usize = effective[..sa].iter().product();
    let cols: usize = effective[sa..].iter().product();
    let cells = rows * cols;
    let mut words = vec![0u64; cells.div_ceil(64)];
    let mut seen = vec![0u8; cells];
    for v in 0..vertex_count(scenario) {
        let (qa, qb) = coarse_cell(scenario, parts, v);
        let cell = qa * cols + qb;
        let one = mask_bit(mask, v);
        let tag = if one { 2u8 } else { 1u8 };
        if seen[cell] == 0 {
            seen[cell] = tag;
            if one {
                words[cell / 64] |= 1u64 << (cell % 64);
            }
        } else if seen[cell] != tag {
            return Err(format!("coarse cell ({qa}, {qb}) is not constant"));
        }
    }
    Ok(QuotientSlice {
        effective,
        rows,
        cols,
        blocks: parts.to_vec(),
        words,
    })
}

/// Partitions read from the mask, then its quotient slice.
pub fn quotient_of_mask(
    mask: &[u64],
    scenario: (usize, usize, usize, usize),
) -> Result<QuotientSlice, String> {
    let parts = outcome_partitions(mask, scenario);
    quotient_slice(mask, scenario, &parts)
}

/// Expand a quotient slice back to the full vertex mask.
pub fn pullback_mask(slice: &QuotientSlice, scenario: (usize, usize, usize, usize)) -> Vec<u64> {
    let n = vertex_count(scenario);
    let mut out = vec![0u64; n.div_ceil(64)];
    for v in 0..n {
        let (qa, qb) = coarse_cell(scenario, &slice.blocks, v);
        if slice.bit(qa, qb) {
            out[v / 64] |= 1u64 << (v % 64);
        }
    }
    out
}

/// Does the mask factor through its own outcome quotients? (Always true when `outcome_partition`
/// is read off the mask; exposed as the explicit pullback receipt.)
pub fn is_pullback(mask: &[u64], scenario: (usize, usize, usize, usize)) -> bool {
    match quotient_of_mask(mask, scenario) {
        Ok(slice) => pullback_mask(&slice, scenario) == mask,
        Err(_) => false,
    }
}

// ---- the quat rung (2,4,2,4), const twin for the compile-time claim --------------------------

const fn quat_bit(mask: &[u64; 4], v: usize) -> bool {
    (mask[v / 64] >> (v % 64)) & 1 == 1
}

const fn quat_swap_image(v: usize, coord: usize, k: usize) -> usize {
    let fa = v / 16;
    let fb = v % 16;
    let mut digits = [fa % 4, fa / 4, fb % 4, fb / 4];
    let d = digits[coord];
    digits[coord] = if d == k {
        k + 1
    } else if d == k + 1 {
        k
    } else {
        d
    };
    (digits[0] + 4 * digits[1]) * 16 + digits[2] + 4 * digits[3]
}

const fn quat_invariant(mask: &[u64; 4], coord: usize, k: usize) -> bool {
    let mut v = 0usize;
    while v < 256 {
        if quat_bit(mask, v) != quat_bit(mask, quat_swap_image(v, coord, k)) {
            return false;
        }
        v += 1;
    }
    true
}

const fn quat_block_count(mask: &[u64; 4], coord: usize) -> usize {
    let mut done = [false; 4];
    let mut count = 0usize;
    let mut o = 0usize;
    while o < 4 {
        if !done[o] {
            let mut class = [false; 4];
            class[o] = true;
            let mut changed = true;
            while changed {
                changed = false;
                let mut k = 0usize;
                while k < 3 {
                    if quat_invariant(mask, coord, k) {
                        if class[k] && !class[k + 1] {
                            class[k + 1] = true;
                            changed = true;
                        }
                        if class[k + 1] && !class[k] {
                            class[k] = true;
                            changed = true;
                        }
                    }
                    k += 1;
                }
            }
            let mut i = 0usize;
            while i < 4 {
                if class[i] {
                    done[i] = true;
                }
                i += 1;
            }
            count += 1;
        }
        o += 1;
    }
    count
}

/// True when every setting's outcome equivalence has exactly two blocks — the mask is the
/// pullback of a binary-torus slice. The four coordinates are `(a0, a1, b0, b1)` in the
/// `(2,4,2,4)` vertex order `v = fa * 16 + fb`.
pub const fn quat_is_binary_pullback(mask: &[u64; 4]) -> bool {
    let mut coord = 0usize;
    while coord < 4 {
        if quat_block_count(mask, coord) != 2 {
            return false;
        }
        coord += 1;
    }
    true
}
