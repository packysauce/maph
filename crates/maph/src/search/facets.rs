//! Facets of a polytope by **double description** -- the enumerator, at run time, with a certificate.
//!
//! The compile-time claims in [`crate`] are bounded sweeps: they check what is small enough to check in the compiler.
//! Deciding the facet list of a polytope is not that. It is a search over the polytope's structure whose answer is a
//! set of inequalities, and the search belongs where the crate's other run-time searches live -- this module -- with
//! its own receipt: the inequalities, checked against the vertices, and the rank that says each one is a facet.
//!
//! # The algorithm
//!
//! A polytope is given by its **vertices**. Homogenise them (`(v, 1)` in one more dimension) and the facets of the
//! polytope are the extreme rays of the dual cone `{ y : y . (v, 1) >= 0 for every vertex v }`. Double description
//! computes those rays one inequality at a time:
//!
//! 1. Start from `d + 1` independent vertices: their dual cone is simplicial, and its `d + 1` rays are a basis of
//!    solutions of `d` of the inequalities picked out one at a time.
//! 2. Add the remaining vertices one at a time. A ray with `a . r > 0` survives; one with `< 0` dies; one with `= 0`
//!    survives and gains `a` in its zero set. Each **adjacent** pair `(p, q)` of opposite sign produces a new ray on
//!    the cutting hyperplane: `a.p * q - a.q * p`.
//! 3. Adjacency is combinatorial: `p` and `q` are adjacent when **no other ray vanishes on every row both vanish on**.
//!    That is a set-containment test on bit masks, not a rank computation, which is what makes the sweep affordable.
//!    The algebraic test (the rank of the common zero set is `d - 2`) says the same thing and costs a determinant
//!    per pair.
//!
//! # Two traps that cost a build
//!
//! - A ray is **directed**. Normalising a ray by its gcd is fine; also flipping its sign to a canonical one is not --
//!   it turns a facet `x <= 1` into its opposite and the sweep then misses facets without reporting anything wrong.
//!   The prototype this module replaces lost the whole `x <= 1` side of a square cube this way (a cube in two
//!   dimensions came out with three rays).
//! - The arithmetic is done in `i128` integers, and every ray is divided by its gcd after it is built. That keeps
//!   the numbers small for the scenarios here; where it would not, `checked_*` refuses rather than wrapping.

use crate::Frac;
use maph_macros::{cuda, metal};
use rayon::prelude::*;

/// Words in a zero-set bit mask. Eight words hold 512 rows; the `(2, 2, 4, 4)` vertex count is 256.
pub const WORDS: usize = 8;

/// Rows a bit mask can name. The guard in [`extreme_rays`] refuses more.
pub const CAPACITY: usize = WORDS * 64;

/// What an enumeration returns: the certificate, not just a count.
#[derive(Debug, Clone)]
pub struct Enumeration {
    /// How many deterministic behaviours there were.
    pub vertex_count: usize,
    /// The affine dimension of their convex hull.
    pub affine_dimension: usize,
    /// The facets, each an integer covector `(n, c)` in the affine coordinates, primitive and directed, so that
    /// `n . x + c >= 0` on every vertex. The list is not deduplicated by symmetry: it is every facet.
    pub facets: Vec<Vec<i128>>,
}

/// The sign of a fraction: `-1`, `0` or `1`. Denominators are positive by construction, so the numerator decides.
fn sign(value: &Frac) -> i8 {
    let n = value.numerator();
    if n == 0 {
        0
    } else if n > 0 {
        1
    } else {
        -1
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    if a < 0 {
        a = -a;
    }
    if b < 0 {
        b = -b;
    }
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// The deterministic behaviours of the scenario as rows over the full table `p(a, b | x, y)`.
///
/// Alice has `settings_a` settings with `outcomes_a` outcomes, Bob `settings_b` and `outcomes_b`; a deterministic
/// behaviour answers every setting with one outcome, so there are `outcomes_a^settings_a * outcomes_b^settings_b` of
/// them. Vertex order is Alice's answer function in the low-order mixed radix, then Bob's: with two settings and two
/// outcomes each this is `4 * f + g`, the numbering [`crate::local_polytope`] uses.
/// The deterministic strategy vertices, const width. The scenario's
/// four consts and the width `W` are bound by an inline const-assert —
/// rustc refuses a mismatched pair at compile time, the beano pattern
/// for the widths arithmetic can't live in the type position.
pub fn behaviours_const<
    const SA: usize,
    const OA: usize,
    const SB: usize,
    const OB: usize,
    const W: usize,
>() -> Vec<[i128; W]> {
    const {
        assert!(W == SA * SB * OA * OB, "the width must be SA*SB*OA*OB");
    }
    let fibres_a = OA.pow(SA as u32);
    let fibres_b = OB.pow(SB as u32);
    let mut out: Vec<[i128; W]> = Vec::with_capacity(fibres_a * fibres_b);
    for fa in 0..fibres_a {
        for fb in 0..fibres_b {
            let mut row = [0i128; W];
            // the answers of each setting, decoded from the fibre indices
            for x in 0..SA {
                let answer_a = (fa / OA.pow(x as u32)) % OA;
                for y in 0..SB {
                    let answer_b = (fb / OB.pow(y as u32)) % OB;
                    let cell = ((x * SB + y) * OA + answer_a) * OB + answer_b;
                    row[cell] = 1;
                }
            }
            out.push(row);
        }
    }
    out
}

pub fn behaviours(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<Vec<i128>> {
    let fibres_a = outcomes_a.pow(settings_a as u32);
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let dim = settings_a * settings_b * outcomes_a * outcomes_b;
    let mut out = Vec::with_capacity(fibres_a * fibres_b);
    for fa in 0..fibres_a {
        let answers_a: Vec<usize> = (0..settings_a)
            .map(|x| (fa / outcomes_a.pow(x as u32)) % outcomes_a)
            .collect();
        for fb in 0..fibres_b {
            let answers_b: Vec<usize> = (0..settings_b)
                .map(|y| (fb / outcomes_b.pow(y as u32)) % outcomes_b)
                .collect();
            let mut row = vec![0i128; dim];
            for (x, answer_a) in answers_a.iter().enumerate() {
                for (y, answer_b) in answers_b.iter().enumerate() {
                    let cell =
                        ((x * settings_b + y) * outcomes_a + answer_a) * outcomes_b + answer_b;
                    row[cell] = 1;
                }
            }
            out.push(row);
        }
    }
    out
}

/// The rank of a matrix over the rationals, by elimination.
pub fn rank(rows: &[Vec<Frac>]) -> usize {
    let mut m: Vec<Vec<Frac>> = rows.to_vec();
    if m.is_empty() {
        return 0;
    }
    let columns = m[0].len();
    let mut pivot_row = 0usize;
    for column in 0..columns {
        let mut pivot = None;
        for (r, row) in m.iter().enumerate().skip(pivot_row) {
            if !row[column].is_zero() {
                pivot = Some(r);
                break;
            }
        }
        let Some(p) = pivot else { continue };
        m.swap(pivot_row, p);
        let pivot_value = m[pivot_row][column];
        for cell in &mut m[pivot_row] {
            *cell = cell.div(&pivot_value);
        }
        let top: Vec<Frac> = m[pivot_row].clone();
        for (r, row) in m.iter_mut().enumerate() {
            if r != pivot_row && !row[column].is_zero() {
                let factor = row[column];
                for (cell, lead) in row.iter_mut().zip(top.iter()) {
                    *cell = cell.sub(&factor.mul(lead));
                }
            }
        }
        pivot_row += 1;
        if pivot_row == m.len() {
            break;
        }
    }
    pivot_row
}

/// A vector in the null space of `rows`, for the case that the space is one-dimensional.
fn null_vector(rows: &[Vec<Frac>], dim: usize) -> Vec<Frac> {
    let mut m: Vec<Vec<Frac>> = rows.to_vec();
    let mut pivots: Vec<usize> = Vec::new();
    let mut r = 0usize;
    for column in 0..dim {
        let mut pivot = None;
        for (row_index, row) in m.iter().enumerate().skip(r) {
            if !row[column].is_zero() {
                pivot = Some(row_index);
                break;
            }
        }
        let Some(p) = pivot else { continue };
        m.swap(r, p);
        let value = m[r][column];
        for cell in &mut m[r] {
            *cell = cell.div(&value);
        }
        let top: Vec<Frac> = m[r].clone();
        for (row_index, row) in m.iter_mut().enumerate() {
            if row_index != r && !row[column].is_zero() {
                let factor = row[column];
                for (cell, lead) in row.iter_mut().zip(top.iter()) {
                    *cell = cell.sub(&factor.mul(lead));
                }
            }
        }
        pivots.push(column);
        r += 1;
        if r == m.len() {
            break;
        }
    }
    let free: Vec<usize> = (0..dim).filter(|c| !pivots.contains(c)).collect();
    // one free column: set it to 1 and read the pivots back
    let mut out = vec![Frac::zero(); dim];
    let chosen = free[0];
    out[chosen] = Frac::one();
    for (i, column) in pivots.iter().enumerate() {
        out[*column] = m[i][chosen].neg();
    }
    out
}

/// Scale a rational vector by a *positive* rational to a primitive integer vector. Direction is preserved: this is
/// the only normalisation a ray may have.
pub fn integer_ray(vector: &[Frac]) -> Vec<i128> {
    let mut common = 1i128;
    for x in vector {
        common = common / gcd(common, x.denominator()) * x.denominator();
    }
    let mut integers: Vec<i128> = vector
        .iter()
        .map(|x| x.numerator() * (common / x.denominator()))
        .collect();
    let mut divisor = 0i128;
    for x in &integers {
        divisor = gcd(divisor, *x);
    }
    if divisor > 1 {
        for x in &mut integers {
            *x /= divisor;
        }
    }
    integers
}

fn dot_integers(a: &[i128], b: &[i128]) -> i128 {
    let mut total = 0i128;
    for (x, y) in a.iter().zip(b.iter()) {
        total = total
            .checked_add(x.checked_mul(*y).expect("a ray overflowed i128"))
            .expect("a dot product overflowed i128");
    }
    total
}

fn set_bit(mask: &mut [u64; WORDS], index: usize) {
    mask[index / 64] |= 1u64 << (index % 64);
}

/// The same test over only the words that can hold a bit so far: bits past the row being processed are never set.
fn contains_words(outer: &[u64; WORDS], inner: &[u64; WORDS], words: usize) -> bool {
    for word in 0..words {
        if inner[word] & outer[word] != inner[word] {
            return false;
        }
    }
    true
}

/// The extreme rays of `{ y : a . y >= 0 for every row a }`, by double description.
///
/// `rows` must span their space: pass homogenised vertices `(x, 1)` in the affine coordinates, whose rank is
/// `affine_dimension + 1` by construction.
pub fn extreme_rays(rows: &[Vec<Frac>]) -> Vec<Vec<i128>> {
    extreme_rays_capped(rows, usize::MAX).expect("no cap was set")
}

/// The same, abandoned (`None`) once a row's ray list exceeds `cap`.
///
/// The intermediate ray list is not monotone in the order the rows are given: at (2,2,4,3) the natural
/// order reaches 400 rays where a shuffled order of the same rows exceeds 10^5. A caller that can try
/// another order throws away a run that is blowing up here instead of waiting for the memory.
pub fn extreme_rays_capped(rows: &[Vec<Frac>], cap: usize) -> Option<Vec<Vec<i128>>> {
    let (rays, _masks, _done) = sweep_capped(rows, usize::MAX, cap)?;
    Some(rays)
}

/// One pass of the sweep, stopped once `stop_after` rows have been added.
///
/// Returns the rays, their zero-set masks, and which rows had been processed. The point of stopping early is
/// diagnostics: the state after `stop_after` rows is invariant under the stabiliser of the processed rows,
/// so it can be counted up to that symmetry.
pub fn sweep(
    rows: &[Vec<Frac>],
    stop_after: usize,
) -> (Vec<Vec<i128>>, Vec<[u64; WORDS]>, Vec<usize>) {
    sweep_capped(rows, stop_after, usize::MAX).expect("no cap was set")
}

/// The same as [`sweep`], abandoned (`None`) once a row's ray list exceeds `cap` rays.
pub fn sweep_capped(
    rows: &[Vec<Frac>],
    stop_after: usize,
    cap: usize,
) -> Option<(Vec<Vec<i128>>, Vec<[u64; WORDS]>, Vec<usize>)> {
    let (rays, masks, done, exceeded) = sweep_state(rows, stop_after, cap);
    if exceeded {
        None
    } else {
        Some((rays, masks, done))
    }
}

/// The sweep, returning where it stood when it stopped: the rays, their masks, the rows done, and whether
/// the cap was what stopped it.
///
/// The rays at that moment are valid inequalities of the cone of the rows done so far -- a large cheap sample
/// of covectors that the remaining rows then mostly keep (at (2,3,2,4) 13,187 of the 17,364 rays at the
/// peak are still facets at the end).
/// A persistent GPU sweep runner (`SWEEP_RUNNER=<path>`): stdin/stdout line protocol, spawned once per process.
struct SweepRunner {
    stdin: std::process::ChildStdin,
    out: std::io::BufReader<std::process::ChildStdout>,
    _child: std::process::Child,
}

fn sweep_runner() -> Option<&'static std::sync::Mutex<SweepRunner>> {
    static R: std::sync::OnceLock<Option<std::sync::Mutex<SweepRunner>>> =
        std::sync::OnceLock::new();
    R.get_or_init(|| {
        let path = std::env::var_os("SWEEP_RUNNER")?;
        let mut child = std::process::Command::new(path)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .ok()?;
        let stdin = child.stdin.take()?;
        let out = std::io::BufReader::new(child.stdout.take()?);
        Some(std::sync::Mutex::new(SweepRunner {
            stdin,
            out,
            _child: child,
        }))
    })
    .as_ref()
}

/// One row on the GPU: the row loop, the ray list, the dedupe and the masks are all Rust here; the
/// dispatcher only answers the two kernels (`dot_sign` for the sign split, `pair_if_adjacent` for the
/// fresh rays). Returns the state after all `pending` rows.
fn sweep_on_gpu(
    runner: &std::sync::Mutex<SweepRunner>,
    dim: usize,
    pending: &[usize],
    integer_rows: &[Vec<i128>],
    rays: &[i128],
    masks: &[[u64; WORDS]],
) -> Option<(Vec<Vec<i128>>, Vec<[u64; WORDS]>)> {
    use std::io::{BufRead, Write};
    let trace = std::env::var_os("SWEEP_RUNNER_TRACE").is_some();
    let min_shared = dim.saturating_sub(2);
    let fmt = |v: &[i128]| -> String {
        v.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut rays_flat: Vec<i128> = rays.to_vec();
    let mut masks_now: Vec<[u64; WORDS]> = masks.to_vec();
    let mut lock = runner.lock().unwrap();
    let mut line = String::new();
    for &r in pending {
        let a = &integer_rows[r];
        let live = rays_flat.len() / dim;
        // signs
        let mut req = format!("signs {live}\nrow {}\n", fmt(a));
        for t in 0..live {
            req.push_str(&format!(
                "ray {}\n",
                fmt(&rays_flat[t * dim..t * dim + dim])
            ));
        }
        req.push_str("end\n");
        if let Err(e) = lock
            .stdin
            .write_all(req.as_bytes())
            .and_then(|_| lock.stdin.flush())
        {
            if trace {
                eprintln!("gpu sweep: signs write failed: {e}");
            }
            return None;
        }
        line.clear();
        lock.out.read_line(&mut line).ok()?;
        let mut it = line.split_whitespace();
        if it.next()? != "signs" {
            if trace {
                eprintln!("gpu sweep: bad signs reply: {line:?}");
            }
            return None;
        }
        let mut signs: Vec<i32> = Vec::with_capacity(live);
        for tok in it.take(live) {
            signs.push(tok.parse().ok()?);
        }
        if signs.len() != live {
            return None;
        }
        let mut positive: Vec<usize> = Vec::new();
        let mut negative: Vec<usize> = Vec::new();
        let mut zero: Vec<usize> = Vec::new();
        for t in 0..live {
            if signs[t] > 0 {
                positive.push(t);
            } else if signs[t] < 0 {
                negative.push(t);
            } else {
                zero.push(t);
            }
        }
        // pairs: fresh rays in the order (p outer, q inner)
        let mut hits: Vec<(usize, usize, Vec<i128>)> = Vec::new();
        if !positive.is_empty() && !negative.is_empty() {
            let mut req = format!("pairs {live} {min_shared}\nrow {}\n", fmt(a));
            for t in 0..live {
                let m = masks_now[t];
                req.push_str(&format!(
                    "ray {} | {} {} {} {}\n",
                    fmt(&rays_flat[t * dim..t * dim + dim]),
                    m[0],
                    m[1],
                    m[2],
                    m[3]
                ));
            }
            req.push_str(&format!(
                "pos {}\n",
                positive
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
            req.push_str(&format!(
                "neg {}\n",
                negative
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
            req.push_str("end\n");
            if let Err(e) = lock
                .stdin
                .write_all(req.as_bytes())
                .and_then(|_| lock.stdin.flush())
            {
                if trace {
                    eprintln!("gpu sweep: pairs write failed: {e}");
                }
                return None;
            }
            line.clear();
            lock.out.read_line(&mut line).ok()?;
            let mut it = line.split_whitespace();
            if it.next()? != "n" {
                if trace {
                    eprintln!("gpu sweep: bad pairs reply: {line:?}");
                }
                return None;
            }
            let nhits: usize = it.next()?.parse().ok()?;
            for _ in 0..nhits {
                line.clear();
                lock.out.read_line(&mut line).ok()?;
                let mut it = line.split_whitespace();
                if it.next()? != "v" {
                    if trace {
                        eprintln!("gpu sweep: bad hit line: {:?}", &line[..line.len().min(80)]);
                    }
                    return None;
                }
                let pp: usize = it.next()?.parse().ok()?;
                let qq: usize = it.next()?.parse().ok()?;
                let mut ray = vec![0i128; dim];
                for v in ray.iter_mut() {
                    let lo: u64 = it.next()?.parse().ok()?;
                    let hi: u64 = it.next()?.parse().ok()?;
                    *v = (((hi as u128) << 64) | lo as u128) as i128;
                }
                hits.push((pp, qq, ray));
            }
            line.clear();
            lock.out.read_line(&mut line).ok()?;
            if !line.starts_with("done") {
                return None;
            }
        }
        // merge: carried positive + zero (with the row bit), then the fresh rays; dedupe as the CPU path
        let mut next_rays: Vec<i128> = Vec::new();
        let mut next_masks: Vec<[u64; WORDS]> = Vec::new();
        let mut buckets: std::collections::HashMap<u64, Vec<usize>> =
            std::collections::HashMap::new();
        for t in positive.iter().chain(zero.iter()) {
            let mut mask = masks_now[*t];
            if signs[*t] == 0 {
                set_bit(&mut mask, r);
            }
            let ray = &rays_flat[*t * dim..*t * dim + dim];
            match found(&next_rays, &buckets, dim, ray) {
                Some(at) => {
                    for w in 0..WORDS {
                        next_masks[at][w] |= mask[w];
                    }
                }
                None => {
                    seen(&mut next_rays, &mut buckets, dim, ray);
                    next_masks.push(mask);
                }
            }
        }
        for (pp, qq, ray) in hits {
            let mut mask = [0u64; WORDS];
            for w in 0..WORDS {
                mask[w] = masks_now[pp][w] & masks_now[qq][w];
            }
            set_bit(&mut mask, r);
            match found(&next_rays, &buckets, dim, &ray) {
                Some(at) => {
                    for w in 0..WORDS {
                        next_masks[at][w] |= mask[w];
                    }
                }
                None => {
                    seen(&mut next_rays, &mut buckets, dim, &ray);
                    next_masks.push(mask);
                }
            }
        }
        rays_flat = next_rays;
        masks_now = next_masks;
        if let Some(want) = std::env::var_os("SWEEP_DUMP_ROW") {
            if want.to_string_lossy() == r.to_string() {
                let total = masks_now.len();
                let stride = if total <= 50_000 { 1 } else { total / 1024 };
                let sampled: Vec<&[u64; WORDS]> = masks_now.iter().step_by(stride).collect();
                let mut bytes = Vec::with_capacity(4 + sampled.len() * 32);
                bytes.extend_from_slice(&(sampled.len() as u32).to_le_bytes());
                for m in &sampled {
                    for w in 0..WORDS {
                        bytes.extend_from_slice(&m[w].to_le_bytes());
                    }
                }
                std::fs::write("/tmp/sweep_masks.bin", &bytes).ok();
                eprintln!(
                    "gpu row {r}: dumped {} of {total} masks (stride {stride})",
                    sampled.len()
                );
            }
        }
        if trace {
            eprintln!(
                "gpu row {r}: {} rays ({} pos, {} neg, {} zero)",
                rays_flat.len() / dim,
                positive.len(),
                negative.len(),
                zero.len()
            );
        }
    }
    let count = rays_flat.len() / dim;
    let out_rays: Vec<Vec<i128>> = (0..count)
        .map(|t| rays_flat[t * dim..t * dim + dim].to_vec())
        .collect();
    Some((out_rays, masks_now))
}

pub fn sweep_state(
    rows: &[Vec<Frac>],
    stop_after: usize,
    cap: usize,
) -> (Vec<Vec<i128>>, Vec<[u64; WORDS]>, Vec<usize>, bool) {
    assert!(!rows.is_empty(), "no rows to enumerate");
    assert!(
        rows.len() <= CAPACITY,
        "the zero-set masks hold {CAPACITY} rows, and this polytope has {}",
        rows.len()
    );
    let dim = rows[0].len();
    let clock = std::time::Instant::now();
    let integer_rows: Vec<Vec<i128>> = rows.iter().map(|r| integer_ray(r)).collect();

    // d independent rows to start from
    let mut chosen: Vec<usize> = Vec::new();
    let mut span: Vec<Vec<Frac>> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let mut candidate = span.clone();
        candidate.push(row.clone());
        if rank(&candidate) > span.len() {
            span.push(row.clone());
            chosen.push(i);
            if span.len() == dim {
                break;
            }
        }
    }
    assert!(
        span.len() == dim,
        "the rows span only {} of {dim} dimensions",
        span.len()
    );

    // The rays sit end to end in one allocation: ray `t` is `rays[t * dim .. t * dim + dim]`. A
    // `Vec<Vec<i128>>` put every ray in its own block, so each pass over the rays chased a pointer per ray.
    let mut rays: Vec<i128> = Vec::new();
    let mut masks: Vec<[u64; WORDS]> = Vec::new();
    for j in 0..dim {
        let others: Vec<Vec<Frac>> = (0..dim)
            .filter(|t| *t != j)
            .map(|t| rows[chosen[t]].clone())
            .collect();
        let mut y = null_vector(&others, dim);
        if sign(&fold(&rows[chosen[j]], &y)) < 0 {
            y = y.iter().map(|x| x.neg()).collect();
        }
        rays.extend_from_slice(&integer_ray(&y));
        let mut mask = [0u64; WORDS];
        for (t, row) in chosen.iter().enumerate() {
            if t != j {
                set_bit(&mut mask, *row);
            }
        }
        masks.push(mask);
    }

    let mut done: Vec<usize> = chosen.clone();
    let mut processed = vec![false; rows.len()];
    let mut chosen_max = 0usize;
    for i in &chosen {
        processed[*i] = true;
        if *i > chosen_max {
            chosen_max = *i;
        }
    }
    // GPU path: if a runner is configured, run the pending rows' DD there instead of the CPU loop
    if let Some(runner) = sweep_runner() {
        // With an unbounded stop (the ridge sweeps call this with usize::MAX) every remaining row goes
        // to the GPU in one request: nothing but bookkeeping runs on the CPU. A finite stop still trims
        // the pending list so a caller reading an intermediate state gets exactly that state.
        let room = if stop_after >= rows.len() {
            rows.len()
        } else {
            stop_after.saturating_sub(done.len())
        };
        let pending: Vec<usize> = (0..rows.len())
            .filter(|i| !processed[*i])
            .take(room)
            .collect();
        if let Some((new_rays, new_masks)) =
            sweep_on_gpu(runner, dim, &pending, &integer_rows, &rays, &masks)
        {
            if std::env::var_os("SWEEP_RUNNER_TRACE").is_some() {
                eprintln!(
                    "gpu sweep: {} pending rows, {} rays",
                    pending.len(),
                    new_rays.len()
                );
            }
            done.extend(pending);
            return (new_rays, new_masks, done, false);
        }
    }
    for i in 0..rows.len() {
        if processed[i] {
            continue;
        }
        // stop before beginning another row: with the check here, `stop_after = dim` returns the initial
        // basis state, and `stop_after = dim + 1` the state after one row
        if done.len() >= stop_after {
            break;
        }
        let a = &integer_rows[i];
        if std::env::var_os("FACETS_TRACE").is_some() {
            eprintln!(
                "row {i}/{}: begin, {} rays at {:.1}s",
                rows.len(),
                rays.len() / dim,
                clock.elapsed().as_secs_f64()
            );
        }
        // the words that can hold a bit: any row index already processed, including the initial `chosen` rows,
        // whose indices are not bounded by `i`
        let top = if i > chosen_max { i } else { chosen_max };
        let words_used = top / 64 + 1;
        // The values a . r, not their signs: the new ray is a . p * q - a . q * p, so the magnitudes matter.
        // Using only the signs (that is, +-1 in place of a . p and a . q) gives q + p, which is on the cutting
        // hyperplane only when |a . p| == |a . q| -- an order-dependent bug.
        let dots: Vec<i128> = rays.chunks_exact(dim).map(|r| dot_integers(a, r)).collect();
        let live = dots.len();
        let positive: Vec<usize> = (0..live).filter(|t| dots[*t] > 0).collect();
        let negative: Vec<usize> = (0..live).filter(|t| dots[*t] < 0).collect();
        let zero: Vec<usize> = (0..live).filter(|t| dots[*t] == 0).collect();

        let mut next_rays: Vec<i128> = Vec::with_capacity((positive.len() + zero.len()) * dim);
        let mut next_masks: Vec<[u64; WORDS]> = Vec::new();
        // A duplicate is found by hashing the ray and comparing against the few rays in that bucket, so the
        // map no longer holds a clone of every ray: `HashMap<Vec<i128>, usize>` hashed `dim` `i128` and
        // allocated the key, once per ray per row.
        let mut buckets: std::collections::HashMap<u64, Vec<usize>> =
            std::collections::HashMap::new();
        for t in positive.iter().chain(zero.iter()) {
            let mut mask = masks[*t];
            if dots[*t] == 0 {
                set_bit(&mut mask, i);
            }
            let ray = &rays[*t * dim..*t * dim + dim];
            match found(&next_rays, &buckets, dim, ray) {
                Some(at) => {
                    for w in 0..WORDS {
                        next_masks[at][w] |= mask[w];
                    }
                }
                None => {
                    seen(&mut next_rays, &mut buckets, dim, ray);
                    next_masks.push(mask);
                }
            }
        }
        // The pair search is independent per `tp`, so it is a parallel map. Collection keeps the order
        // of `positive`, so the ray list comes out in the same order the sequential loop would give:
        // parallelism here is not allowed to change the answer.
        //
        // A posting-list index over the bits (`incidence[b]` = the rays whose zero set contains row b, so the
        // answer is an intersection of list) was tried and is WORSE here: intersecting ~dim-2 lists of
        // m/64 words costs thousands of word operations per pair, where the early-exit scan below usually finds
        // its witness in tens of rays. Measured (2,2,4,3): 2.7s with the scan, 23.7s with the index.
        // The witness against adjacency must vanish on every row in the pair's common zero set, so it sits in
        // the posting list of every one of those rows. Scanning the shortest of those lists instead of every
        // live ray is the same test over fewer candidates.
        let mut posting: Vec<Vec<usize>> = vec![Vec::new(); words_used * 64];
        for (t, mask) in masks.iter().take(live).enumerate() {
            for word in 0..words_used {
                let mut bits = mask[word];
                while bits != 0 {
                    posting[word * 64 + bits.trailing_zeros() as usize].push(t);
                    bits &= bits - 1;
                }
            }
        }
        // The scanner walks each candidate list in this order. A witness against adjacency is usually a ray
        // appended after the pair it kills, so the list is walked from its end: that alone cut the scan from
        // 40% to 17% of the candidates at (2,3,2,4).
        let order = std::env::var("FACETS_ORDER").unwrap_or_else(|_| "popdesc".to_string());
        match order.as_str() {
            "forward" => {}
            "reverse" => {
                for list in &mut posting {
                    list.reverse();
                }
            }
            "popdesc" => {
                let pop: Vec<u32> = masks
                    .iter()
                    .take(live)
                    .map(|m| (0..words_used).map(|w| m[w].count_ones()).sum())
                    .collect();
                for list in &mut posting {
                    list.sort_by(|a, b| pop[*b].cmp(&pop[*a]).then(b.cmp(a)));
                }
            }
            other => panic!("unknown FACETS_ORDER {other}"),
        }
        let produced: Vec<Vec<(Vec<i128>, [u64; WORDS])>> = positive
            .par_iter()
            .map(|tp| {
                let mut out: Vec<(Vec<i128>, [u64; WORDS])> = Vec::new();
                let mut checks = 0u64;
                let mut passes = 0u64;
                let mut candidates = 0u64;
                let mut found_any = 0u64;
                for tn in &negative {
                    let mut inter = [0u64; WORDS];
                    let mut shared = 0u32;
                    for word in 0..words_used {
                        inter[word] = masks[*tp][word] & masks[*tn][word];
                        shared += inter[word].count_ones();
                    }
                    // Adjacency needs the common zero set to have rank dim - 2, and the rank cannot exceed the
                    // number of rows in it: a pair sharing fewer rows than that is definitely not adjacent, and
                    // this costs a popcount rather than a scan of every ray.
                    if (shared as usize) < dim - 2 {
                        continue;
                    }
                    passes += 1;
                    // adjacent iff no third ray vanishes on everything both vanish on
                    let mut shortest: Option<&[usize]> = None;
                    for word in 0..words_used {
                        let mut bits = inter[word];
                        while bits != 0 {
                            let list = &posting[word * 64 + bits.trailing_zeros() as usize];
                            if shortest.is_none_or(|s: &[usize]| list.len() < s.len()) {
                                shortest = Some(list);
                            }
                            bits &= bits - 1;
                        }
                    }
                    let list = shortest.expect("a pair sharing dim - 2 rows shares a row");
                    candidates += list.len() as u64;
                    let mut adjacent = true;
                    for &other in list {
                        checks += 1;
                        if other != *tp
                            && other != *tn
                            && contains_words(&masks[other], &inter, words_used)
                        {
                            adjacent = false;
                            found_any += 1;
                            break;
                        }
                    }
                    if !adjacent {
                        continue;
                    }
                    let dp = dots[*tp];
                    let dq = dots[*tn];
                    let ray_p = &rays[*tp * dim..*tp * dim + dim];
                    let ray_n = &rays[*tn * dim..*tn * dim + dim];
                    let mut fresh = vec![0i128; dim];
                    for k in 0..dim {
                        fresh[k] = dp
                            .checked_mul(ray_n[k])
                            .and_then(|left| {
                                dq.checked_mul(ray_p[k])
                                    .and_then(|right| left.checked_sub(right))
                            })
                            .expect("a new ray overflowed i128");
                    }
                    let divisor = {
                        let mut g = 0i128;
                        for x in &fresh {
                            g = gcd(g, *x);
                        }
                        g
                    };
                    if divisor > 1 {
                        for x in &mut fresh {
                            *x /= divisor;
                        }
                    }
                    let mut mask = inter;
                    set_bit(&mut mask, i);
                    out.push((fresh, mask));
                }
                PRUNE.fetch_add(passes, std::sync::atomic::Ordering::Relaxed);
                SCAN.fetch_add(checks, std::sync::atomic::Ordering::Relaxed);
                ADJACENT.fetch_add(out.len() as u64, std::sync::atomic::Ordering::Relaxed);
                CANDIDATES.fetch_add(candidates, std::sync::atomic::Ordering::Relaxed);
                FOUND.fetch_add(found_any, std::sync::atomic::Ordering::Relaxed);
                out
            })
            .collect();
        // A new ray can coincide in direction with one already in the list (degenerate cones, or two adjacent
        // pairs producing the same direction). Its zero set is then the UNION of what each derivation proved
        // tight: dropping the second mask left an incomplete zero set, and adjacency tests downstream then
        // misjudged -- which showed up as facet counts that depended on the order of the rows
        // ((2,2,3,2) came out 48 for some orderings and 49, 50, 51, 52, 55 for others).
        for group in produced {
            for (fresh, mask) in group {
                match found(&next_rays, &buckets, dim, &fresh) {
                    Some(at) => {
                        for w in 0..WORDS {
                            next_masks[at][w] |= mask[w];
                        }
                    }
                    None => {
                        seen(&mut next_rays, &mut buckets, dim, &fresh);
                        next_masks.push(mask);
                    }
                }
            }
        }
        if std::env::var_os("FACETS_TRACE").is_some() {
            eprintln!(
                "row {i}/{}: {} rays ({} pos, {} neg) at {:.1}s",
                rows.len(),
                next_masks.len(),
                positive.len(),
                negative.len(),
                clock.elapsed().as_secs_f64()
            );
        }
        rays = next_rays;
        masks = next_masks;
        done.push(i);
        if masks.len() > cap {
            let rays: Vec<Vec<i128>> = rays.chunks_exact(dim).map(|r| r.to_vec()).collect();
            return (rays, masks, done, true);
        }
    }
    if std::env::var_os("FACETS_COUNT").is_some() {
        use std::sync::atomic::Ordering::Relaxed;
        let passes = PRUNE.load(Relaxed).max(1);
        let steps = SCAN.load(Relaxed);
        eprintln!(
            "counts: prune passes {passes}, adjacent {} ({:.2}% of passes), witness found {}, candidate lists total {} ({:.0} per pass), scan steps {steps} ({:.0} per pass, {:.1}% of the candidate lists)",
            ADJACENT.load(Relaxed),
            100.0 * ADJACENT.load(Relaxed) as f64 / passes as f64,
            FOUND.load(Relaxed),
            CANDIDATES.load(Relaxed),
            CANDIDATES.load(Relaxed) as f64 / passes as f64,
            steps as f64 / passes as f64,
            100.0 * steps as f64 / CANDIDATES.load(Relaxed).max(1) as f64,
        );
    }
    let rays: Vec<Vec<i128>> = rays.chunks_exact(dim).map(|r| r.to_vec()).collect();
    (rays, masks, done, false)
}

/// Where a ray already sits in the flat list, if it does.
fn found(
    rays: &[i128],
    buckets: &std::collections::HashMap<u64, Vec<usize>>,
    dim: usize,
    ray: &[i128],
) -> Option<usize> {
    buckets
        .get(&ray_hash(ray))?
        .iter()
        .copied()
        .find(|&at| &rays[at * dim..at * dim + dim] == ray)
}

/// Append a ray that is not in the list yet, and note which bucket it is in.
fn seen(
    rays: &mut Vec<i128>,
    buckets: &mut std::collections::HashMap<u64, Vec<usize>>,
    dim: usize,
    ray: &[i128],
) {
    let at = rays.len() / dim;
    rays.extend_from_slice(ray);
    buckets.entry(ray_hash(ray)).or_default().push(at);
}

fn ray_hash(ray: &[i128]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    ray.hash(&mut hasher);
    hasher.finish()
}

pub static PRUNE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static SCAN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static ADJACENT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Sum of the shortest candidate list over the passing pairs: what a full scan costs.
pub static CANDIDATES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Pairs whose witness was found in the list at all (the rest are adjacent).
pub static FOUND: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn fold(a: &[Frac], b: &[Frac]) -> Frac {
    let mut total = Frac::zero();
    for (x, y) in a.iter().zip(b.iter()) {
        total = total.add(&x.mul(y));
    }
    total
}

/// The affine coordinates of the vertices: full dimensional, exact, in `Q^k`.
///
/// Returns the coordinates and `k`. Vertices are mapped by picking an affine basis among them and reading each
/// vertex in that basis; the map is a bijection on the affine hull, so the facet count is the polytope's own.
pub fn affine_coordinates<V: AsRef<[i128]>>(vertices: &[V]) -> (Vec<Vec<Frac>>, usize) {
    let ambient = vertices[0].as_ref().len();
    let base = vertices[0].as_ref();
    let mut basis: Vec<Vec<Frac>> = Vec::new();
    for v in &vertices[1..] {
        let difference: Vec<Frac> = {
            let row = v.as_ref();
            (0..ambient)
                .map(|j| Frac::new(row[j] - base[j], 1))
                .collect()
        };
        if difference.iter().all(|x| x.is_zero()) {
            continue;
        }
        let mut candidate = basis.clone();
        candidate.push(difference.clone());
        if rank(&candidate) > basis.len() {
            basis.push(difference);
            if basis.len() == ambient {
                break;
            }
        }
    }
    let k = basis.len();
    // k columns of the basis matrix that are independent
    let mut columns: Vec<usize> = Vec::new();
    for column in 0..ambient {
        let mut probe: Vec<Vec<Frac>> = basis.iter().map(|row| vec![row[column]]).collect();
        let _ = &mut probe;
        columns.push(column);
        let sub: Vec<Vec<Frac>> = (0..k)
            .map(|r| columns.iter().map(|c| basis[r][*c]).collect())
            .collect();
        if rank(&sub) < columns.len() {
            columns.pop();
        }
        if columns.len() == k {
            break;
        }
    }
    assert_eq!(columns.len(), k, "no independent block of columns");

    let mut out: Vec<Vec<Frac>> = Vec::with_capacity(vertices.len());
    for v in vertices {
        // solve sum_r x_r basis[r][c] = v[c] - base[c] for the chosen columns
        let mut m: Vec<Vec<Frac>> = (0..k)
            .map(|c_index| {
                let column = columns[c_index];
                let mut row: Vec<Frac> = (0..k).map(|r| basis[r][column]).collect();
                row.push(Frac::new(v.as_ref()[column] - base[column], 1));
                row
            })
            .collect();
        for c in 0..k {
            let pivot = (c..k)
                .find(|r| !m[*r][c].is_zero())
                .expect("singular basis");
            m.swap(c, pivot);
            let value = m[c][c];
            for cell in &mut m[c] {
                *cell = cell.div(&value);
            }
            let top: Vec<Frac> = m[c].clone();
            for (r, row) in m.iter_mut().enumerate() {
                if r != c && !row[c].is_zero() {
                    let factor = row[c];
                    for (cell, lead) in row.iter_mut().zip(top.iter()) {
                        *cell = cell.sub(&factor.mul(lead));
                    }
                }
            }
        }
        out.push((0..k).map(|r| m[r][k]).collect());
    }
    (out, k)
}

/// Enumerate the facets of the local polytope of the scenario: the whole run, with its receipt.
pub fn enumerate(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Enumeration {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let vertex_count = vertices.len();
    let (coordinates, dimension) = affine_coordinates(&vertices);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut row = x.clone();
            row.push(Frac::one());
            row
        })
        .collect();
    let facets = extreme_rays(&rows);
    Enumeration {
        vertex_count,
        affine_dimension: dimension,
        facets,
    }
}
// --- the symmetry group on the vertices, and the facets up to symmetry ------------------------------

use std::collections::HashSet;

/// Read one setting's answer out of a mixed-radix answer function.
fn answer_at(number: usize, outcomes: usize, setting: usize) -> usize {
    (number / outcomes.pow(setting as u32)) % outcomes
}

/// The same answer function with one setting's answer replaced.
fn with_answer(number: usize, outcomes: usize, setting: usize, value: usize) -> usize {
    let place = outcomes.pow(setting as u32);
    let current = answer_at(number, outcomes, setting);
    if value >= current {
        number + (value - current) * place
    } else {
        number - (current - value) * place
    }
}

/// Generators of the scenario's symmetry group, as permutations of the vertex indices.
///
/// Three families: swapping two adjacent outcomes of one setting (adjacent swaps generate that setting's full
/// symmetric group), swapping two adjacent settings of one party, and exchanging the two parties when the
/// scenario is the same on both sides. Vertex order is [`behaviours`]'.
pub fn vertex_generators(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<Vec<usize>> {
    let fibres_a = outcomes_a.pow(settings_a as u32);
    let fibres_b = outcomes_b.pow(settings_b as u32);
    let n = fibres_a * fibres_b;
    let index = |f: usize, b: usize| f * fibres_b + b;
    let swap = |value: usize, k: usize| {
        if value == k {
            k + 1
        } else if value == k + 1 {
            k
        } else {
            value
        }
    };
    let mut gens: Vec<Vec<usize>> = Vec::new();

    // Alice's outcome relabels, one setting at a time.
    for x in 0..settings_a {
        for k in 0..outcomes_a.saturating_sub(1) {
            let mut g = vec![0usize; n];
            for f in 0..fibres_a {
                let image = with_answer(f, outcomes_a, x, swap(answer_at(f, outcomes_a, x), k));
                for b in 0..fibres_b {
                    g[index(f, b)] = index(image, b);
                }
            }
            gens.push(g);
        }
    }
    // Bob's outcome relabels.
    for y in 0..settings_b {
        for k in 0..outcomes_b.saturating_sub(1) {
            let mut g = vec![0usize; n];
            for f in 0..fibres_a {
                for b in 0..fibres_b {
                    let image = with_answer(b, outcomes_b, y, swap(answer_at(b, outcomes_b, y), k));
                    g[index(f, b)] = index(f, image);
                }
            }
            gens.push(g);
        }
    }
    // Alice's setting relabels: adjacent setting swaps.
    for x in 0..settings_a.saturating_sub(1) {
        let mut g = vec![0usize; n];
        for f in 0..fibres_a {
            let first = answer_at(f, outcomes_a, x);
            let second = answer_at(f, outcomes_a, x + 1);
            let image = with_answer(
                with_answer(f, outcomes_a, x, second),
                outcomes_a,
                x + 1,
                first,
            );
            for b in 0..fibres_b {
                g[index(f, b)] = index(image, b);
            }
        }
        gens.push(g);
    }
    // Bob's setting relabels.
    for y in 0..settings_b.saturating_sub(1) {
        let mut g = vec![0usize; n];
        for f in 0..fibres_a {
            for b in 0..fibres_b {
                let first = answer_at(b, outcomes_b, y);
                let second = answer_at(b, outcomes_b, y + 1);
                let image = with_answer(
                    with_answer(b, outcomes_b, y, second),
                    outcomes_b,
                    y + 1,
                    first,
                );
                g[index(f, b)] = index(f, image);
            }
        }
        gens.push(g);
    }
    // Parties exchanged, when the scenario is the same on both sides.
    if settings_a == settings_b && outcomes_a == outcomes_b {
        let mut g = vec![0usize; n];
        for f in 0..fibres_a {
            for b in 0..fibres_b {
                g[index(f, b)] = index(b, f);
            }
        }
        gens.push(g);
    }
    gens
}

/// The orbit of a vertex mask under the generators: every image the group reaches, sorted.
///
/// A mask holds one bit per vertex. The least mask in this list is the class's canonical name, so this is the
/// canonical form of a subset under the group.
pub(crate) fn orbit_of_mask(
    mask: &[u64],
    generators: &[Vec<usize>],
    vertex_count: usize,
) -> Vec<Vec<u64>> {
    let _ = vertex_count;
    let apply = apply_generator;
    let mut seen: HashSet<Vec<u64>> = HashSet::new();
    let mut stack: Vec<Vec<u64>> = vec![mask.to_vec()];
    seen.insert(mask.to_vec());
    while let Some(current) = stack.pop() {
        for g in generators {
            let image = apply(&current, g);
            if seen.insert(image.clone()) {
                stack.push(image);
            }
        }
    }
    let mut orbit: Vec<Vec<u64>> = seen.into_iter().collect();
    orbit.sort();
    orbit
}

/// The bit mangler: one column element of the grid group on a 16-bit row (two settings of four outcomes),
/// written as masks and shifts rather than a 16-entry table.
///
/// A row's bit positions are `d0 + 4*d1`: setting 0's answer value is the low two bits of the position,
/// setting 1's the high two. A group element is a setting swap `sigma` and one value permutation per setting,
/// each a code `p` whose bits `2v..2v+1` hold the image of value `v`. Every move is a masked shift: value `v`
/// occupies positions `{v + 4k}` (low digit) or `{4v + k}` (high digit), so moving it to `t` is a shift by
/// `t - v` (low) or `4(t - v)` (high), and the setting swap is the transpose of the 4x4 bit grid (index bit 0
/// with bit 2, bit 1 with bit 3 — two masked shift exchanges).
///
/// It is `const` because the shift recipe is the same thing the const canonicaliser wants, and a `#[cuda]`
/// body because a GPU thread is one (row, element) pair.
#[cuda]
#[metal]
pub const fn mangle_row(w: u64, sigma: u64, p0: u64, p1: u64) -> u64 {
    let mut x: u64 = w;
    if sigma != 0 {
        // the setting swap exchanges the two digits of the index, which is the transpose of the 4x4 grid the
        // row is: index bit 0 with bit 2, then bit 1 with bit 3, each a masked shift exchange
        let t0: u64 = (x ^ (x >> 3)) & 0x0A0A;
        x = x ^ t0 ^ (t0 << 3);
        let t1: u64 = (x ^ (x >> 6)) & 0x00CC;
        x = x ^ t1 ^ (t1 << 6);
    }
    // the low digit: value v sits at positions {v + 4k}, a move to t is a shift by t - v. The four `v` are a
    // partition of the row and their images are disjoint (a value permutation is a permutation), so the OR is
    // the whole move
    let mut v: u64 = 0;
    let mut out: u64 = 0;
    while v < 4 {
        let t: u64 = (p0 >> (v << 1)) & 3;
        let bits: u64 = x & (0x1111 << v);
        if t >= v {
            out = out | (bits << (t - v));
        } else {
            out = out | (bits >> (v - t));
        }
        v = v + 1;
    }
    // the high digit: value v sits at positions {4v + k}, a move to t is a shift by 4(t - v)
    x = out;
    out = 0;
    v = 0;
    while v < 4 {
        let t: u64 = (p1 >> (v << 1)) & 3;
        let bits: u64 = x & (0xF << (v << 2));
        if t >= v {
            out = out | (bits << ((t - v) << 2));
        } else {
            out = out | (bits >> ((v - t) << 2));
        }
        v = v + 1;
    }
    out
}

/// One word of a grid candidate: four rows of the mask, each moved by the column element and packed a row
/// width apart.
///
/// A word is four rows of `FIBRE` bits packed at shifts `0, FIBRE, 2*FIBRE, 3*FIBRE`; the target's fibre is
/// 16 (two settings of four outcomes), which is the default. The width is a const generic, and the emitter
/// spells the default as the literal — the target has no generics, and the number is what the body means.
#[cuda(FIBRE = 16)]
#[metal(FIBRE = 16)]
pub const fn candidate_word<const FIBRE: usize>(
    a: u64,
    b: u64,
    c: u64,
    d: u64,
    sigma: u64,
    p0: u64,
    p1: u64,
) -> u64 {
    let r0: u64 = mangle_row(a, sigma, p0, p1);
    let r1: u64 = mangle_row(b, sigma, p0, p1);
    let r2: u64 = mangle_row(c, sigma, p0, p1);
    let r3: u64 = mangle_row(d, sigma, p0, p1);
    r0 | (r1 << FIBRE) | (r2 << (FIBRE << 1)) | (r3 << (FIBRE * 3))
}

/// Is the candidate `(a0..a3)` lexicographically smaller than `(b0..b3)`? The canonical form is the least mask,
/// word by word in order.
#[cuda]
#[metal]
pub const fn candidate_less(
    a0: u64,
    a1: u64,
    a2: u64,
    a3: u64,
    b0: u64,
    b1: u64,
    b2: u64,
    b3: u64,
) -> bool {
    if a0 != b0 {
        return a0 < b0;
    }
    if a1 != b1 {
        return a1 < b1;
    }
    if a2 != b2 {
        return a2 < b2;
    }
    a3 < b3
}

/// One generator applied to a vertex mask: each set bit moves to its image.
fn apply_generator(m: &[u64], g: &[usize]) -> Vec<u64> {
    let mut out = vec![0u64; m.len()];
    for (word_index, &word) in m.iter().enumerate() {
        let mut w = word;
        while w != 0 {
            let bit = w.trailing_zeros() as usize;
            let i = word_index * 64 + bit;
            let image = g[i];
            out[image / 64] |= 1u64 << (image % 64);
            w &= w - 1;
        }
    }
    out
}

/// A scenario's symmetry group seen on the Alice-by-Bob grid.
///
/// A vertex is `fa * fibres_b + fb`: `fa` is Alice's answer function in base `outcomes_a`, `fb` Bob's in base
/// `outcomes_b`. A setting relabel permutes the digits and an outcome relabel applies a value permutation per
/// digit, so the group on one party's answer functions is the automorphism group of the Hamming scheme
/// `H(settings, outcomes)` — a setting permutation plus one value permutation per setting. On the grid that is
/// a permutation of the rows (Alice's fibres) times one of the columns (Bob's), plus the transpose when the
/// scenario is the same on both sides.
pub(crate) struct GridGroup {
    fibres_a: usize,
    fibres_b: usize,
    rows: Vec<Vec<u16>>,
    cols: Vec<Vec<u16>>,
    /// The row and column elements as recipes for [`mangle_row`], when the fibre is two settings of four
    /// outcomes; empty otherwise, and the tables are then walked bit by bit.
    row_recipes: Vec<(u64, u64, u64)>,
    col_recipes: Vec<(u64, u64, u64)>,
    swap: bool,
}

impl GridGroup {
    /// Bob's fibre width in bits (16 at the target: two settings of four outcomes).
    pub(crate) fn fibre_width(&self) -> usize {
        self.fibres_b
    }

    /// Alice's fibre permutations, each a table of `fibres_a` destinations.
    pub(crate) fn rows(&self) -> &[Vec<u16>] {
        &self.rows
    }

    /// Bob's fibre permutations.
    pub(crate) fn cols(&self) -> &[Vec<u16>] {
        &self.cols
    }

    /// Bob's fibre permutations as [`mangle_row`] recipes, when the fibre is (2,4); empty otherwise.
    pub(crate) fn col_recipes(&self) -> &[(u64, u64, u64)] {
        &self.col_recipes
    }
}

/// Every permutation of `0..n`.
fn permutations_of(n: usize) -> Vec<Vec<usize>> {
    fn go(k: usize, current: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if k == current.len() {
            out.push(current.clone());
            return;
        }
        for i in k..current.len() {
            current.swap(k, i);
            go(k + 1, current, out);
            current.swap(k, i);
        }
    }
    let mut out = Vec::new();
    let mut current: Vec<usize> = (0..n).collect();
    go(0, &mut current, &mut out);
    out
}

/// Every permutation of a party's answer functions induced by a setting relabel and outcome relabels.
fn fibre_permutations(settings: usize, outcomes: usize) -> (Vec<Vec<u16>>, Vec<(u64, u64, u64)>) {
    let fibres = outcomes.pow(settings as u32);
    let setting_perms = permutations_of(settings);
    let value_perms = permutations_of(outcomes);
    let choices = value_perms.len().pow(settings as u32);
    // the recipes are for two settings of four outcomes, the target's fibre: a swap flag and one 8-bit
    // value-permutation code per setting, which is what [`mangle_row`] takes
    let recipes = settings == 2 && outcomes == 4;
    let mut out: Vec<Vec<u16>> = Vec::with_capacity(setting_perms.len() * choices);
    let mut out_recipes: Vec<(u64, u64, u64)> = if recipes {
        Vec::with_capacity(setting_perms.len() * choices)
    } else {
        Vec::new()
    };
    for sigma in &setting_perms {
        for pick in 0..choices {
            let mut code = pick;
            let mut chosen: Vec<usize> = Vec::with_capacity(settings);
            for _ in 0..settings {
                chosen.push(code % value_perms.len());
                code /= value_perms.len();
            }
            let mut map = vec![0u16; fibres];
            for (fa, slot) in map.iter_mut().enumerate() {
                let mut image = 0usize;
                for i in 0..settings {
                    let source = answer_at(fa, outcomes, sigma[i]);
                    let value = value_perms[chosen[i]][source];
                    image += value * outcomes.pow(i as u32);
                }
                *slot = image as u16;
            }
            out.push(map);
            if recipes {
                let mut codes = [0u64; 2];
                for i in 0..2 {
                    let mut p = 0u64;
                    for value in 0..4 {
                        p |= (value_perms[chosen[i]][value] as u64) << (2 * value);
                    }
                    codes[i] = p;
                }
                let swap = u64::from(sigma[0] != 0);
                out_recipes.push((swap, codes[0], codes[1]));
            }
        }
    }
    (out, out_recipes)
}

/// The grid group of a scenario, when the grid is small enough for the direct canonical form.
///
/// `None` when a row does not divide a 64-bit word (so rows would straddle words) or when the two sides are
/// too big to enumerate.
pub(crate) fn grid_group(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Option<GridGroup> {
    let fibres_a = outcomes_a.pow(settings_a as u32);
    let fibres_b = outcomes_b.pow(settings_b as u32);
    if fibres_a > 64 || fibres_b > 64 || 64 % fibres_b != 0 {
        return None;
    }
    // bail before materialising: the fibre permutation lists are built in
    // full below, so their size is checked arithmetically first — at
    // (2,2,2,8) Bob's list alone is 2 * 8!^2 = 3.2 billion permutations,
    // and building it was the out-of-memory that killed the grouping
    let fact = |n: usize| -> u64 {
        let mut f = 1u64;
        for i in 2..=n {
            f = f.saturating_mul(i as u64);
        }
        f
    };
    let rows_n = fact(settings_a).saturating_mul(fact(outcomes_a).pow(settings_a as u32));
    let cols_n = fact(settings_b).saturating_mul(fact(outcomes_b).pow(settings_b as u32));
    if rows_n.saturating_mul(cols_n).saturating_mul(2) > 4_000_000 {
        return None;
    }
    let (rows, row_recipes) = fibre_permutations(settings_a, outcomes_a);
    let (cols, col_recipes) = fibre_permutations(settings_b, outcomes_b);
    if rows.len() * cols.len() * 2 > 4_000_000 {
        return None;
    }
    Some(GridGroup {
        fibres_a,
        fibres_b,
        rows,
        cols,
        row_recipes,
        col_recipes,
        swap: settings_a == settings_b && outcomes_a == outcomes_b,
    })
}

/// A vertex mask: one bit per vertex, held by value in `W` 64-bit words.
///
/// The word count is a const generic, so a scenario's vertex count is part of the type rather than a length:
/// no allocation, `Copy`, and every operation here is a `const fn`. `W = 4` is the 256-vertex target, `W = 3`
/// the 144-vertex rung.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(crate) struct Mask<const W: usize>(pub [u64; W]);

impl<const W: usize> Mask<W> {
    pub(crate) const fn zero() -> Self {
        Mask([0u64; W])
    }

    pub(crate) fn from_slice(slice: &[u64]) -> Self {
        let mut out = [0u64; W];
        let take = slice.len().min(W);
        out[..take].copy_from_slice(&slice[..take]);
        Mask(out)
    }

    pub(crate) fn to_vec(&self) -> Vec<u64> {
        self.0.to_vec()
    }

    /// A generator applied to the mask: every set bit moves to its image.
    pub(crate) const fn apply(&self, g: &[usize]) -> Self {
        let mut out = [0u64; W];
        let mut wi = 0usize;
        while wi < W {
            let mut w = self.0[wi];
            while w != 0 {
                let bit = w.trailing_zeros() as usize;
                let i = wi * 64 + bit;
                if i < g.len() {
                    let image = g[i];
                    out[image / 64] |= 1u64 << (image % 64);
                }
                w &= w - 1;
            }
            wi += 1;
        }
        Mask(out)
    }
}

/// The canonical form of a mask, computed on the Alice-by-Bob grid instead of by walking the orbit.
///
/// Same canonical form as `orbit_of_mask(..)[0]` — the least mask in the orbit, word by word — but the search
/// runs over the structured group (a row permutation times a column permutation, plus the transpose) with an
/// early exit per word, so the cost is the group's size times a few row lookups rather than the orbit's size
/// times eight generator applications. Rows are `fibres_b` bits wide and packed so no row straddles a word.
pub(crate) fn canonical_mask_grid<const W: usize>(mask: &Mask<W>, group: &GridGroup) -> Mask<W> {
    let fa_n = group.fibres_a;
    let fb_n = group.fibres_b;
    let per_word = 64 / fb_n;
    assert_eq!(
        W,
        (fa_n * fb_n).div_ceil(64),
        "the word count is the grid's"
    );
    let row_mask = if fb_n == 64 {
        u64::MAX
    } else {
        (1u64 << fb_n) - 1
    };
    let mut rows = [0u64; 64];
    for (fa, slot) in rows.iter_mut().enumerate().take(fa_n) {
        *slot = (mask.0[(fa * fb_n) / 64] >> ((fa * fb_n) % 64)) & row_mask;
    }
    let apply_word = |w: u64, p: &[u16]| -> u64 {
        let mut out = 0u64;
        let mut x = w;
        while x != 0 {
            let b = x.trailing_zeros() as usize;
            out |= 1u64 << p[b];
            x &= x - 1;
        }
        out
    };
    let mut best: Option<[u64; W]> = None;
    let mut run = |rows: &[u64],
                   row_perms: &[Vec<u16>],
                   col_perms: &[Vec<u16>],
                   recipes: &[(u64, u64, u64)],
                   best: &mut Option<[u64; W]>| {
        let mut permuted = [0u64; 64];
        for row_perm in row_perms {
            for (fa, &row) in rows.iter().enumerate().take(fa_n) {
                permuted[row_perm[fa] as usize] = row;
            }
            for (ci, col_perm) in col_perms.iter().enumerate() {
                let mut cand = [0u64; W];
                // 0 = equal so far, -1 = already smaller (accept), 1 = larger (discard)
                let mut verdict = if best.is_some() { 0i8 } else { -1i8 };
                for j in 0..W {
                    let mut w = 0u64;
                    for k in 0..per_word {
                        let fa = j * per_word + k;
                        if fa < fa_n {
                            let mapped = if recipes.is_empty() {
                                apply_word(permuted[fa], col_perm)
                            } else {
                                let (sigma, p0, p1) = recipes[ci];
                                mangle_row(permuted[fa], sigma, p0, p1)
                            };
                            w |= mapped << (k * fb_n);
                        }
                    }
                    cand[j] = w;
                    if verdict == 0 {
                        if let Some(b) = best.as_ref() {
                            if w > b[j] {
                                verdict = 1;
                                break;
                            }
                            if w < b[j] {
                                verdict = -1;
                            }
                        }
                    }
                }
                if verdict < 0 {
                    *best = Some(cand);
                }
            }
        }
    };
    run(
        &rows,
        &group.rows,
        &group.cols,
        &group.col_recipes,
        &mut best,
    );
    if group.swap {
        // transpose the grid: the swap sends (fa, fb) to (fb, fa), and the shape is square here
        let mut transposed = [0u64; 64];
        for (fa, &row) in rows.iter().enumerate().take(fa_n) {
            let mut x = row;
            while x != 0 {
                let b = x.trailing_zeros() as usize;
                transposed[b] |= 1u64 << fa;
                x &= x - 1;
            }
        }
        run(
            &transposed,
            &group.cols,
            &group.rows,
            &group.row_recipes,
            &mut best,
        );
    }
    Mask(best.expect("the group is never empty"))
}

/// The canonical form of a vertex mask by whichever route is cheaper.
///
/// The orbit walk costs the orbit's size times the generators, which is tiny for small classes and seconds for
/// the 663,552-element one; the grid form costs the group's size (1.3 million pairs at the target) whatever the
/// mask. So the walk runs with a cap and the grid form takes over once the orbit passes it.
pub(crate) fn canonical_mask<const W: usize>(
    mask: &Mask<W>,
    generators: &[Vec<usize>],
    group: Option<&GridGroup>,
    cap: usize,
) -> Mask<W> {
    let Some(grid) = group else {
        return Mask::from_slice(&orbit_of_mask(&mask.0, generators, 0)[0]);
    };
    let start = *mask;
    let mut seen: HashSet<Mask<W>> = HashSet::new();
    let mut stack: Vec<Mask<W>> = vec![start];
    seen.insert(start);
    while let Some(current) = stack.pop() {
        for g in generators {
            let image = current.apply(g);
            if seen.insert(image) {
                if seen.len() > cap {
                    return canonical_mask_grid(mask, grid);
                }
                stack.push(image);
            }
        }
    }
    let orbit: Vec<Mask<W>> = seen.into_iter().collect();
    *orbit.iter().min().expect("the orbit has the mask in it")
}

/// One pass of the grid canonicaliser, in `const`: the mask's rows by value and the permutation tables as
/// slices, so nothing is allocated.
const fn canonical_grid_pass<const W: usize, const R: usize, const C: usize>(
    rows: &[u64; 64],
    row_perms: &[[u16; R]],
    col_perms: &[[u16; C]],
    best: &mut [u64; W],
    have_best: &mut bool,
) {
    let per_word = 64 / C;
    let mut ri = 0usize;
    while ri < row_perms.len() {
        let row_perm = &row_perms[ri];
        let mut permuted = [0u64; 64];
        let mut k = 0usize;
        while k < R {
            permuted[row_perm[k] as usize] = rows[k];
            k += 1;
        }
        let mut ci = 0usize;
        while ci < col_perms.len() {
            let col_perm = &col_perms[ci];
            let mut cand = [0u64; W];
            let mut verdict = if *have_best { 0i32 } else { -1i32 };
            let mut j = 0usize;
            while j < W {
                let mut w = 0u64;
                let mut kk = 0usize;
                while kk < per_word {
                    let fa = j * per_word + kk;
                    if fa < R {
                        let mut x = permuted[fa];
                        let mut t = 0u64;
                        while x != 0 {
                            let b = x.trailing_zeros() as usize;
                            t |= 1u64 << col_perm[b];
                            x &= x - 1;
                        }
                        w |= t << (kk * C);
                    }
                    kk += 1;
                }
                cand[j] = w;
                if verdict == 0 {
                    if w > best[j] {
                        verdict = 1;
                    } else if w < best[j] {
                        verdict = -1;
                    }
                }
                j += 1;
            }
            if verdict < 0 {
                *best = cand;
                *have_best = true;
            }
            ci += 1;
        }
        ri += 1;
    }
}

/// The canonical form of a mask under the grid group, **at compile time**: the mask is by value, the
/// permutation tables are slices of fixed-width arrays, and nothing is allocated.
///
/// `rows` permutes Alice's `R` fibres, `cols` Bob's `C`, the `R * C` vertices are packed `C` to a row with `C`
/// dividing 64 so no row straddles a word, and `swap` transposes the square grid after the same pass. This is
/// the same function as [`canonical_mask_grid`], in the shape the const evaluator takes.
pub const fn canonical_grid_const<const W: usize, const R: usize, const C: usize>(
    mask: [u64; W],
    rows_perms: &[[u16; R]],
    col_perms: &[[u16; C]],
    swap: bool,
) -> [u64; W] {
    assert!(C <= 64 && 64 % C == 0, "a row must divide a word");
    assert!(R <= 64, "the rows are held in a 64-entry array");
    assert!(
        W == (R * C + 63) / 64,
        "the word count is the grid's vertex count over 64"
    );
    let row_mask = if C == 64 { u64::MAX } else { (1u64 << C) - 1 };
    let mut rows = [0u64; 64];
    let mut fa = 0usize;
    while fa < R {
        rows[fa] = (mask[(fa * C) / 64] >> ((fa * C) % 64)) & row_mask;
        fa += 1;
    }
    let mut best = [0u64; W];
    let mut have_best = false;
    canonical_grid_pass::<W, R, C>(&rows, rows_perms, col_perms, &mut best, &mut have_best);
    if swap {
        assert!(R == C, "the transpose needs a square grid");
        let mut transposed = [0u64; 64];
        let mut f = 0usize;
        while f < R {
            let mut x = rows[f];
            while x != 0 {
                let b = x.trailing_zeros() as usize;
                transposed[b] |= 1u64 << f;
                x &= x - 1;
            }
            f += 1;
        }
        canonical_grid_pass_transposed::<W, R, C>(
            &transposed,
            col_perms,
            rows_perms,
            &mut best,
            &mut have_best,
        );
    }
    assert!(have_best, "the group is never empty");
    best
}

/// The transposed pass: the transposed grid's rows are Alice's columns, so the two tables swap roles.
const fn canonical_grid_pass_transposed<const W: usize, const R: usize, const C: usize>(
    transposed: &[u64; 64],
    col_perms: &[[u16; C]],
    row_perms: &[[u16; R]],
    best: &mut [u64; W],
    have_best: &mut bool,
) {
    canonical_grid_pass::<W, C, R>(transposed, col_perms, row_perms, best, have_best);
}

/// [`canonical_mask_grid`] for a mask given as a slice, dispatching the const-generic word count on the
/// length.
pub(crate) fn canonical_mask_grid_slice(mask: &[u64], group: &GridGroup) -> Vec<u64> {
    macro_rules! arm {
        ($w:expr) => {
            canonical_mask_grid(&Mask::<$w>::from_slice(mask), group).to_vec()
        };
    }
    match mask.len() {
        1 => arm!(1),
        2 => arm!(2),
        3 => arm!(3),
        4 => arm!(4),
        5 => arm!(5),
        6 => arm!(6),
        7 => arm!(7),
        8 => arm!(8),
        _ => panic!("a grid mask is at most 512 vertices"),
    }
}

/// [`canonical_mask`] for a mask given as a slice: the const-generic word count is dispatched on the length,
/// and a mask wider than eight words falls back to the plain orbit walk.
pub(crate) fn canonical_mask_slice(
    mask: &[u64],
    generators: &[Vec<usize>],
    group: Option<&GridGroup>,
    cap: usize,
) -> Vec<u64> {
    macro_rules! arm {
        ($w:expr) => {
            canonical_mask(&Mask::<$w>::from_slice(mask), generators, group, cap).to_vec()
        };
    }
    match mask.len() {
        1 => arm!(1),
        2 => arm!(2),
        3 => arm!(3),
        4 => arm!(4),
        5 => arm!(5),
        6 => arm!(6),
        7 => arm!(7),
        8 => arm!(8),
        _ => orbit_of_mask(mask, generators, 0)[0].clone(),
    }
}

/// The tight vertex set of a facet, as a bit mask: the vertices where its affine form vanishes.
pub(crate) fn tight_mask(ray: &[i128], coordinates: &[Vec<Frac>]) -> Vec<u64> {
    let mut mask = vec![0u64; coordinates.len().div_ceil(64)];
    let constant = *ray.last().expect("a ray has a constant term");
    for (i, point) in coordinates.iter().enumerate() {
        let mut side = Frac::new(constant, 1);
        for (n, x) in ray[..point.len()].iter().zip(point.iter()) {
            side = side.add(&Frac::new(*n, 1).mul(x));
        }
        assert!(
            side.numerator() >= 0,
            "an enumerated facet was violated by a vertex"
        );
        if side.numerator() == 0 {
            mask[i / 64] |= 1u64 << (i % 64);
        }
    }
    mask
}

/// The facet classes of the local polytope: the enumerated facets grouped under the symmetry group, as orbit
/// sizes, biggest first.
///
/// A facet is determined by its tight vertex set -- those vertices span it -- and the group carries tight sets
/// to tight sets, so the classes are the orbits of those masks. Two facets are in the same class iff a
/// symmetry carries one onto the other; this is the classification the site's facet-class question asks for.
pub fn facet_orbits(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> Vec<usize> {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, _) = affine_coordinates(&vertices);
    let run = enumerate(settings_a, outcomes_a, settings_b, outcomes_b);
    let generators = vertex_generators(settings_a, outcomes_a, settings_b, outcomes_b);

    let mut remaining: HashSet<Vec<u64>> = run
        .facets
        .iter()
        .map(|ray| tight_mask(ray, &coordinates))
        .collect();
    let mut sizes: Vec<usize> = Vec::new();
    while let Some(start) = remaining.iter().next().cloned() {
        let orbit = orbit_of_mask(&start, &generators, vertices.len());
        for mask in &orbit {
            remaining.remove(mask);
        }
        sizes.push(orbit.len());
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes
}

#[cfg(test)]
mod mangler {
    use super::*;

    /// The bit mangler against the table: every column element of the target's fibre group on rows of every
    /// weight, and the table has to be the composition the recipe claims (a swap and two value permutations).
    #[test]
    fn the_bit_mangler_agrees_with_the_table() {
        let (tables, recipes) = fibre_permutations(2, 4);
        assert_eq!(tables.len(), 1152);
        assert_eq!(recipes.len(), 1152);
        let mut state = 0x1234_5678_9abc_def0u64;
        for (table, &(sigma, p0, p1)) in tables.iter().zip(&recipes) {
            for _ in 0..8 {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let w = (state >> 48) & 0xFFFF;
                let mut expected = 0u64;
                let mut x = w;
                while x != 0 {
                    let b = x.trailing_zeros() as usize;
                    expected |= 1u64 << table[b];
                    x &= x - 1;
                }
                assert_eq!(
                    mangle_row(w, sigma, p0, p1),
                    expected,
                    "w={w:016b} sigma={sigma} p0={p0:08b} p1={p1:08b}"
                );
            }
        }
    }

    /// Every row bit is placed exactly once, so the mangler preserves the row's weight for every element.
    #[test]
    fn the_bit_mangler_is_a_permutation() {
        let (_, recipes) = fibre_permutations(2, 4);
        for &(sigma, p0, p1) in &recipes {
            for mask in [0x0001u64, 0x8000, 0x1111, 0xF0F0, 0xAAAA, 0xFFFF] {
                assert_eq!(
                    mangle_row(mask, sigma, p0, p1).count_ones(),
                    mask.count_ones()
                );
            }
        }
    }
}
