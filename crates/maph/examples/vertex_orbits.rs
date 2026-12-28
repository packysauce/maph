//! The vertex-orbit sweep — the duality's arithmetic test.
//!
//! The NS extreme points of the binary tower, as entry-support masks,
//! classified into G-orbits under the CELL-space relabeling action (the
//! vertices live in the probability-entry space m = 8q, not the strategy
//! space — the action that was wrong for facets is right here).
//!
//! The registered data: |V| = (2q)^2 + 8*T_{q-1}^2 (the support-4 family
//! = the squares, the support-8 family = 8x triangulars squared, exact at
//! q = 2..6). THE COURT: do the ORBIT counts within each family follow
//! their own closed form — the vertex-side echo of the facet accumulator
//! (which counts over primes while the vertex families count over all
//! integers)?

use maph::search::gale_dd::{HoloPolicy, gale_dual_dd_with_holo, ns_gale_constraints};
use std::collections::{BTreeMap, HashMap, HashSet};

const FX_SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

fn digest(m: &[u64]) -> u64 {
    let mut h: u64 = 0;
    for &w in m {
        h = (h.rotate_left(5) ^ w).wrapping_mul(FX_SEED);
    }
    h
}

fn apply_perm(mask: &[u64], g: &[usize]) -> Vec<u64> {
    let words = mask.len();
    let mut out = vec![0u64; words];
    for (wi, &word) in mask.iter().enumerate() {
        let mut w = word;
        while w != 0 {
            let bit = w.trailing_zeros();
            w &= w - 1;
            let v = (wi << 6) + bit as usize;
            let u = g[v];
            out[u >> 6] |= 1u64 << (u & 63);
        }
    }
    out
}

/// the cell-space relabeling generators for (2,2,2,q): the entries are
/// cells (x, y, a, b) indexed ((x*2+y)*2+a)*q + b. Bob's adjacent
/// outcome transpositions per setting y, the y-swap, Alice's outcome
/// swap per setting x, the x-swap. (The party swap needs oa = ob; it
/// exists only at q = 2 and is skipped — the orbit counts at q = 2 are
/// annotated accordingly.)
fn cell_generators(q: usize, m: usize) -> Vec<Vec<usize>> {
    let cell = |x: usize, y: usize, a: usize, b: usize| -> usize { ((x * 2 + y) * 2 + a) * q + b };
    let decode = |v: usize| -> (usize, usize, usize, usize) {
        let b = v % q;
        let va = v / q;
        let a = va % 2;
        let vy = va / 2;
        let y = vy % 2;
        let x = vy / 2;
        (x, y, a, b)
    };
    let mut gens = Vec::new();
    // Bob's adjacent transpositions on b, per setting y
    for y in 0..2 {
        for o in 0..q - 1 {
            let mut g = vec![0usize; m];
            for v in 0..m {
                let (x, yy, a, b) = decode(v);
                let db = if yy == y && (b == o || b == o + 1) {
                    if b == o { o + 1 } else { o }
                } else {
                    b
                };
                g[v] = cell(x, yy, a, db);
            }
            gens.push(g);
        }
    }
    // the y-swap
    {
        let mut g = vec![0usize; m];
        for v in 0..m {
            let (x, y, a, b) = decode(v);
            g[v] = cell(x, 1 - y, a, b);
        }
        gens.push(g);
    }
    // Alice's outcome swap per setting x
    for x in 0..2 {
        let mut g = vec![0usize; m];
        for v in 0..m {
            let (xx, y, a, b) = decode(v);
            let da = if xx == x { 1 - a } else { a };
            g[v] = cell(xx, y, da, b);
        }
        gens.push(g);
    }
    // the x-swap
    {
        let mut g = vec![0usize; m];
        for v in 0..m {
            let (x, y, a, b) = decode(v);
            g[v] = cell(1 - x, y, a, b);
        }
        gens.push(g);
    }
    // the guard: injectivity (the spike-004 lesson, standing policy)
    for (gi, g) in gens.iter().enumerate() {
        let mut sorted = g.clone();
        sorted.sort_unstable();
        let dup = sorted.windows(2).any(|w| w[0] == w[1]);
        assert!(!dup, "generator {gi} not injective");
    }
    gens
}

/// the memoized orbit-canonical sweep (the standing pattern): every orbit
/// walked once, every member mapped thereafter. Returns (canonical
/// digest, orbit size) per orbit, plus the support-pop of its members.
fn orbit_sweep(masks: &[Vec<u64>], gens: &[Vec<usize>]) -> Vec<(u64, usize, u32)> {
    let mut memo: HashMap<u64, u64> = HashMap::with_capacity(1 << 16);
    let mut out: Vec<(u64, usize, u32)> = Vec::new();
    let mut seen_canonical: HashSet<u64> = HashSet::new();
    let mut by_canonical: HashMap<u64, usize> = HashMap::new();
    for m in masks {
        let d = digest(m);
        if let Some(&can) = memo.get(&d) {
            *by_canonical.entry(can).or_insert(0) += 1;
            continue;
        }
        let mut members: Vec<Vec<u64>> = Vec::with_capacity(1024);
        let mut seen: HashSet<u64> = HashSet::with_capacity(1024);
        let mut frontier: Vec<Vec<u64>> = vec![m.clone()];
        seen.insert(d);
        while let Some(cur) = frontier.pop() {
            for g in gens {
                let nxt = apply_perm(&cur, g);
                let nd = digest(&nxt);
                if seen.insert(nd) {
                    members.push(nxt.clone());
                    frontier.push(nxt);
                }
            }
        }
        members.push(m.clone());
        let pop = members[0].iter().map(|w| w.count_ones()).sum::<u32>();
        let mut best: &Vec<u64> = &members[0];
        for mm in &members {
            if mm < best {
                best = mm;
            }
        }
        let best_d = digest(best);
        for mm in &members {
            memo.insert(digest(mm), best_d);
        }
        seen_canonical.insert(best_d);
        out.push((best_d, members.len(), pop));
        *by_canonical.entry(best_d).or_insert(0) += 1;
    }
    // fold the memo counts into the orbit sizes (the per-orbit member
    // tally across the whole mask set)
    out.into_iter()
        .map(|(d, _, pop)| (d, by_canonical[&d], pop))
        .collect()
}

fn main() {
    for q in [2usize, 3, 4, 5, 6, 7, 8] {
        let (m, _dim, eqs) = ns_gale_constraints(2, 2, 2, q);
        let res = match gale_dual_dd_with_holo(m, &eqs, 20_000_000, false, HoloPolicy::Off) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("q={q}: the NS dual failed: {e}");
                continue;
            }
        };
        let masks: Vec<Vec<u64>> = res.masks.to_vec();
        let total: usize = masks.len();
        let t0 = std::time::Instant::now();
        let gens = cell_generators(q, m);
        let orbits = orbit_sweep(&masks, &gens);
        // the families: support-pop -> (mask count, orbit count)
        let mut fam: BTreeMap<u32, (usize, usize)> = BTreeMap::new();
        for &(_, size, pop) in &orbits {
            let e = fam.entry(pop).or_insert((0, 0));
            e.0 += size;
            e.1 += 1;
        }
        println!(
            "q={q}: {total} vertices, {} orbits, {} families, {:.1}s",
            orbits.len(),
            fam.len(),
            t0.elapsed().as_secs_f64()
        );
        for (pop, (count, norb)) in &fam {
            println!("  support {pop:>3}: {count:>6} vertices in {norb:>3} orbits");
        }
    }
}
