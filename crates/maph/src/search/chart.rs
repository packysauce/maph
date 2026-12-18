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

/// Build the p-adic chart of the action of `generators` on `0..n`.
pub fn build(generators: &[Perm], n: usize) -> Chart {
    let group_elements = group::closure(generators, n);
    let order = group_elements.len();
    let primes = prime_factors(order);
    let mut layers = Vec::new();
    for &p in &primes {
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
        layers.push(Layer {
            prime: p,
            sylow_order: sylow.len(),
            orbits,
            row_orbit,
            row_label,
            has_fp_coordinates,
            orbit_rank,
        });
    }
    Chart {
        n,
        order,
        primes,
        layers,
    }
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
pub fn stratum_total(chart: &Chart, layer: &Layer) -> usize {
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

/// Partition the rows by their tuple of layer orbit indices. A mask constant on every cell is
/// determined by orbit membership alone, before any within-orbit coordinate is used.
pub fn joint_cells(chart: &Chart) -> Vec<Vec<usize>> {
    let mut map: std::collections::BTreeMap<Vec<usize>, Vec<usize>> =
        std::collections::BTreeMap::new();
    for row in 0..chart.n {
        let key: Vec<usize> = chart
            .layers
            .iter()
            .map(|layer| layer.row_orbit[row])
            .collect();
        map.entry(key).or_default().push(row);
    }
    map.into_values().collect()
}
