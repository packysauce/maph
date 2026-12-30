//! A generic p-adic chart of a finite permutation group action: for every prime `p` dividing the
//! group order, the Sylow-`p` subgroup's orbits on the rows and (when the action is a regular
//! elementary abelian `p`-group) base-`p` coordinates on each orbit. Together these layers are the
//! mixed-radix address of the rows; a prime that does not divide the group order has no layer.

use super::group::{self, Perm};

/// One prime layer: the Sylow-p orbits and, where available, base-p coordinate labels.
#[derive(Clone, Debug)]
pub struct Layer {
    pub prime: usize,
    pub sylow_order: usize,
    pub orbits: Vec<Vec<usize>>,
    pub row_orbit: Vec<usize>,
    /// Base-p coordinate within `row_orbit[row]`, or the position in the orbit when the action is
    /// not elementary abelian (see `has_fp_coordinates`).
    pub row_label: Vec<usize>,
    pub has_fp_coordinates: bool,
    pub orbit_rank: Vec<usize>,
}

/// The full chart: rows `0..n` addressed by the independent prime layers.
#[derive(Clone, Debug)]
pub struct Chart {
    pub n: usize,
    pub order: usize,
    pub primes: Vec<usize>,
    pub layers: Vec<Layer>,
}

fn prime_factors(mut x: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut d = 2usize;
    while d * d <= x {
        if x % d == 0 {
            out.push(d);
            while x % d == 0 {
                x /= d;
            }
        }
        d += 1;
    }
    if x > 1 {
        out.push(x);
    }
    out
}

/// Configuration for a chart: the target data and the primes to expose.
/// `primes: None` derives the primes from the group order (the only primes with non-trivial
/// Sylow subgroups).
#[derive(Clone, Copy)]
pub struct ChartConfig<'a> {
    pub generators: &'a [Perm],
    pub n: usize,
    pub primes: Option<&'a [usize]>,
}

impl<'a> ChartConfig<'a> {
    pub fn new(generators: &'a [Perm], n: usize) -> Self {
        ChartConfig {
            generators,
            n,
            primes: None,
        }
    }

    pub fn order(&self) -> usize {
        // Schreier–Sims chain product: no full group enumeration, so this survives large orders.
        group::order_from_generators(self.generators, self.n)
    }

    pub fn primes(&self) -> Vec<usize> {
        match self.primes {
            Some(ps) => ps.to_vec(),
            None => prime_factors(self.order()),
        }
    }

    /// Iterate the prime layers on demand: one Sylow computation per pulled layer.
    pub fn layers(&self) -> LayerIter<'a> {
        LayerIter {
            config: *self,
            primes: self.primes(),
            index: 0,
        }
    }

    /// Iterate `(p, rank stratum counts)` pairs.
    pub fn strata(
        &self,
    ) -> impl Iterator<Item = (usize, std::collections::BTreeMap<usize, usize>)> {
        self.layers()
            .map(|layer| (layer.prime, stratum_counts(&layer)))
    }

    /// Joint orbit cells across all pulled layers.
    pub fn joint_cells(&self) -> Vec<Vec<usize>> {
        let layers: Vec<Layer> = self.layers().collect();
        joint_cells_of(self.n, &layers)
    }

    /// Materialize the whole chart (kept for callers that want the owned struct).
    pub fn build(&self) -> Chart {
        let order = self.order();
        let primes = self.primes();
        let layers = self.layers().collect();
        Chart {
            n: self.n,
            order,
            primes,
            layers,
        }
    }
}

/// Iterator that computes prime layers one at a time from a `ChartConfig`.
pub struct LayerIter<'a> {
    config: ChartConfig<'a>,
    primes: Vec<usize>,
    index: usize,
}

impl<'a> Iterator for LayerIter<'a> {
    type Item = Layer;

    fn next(&mut self) -> Option<Layer> {
        let p = *self.primes.get(self.index)?;
        self.index += 1;
        Some(build_layer(self.config.generators, self.config.n, p))
    }
}

/// Lagrange/Sylow sanity checks on a layer: every orbit size is a power of `p` dividing
/// `|P| = sylow_order`, the orbits cover `n`, and the fixed-point count matches `n mod p`
/// (a p-group's non-fixed orbits have sizes divisible by p).
pub fn validate_layer(layer: &Layer, n: usize) -> Result<(), String> {
    let p = layer.prime;
    if p < 2 {
        return Err(format!("prime {p} is not prime"));
    }
    let mut v = layer.sylow_order;
    while v % p == 0 && v > 1 {
        v /= p;
    }
    if v != 1 || layer.sylow_order < 1 {
        return Err(format!(
            "Sylow order {} is not a power of {p}",
            layer.sylow_order
        ));
    }
    let mut total = 0usize;
    let mut fixed = 0usize;
    for (oi, orbit) in layer.orbits.iter().enumerate() {
        let size = orbit.len();
        if layer.sylow_order % size != 0 {
            return Err(format!(
                "orbit {oi} size {size} does not divide |P| {} (orbit-stabiliser)",
                layer.sylow_order
            ));
        }
        let mut q = size;
        while q % p == 0 && q > 1 {
            q /= p;
        }
        if q != 1 {
            return Err(format!("orbit {oi} size {size} is not a power of {p}"));
        }
        if p.pow(layer.orbit_rank[oi] as u32) != size {
            return Err(format!(
                "orbit {oi} rank {} does not match size {size}",
                layer.orbit_rank[oi]
            ));
        }
        total += size;
        if size == 1 {
            fixed += 1;
        }
    }
    if total != n {
        return Err(format!("orbits cover {total} rows, expected {n}"));
    }
    if fixed % p != n % p {
        return Err(format!(
            "fixed points {fixed} not congruent to n={n} mod {p}"
        ));
    }
    Ok(())
}

/// Build one prime layer of the action of `generators` on `0..n`.
pub fn build_layer(generators: &[Perm], n: usize, p: usize) -> Layer {
    let sylow = group::sylow_p_subgroup(generators, n, p);
    let orbits = group::orbits_of_group(&sylow, n);
    let mut row_orbit = vec![usize::MAX; n];
    let mut row_label = vec![0usize; n];
    let mut orbit_rank = Vec::new();
    let mut has_fp_coordinates = true;
    for (oi, orbit) in orbits.iter().enumerate() {
        let mut rank = 0usize;
        let mut v = orbit.len();
        while v > 1 && v % p == 0 {
            v /= p;
            rank += 1;
        }
        orbit_rank.push(rank);
        for &row in orbit {
            row_orbit[row] = oi;
        }
        let (action, index) = group::action_on_orbit(&sylow, orbit);
        if v == 1 && group::is_abelian(&action) {
            if let Some((_basis, labels)) =
                group::regular_fp_coordinates(&action, orbit.len(), p, rank)
            {
                for (row, i) in index {
                    row_label[row] = labels[&i];
                }
                continue;
            }
        }
        has_fp_coordinates = false;
        let mut sorted = orbit.clone();
        sorted.sort_unstable();
        for (i, &row) in sorted.iter().enumerate() {
            row_label[row] = i;
        }
    }
    let layer = Layer {
        prime: p,
        sylow_order: sylow.len(),
        orbits,
        row_orbit,
        row_label,
        has_fp_coordinates,
        orbit_rank,
    };
    if let Err(e) = validate_layer(&layer, n) {
        panic!("layer p={p} failed Sylow/Lagrange validation: {e}");
    }
    layer
}

/// Build the eager p-adic chart of the action of `generators` on `0..n`.
pub fn build(generators: &[Perm], n: usize) -> Chart {
    ChartConfig::new(generators, n).build()
}

/// A prime layer's rank stratum counts: rank (orbit exponent `p^rank`) -> number of orbits.
pub fn stratum_counts(layer: &Layer) -> std::collections::BTreeMap<usize, usize> {
    let mut counts = std::collections::BTreeMap::new();
    for &rank in &layer.orbit_rank {
        *counts.entry(rank).or_insert(0usize) += 1;
    }
    counts
}

/// The layer's orbit-size polynomial written in `x`, descending rank, e.g. `2x^3 + 4x^2 + 2x`.
/// At `x = p` it evaluates to the number of rows covered by the layer.
pub fn stratum_polynomial(layer: &Layer) -> String {
    let counts = stratum_counts(layer);
    let mut terms = Vec::new();
    for (&rank, &count) in counts.iter().rev() {
        let term = match rank {
            0 => format!("{count}"),
            1 => format!("{count}x"),
            r => format!("{count}x^{r}"),
        };
        terms.push(term);
    }
    terms.join(" + ")
}

/// Evaluate a layer's stratum polynomial at its own prime — should recover the number of rows.
pub fn stratum_total(_chart: &Chart, layer: &Layer) -> usize {
    layer
        .orbit_rank
        .iter()
        .map(|&rank| layer.prime.pow(rank as u32))
        .sum()
}

/// A summary line for every layer: `p, polynomial, value at p, given n`.
pub fn strata_report(chart: &Chart) -> Vec<String> {
    chart
        .layers
        .iter()
        .map(|layer| {
            format!(
                "p={} sylow={} poly={} at p={} (rows {}) fp_coords={}",
                layer.prime,
                layer.sylow_order,
                stratum_polynomial(layer),
                stratum_total(chart, layer),
                chart.n,
                layer.has_fp_coordinates
            )
        })
        .collect()
}

/// Maximum rank exponent / coefficient row length for the fixed-size stratum algebra.
pub const MAX_RANKS: usize = 65;

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// A fixed-size coefficient row, descending rank, without heap allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoeffRow {
    pub coeffs: [usize; MAX_RANKS],
    pub len: usize,
}

impl CoeffRow {
    pub const fn empty() -> Self {
        CoeffRow {
            coeffs: [0; MAX_RANKS],
            len: 0,
        }
    }

    pub fn from_slice(s: &[usize]) -> Option<Self> {
        if s.len() > MAX_RANKS {
            return None;
        }
        let mut row = CoeffRow::empty();
        row.len = s.len();
        row.coeffs[..s.len()].copy_from_slice(s);
        Some(row)
    }

    pub fn as_slice(&self) -> &[usize] {
        &self.coeffs[..self.len]
    }
}

/// Normalised coefficient row of a layer's stratum polynomial: ranks must be contiguous, the
/// common scalar and monomial are stripped, and coefficients are returned highest rank first.
/// A layer whose counts are a Pascal row reduced by `gcd` and `x^min` returns e.g. `[1, 2, 1]`.
pub fn normalised_stratum_row(layer: &Layer) -> Option<CoeffRow> {
    let mut counts = [0usize; MAX_RANKS];
    let mut lo = usize::MAX;
    let mut hi = 0usize;
    for &rank in &layer.orbit_rank {
        if rank >= MAX_RANKS {
            return None;
        }
        counts[rank] += 1;
        lo = lo.min(rank);
        hi = hi.max(rank);
    }
    if lo == usize::MAX || hi - lo + 1 != counts[lo..=hi].iter().filter(|&&c| c > 0).count() {
        return None;
    }
    let mut row = CoeffRow::empty();
    row.len = hi - lo + 1;
    for (i, rank) in (lo..=hi).rev().enumerate() {
        row.coeffs[i] = counts[rank];
    }
    let g = row.as_slice().iter().copied().fold(0usize, gcd);
    if g > 1 {
        for c in &mut row.coeffs[..row.len] {
            *c /= g;
        }
    }
    Some(row)
}

/// One contiguous positive-rank block of a layer's stratum counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StratumBlock {
    pub lo: usize,
    pub hi: usize,
    pub row: CoeffRow,
}

/// Fixed-size list of contiguous positive-rank blocks (rank 0 fixed points are separate).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StratumBlocks {
    pub items: [Option<StratumBlock>; MAX_RANKS],
    pub len: usize,
}

impl StratumBlocks {
    pub fn as_slice(&self) -> &[Option<StratumBlock>] {
        &self.items[..self.len]
    }
}

/// Contiguous positive-rank blocks of a layer's stratum counts, each normalised by its scalar.
/// Rank 0 (fixed points) is excluded: it is a separate stratum, not part of the moving blocks.
pub fn stratum_blocks(layer: &Layer) -> StratumBlocks {
    let mut counts = [0usize; MAX_RANKS];
    for &rank in &layer.orbit_rank {
        if rank < MAX_RANKS {
            counts[rank] += 1;
        }
    }
    let mut out = StratumBlocks {
        items: [None; MAX_RANKS],
        len: 0,
    };
    let mut rank = 1usize;
    while rank < MAX_RANKS {
        if counts[rank] == 0 {
            rank += 1;
            continue;
        }
        let lo = rank;
        let mut hi = rank;
        while hi + 1 < MAX_RANKS && counts[hi + 1] > 0 {
            hi += 1;
        }
        let mut row = CoeffRow::empty();
        row.len = hi - lo + 1;
        for (i, r) in (lo..=hi).rev().enumerate() {
            row.coeffs[i] = counts[r];
        }
        let g = row.as_slice().iter().copied().fold(0usize, gcd);
        if g > 1 {
            for c in &mut row.coeffs[..row.len] {
                *c /= g;
            }
        }
        out.items[out.len] = Some(StratumBlock { lo, hi, row });
        out.len += 1;
        rank = hi + 1;
    }
    out
}

/// A Pascal row of `n` coefficients as a const array (descending, symmetric = ascending).
pub const fn pascal_row<const N: usize>() -> [usize; N] {
    let mut row = [0usize; N];
    let mut k = 0usize;
    let mut value: u128 = 1;
    while k < N {
        row[k] = value as usize;
        value = value * ((N - 1 - k) as u128) / ((k + 1) as u128);
        k += 1;
    }
    row
}

/// Partition the rows by their tuple of layer orbit indices. A mask constant on every cell is
/// determined by orbit membership alone, before any within-orbit coordinate is used.
pub fn joint_cells(chart: &Chart) -> Vec<Vec<usize>> {
    joint_cells_of(chart.n, &chart.layers)
}

/// Joint cells for an explicit slice of layers.
pub fn joint_cells_of(n: usize, layers: &[Layer]) -> Vec<Vec<usize>> {
    let mut map: std::collections::BTreeMap<Vec<usize>, Vec<usize>> =
        std::collections::BTreeMap::new();
    for row in 0..n {
        let key: Vec<usize> = layers.iter().map(|layer| layer.row_orbit[row]).collect();
        map.entry(key).or_default().push(row);
    }
    map.into_values().collect()
}
