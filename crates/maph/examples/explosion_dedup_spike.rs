//! The explosion dedup spike: BEFORE building the orbit-fold canonicalization
//! instrument, measure whether the DD's 9,941,399-ray explosion pool
//! (the (2,2,2,12) walk's step-409 materialization, the rung whose screen
//! took 817.5 GPU-seconds in the v1 walk over 10,880,316,164 candidate
//! pairs) is even made of distinct rays.
//!
//! Three modes (run under `taskpolicy -c utility` while the q12 walk v2 is
//! mid-flight — this spike must not compete for cores):
//!
//! * `probe` — rebuild the walk's Gale matrix, apply the walk ladder's
//!   shuffle-0 order (the order whose attempt hits the explosion), and run
//!   [`maph::search::gale_dd::gale_dual_dd_traced`] with a small cap so it
//!   stops early; the per-step ray counts print to stderr and must match the
//!   live walk log's shuffle-0 attempt line-for-line. Order-fidelity proof.
//! * `dump <out_dir> [cap]` — the same run with the cap set one BELOW the
//!   explosion count (9,941,398): the cap check fires right after the cut
//!   that materializes the 9,941,399-ray pool, so the monster screen at
//!   step 409 never runs. Dumps the pool's support masks (16-word rows over
//!   the 576 walk vertices, holo words asserted zero) plus the per-step
//!   counts, then exits. The masks are the exact `GaleResult::masks` the
//!   walk itself would carry into step 409.
//! * `census <dump>` — the fruit-sizing census on the dumped pool:
//!   1. the exact duplicate census: sort the 9-word support rows, count
//!      byte-distinct rows and the full multiplicity histogram;
//!   2. the orbit sample: ~200 random pool rays x ~2000 random scenario-
//!      group elements (`facets::vertex_generators`, random generator words
//!      — the walk's own G, the one `walk_classes` BFSes class orbits
//!      under), image masks membership-tested against the pool's distinct
//!      set. The hit rate = the orbit-collapse ESTIMATE (a statistical
//!      probe, not a canonicalization).
//!
//! Provenance honesty: the Gale-matrix block and the shuffle are copied
//! verbatim from `walk_classes` and `gale_dual_dd_laddered` (gale_dd.rs is
//! owned by another worker — read-only from this spike). The DD internals
//! run through the public traced entry point, so nothing here forks the
//! walk's math.

use maph::Frac;
use maph::search::facets::{affine_coordinates, behaviours, vertex_generators};
use maph::search::gale_dd::{HoloPolicy, gale_dual_dd_traced};
use maph::search::group::order_from_generators;
use maph::search::integer_rows::{integer_nulls, integer_row, rref_integer};

/// The (2,2,2,12) walk's Gale matrix, copied verbatim from
/// `walk_classes` (gale_dd.rs): the integer nullspace of the homogenised
/// 576-vertex behaviour matrix, one row per coordinate.
fn walk_gale_rows(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> (usize, Vec<Vec<i128>>) {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, affine_dim) = affine_coordinates(&vertices);
    let n = vertices.len();
    let dim1 = affine_dim + 1;

    let mut transposed: Vec<Vec<Frac>> = Vec::with_capacity(dim1);
    for d in 0..dim1 {
        let mut row: Vec<Frac> = Vec::with_capacity(n);
        for (_i, coord) in coordinates.iter().enumerate() {
            if d < affine_dim {
                row.push(coord[d].clone());
            } else {
                row.push(Frac::one());
            }
        }
        transposed.push(row);
    }
    let mut nums: Vec<i128> = vec![0i128; dim1 * n];
    let mut dens: Vec<i128> = vec![1i128; dim1];
    for (d, row) in transposed.iter().enumerate() {
        dens[d] = integer_row(row, &mut nums[d * n..][..n]);
    }
    let mut pivots: Vec<usize> = vec![0usize; n];
    let rank = rref_integer(&mut nums, &mut dens, dim1, n, &mut pivots);
    let mut gale_nums: Vec<i128> = vec![0i128; n * n];
    let mut gale_dens: Vec<i128> = vec![1i128; n];
    let k = integer_nulls(
        &nums,
        rank,
        n,
        &pivots[..rank],
        &mut gale_nums,
        &mut gale_dens,
    );
    let gale_rows: Vec<Vec<i128>> = (0..k).map(|q| gale_nums[q * n..][..n].to_vec()).collect();
    (n, gale_rows)
}

/// The walk ladder's restart shuffle for `attempt = 0` — copied verbatim
/// from `gale_dual_dd_laddered` (gale_dd.rs). This is the constraint order
/// of the attempt that reaches the 9,941,399-ray explosion at step 409.
fn ladder_shuffle0(mut eqs: Vec<Vec<i128>>) -> Vec<Vec<i128>> {
    let mult = 6364136223846793005u64;
    let add = 1442695040888963407u64;
    let mut state = 0u64.wrapping_mul(mult).wrapping_add(add);
    for i in (1..eqs.len()).rev() {
        state = state.wrapping_mul(mult).wrapping_add(add);
        let j = (state >> 33) as usize % (i + 1);
        eqs.swap(i, j);
    }
    eqs
}

fn probe() -> Result<(), String> {
    let (n, gale_rows) = walk_gale_rows(2, 2, 2, 12);
    eprintln!("probe: n={n} k={}", gale_rows.len());
    let eqs = ladder_shuffle0(gale_rows);
    let cap = 30_000usize;
    let (report, buf) = gale_dual_dd_traced::<16>(n, &eqs, cap, false, HoloPolicy::Auto)
        .map_err(|e| format!("probe DD: {e}"))?;
    eprintln!(
        "probe: capped={} out={} elapsed={:.1}s (steps traced: {})",
        report.capped,
        report.masks.len(),
        report.elapsed_s,
        buf.len()
    );
    // entering counts, log-step numbering (step i of the trace = log line i+1)
    for (i, snap) in buf.iter().enumerate() {
        println!("step {} rays {}", i + 1, snap.len());
    }
    Ok(())
}

fn dump(dir: &str, cap: usize) -> Result<(), String> {
    let t0 = std::time::Instant::now();
    let (n, gale_rows) = walk_gale_rows(2, 2, 2, 12);
    eprintln!(
        "dump: n={n} k={} built {:.1}s",
        gale_rows.len(),
        t0.elapsed().as_secs_f64()
    );
    let eqs = ladder_shuffle0(gale_rows);
    let (report, buf) = gale_dual_dd_traced::<16>(n, &eqs, cap, false, HoloPolicy::Auto)
        .map_err(|e| format!("dump DD: {e}"))?;
    eprintln!(
        "dump: capped={} out={} apexes={} m_base={} holo={} elapsed={:.1}s",
        report.capped,
        report.masks.len(),
        report.apexes,
        report.m_base,
        report.has_holo,
        report.elapsed_s
    );
    let count = report.masks.len();
    let counts_path = std::path::Path::new(dir).join("explosion_counts.txt");
    let mut ct = String::new();
    for (i, snap) in buf.iter().enumerate() {
        ct.push_str(&format!("step {} rays {}\n", i + 1, snap.len()));
    }
    std::fs::write(&counts_path, ct).map_err(|e| format!("counts write: {e}"))?;
    drop(buf);

    let dump_path = std::path::Path::new(dir).join("explosion_masks.bin");
    let mut out = std::fs::File::create(&dump_path).map_err(|e| format!("dump create: {e}"))?;
    use std::io::Write;
    let mut w = std::io::BufWriter::with_capacity(1 << 24, &mut out);
    let ioe = |e: std::io::Error| format!("dump write: {e}");
    w.write_all(b"MAPHEXP1").map_err(ioe)?;
    w.write_all(&(count as u64).to_le_bytes()).map_err(ioe)?;
    w.write_all(&9u32.to_le_bytes()).map_err(ioe)?; // 576 coordinate bits = 9 words
    w.write_all(&(n as u64).to_le_bytes()).map_err(ioe)?;
    for (ri, mk) in report.masks.iter().enumerate() {
        if mk.len() != 16 {
            return Err(format!("row {ri}: {} words (want 16)", mk.len()));
        }
        for wi in 9..16 {
            if mk[wi] != 0 {
                return Err(format!("row {ri}: word {wi} nonzero (holo leak)"));
            }
        }
        for wi in 0..9 {
            w.write_all(&mk[wi].to_le_bytes()).map_err(ioe)?;
        }
    }
    w.flush().map_err(|e| format!("dump flush: {e}"))?;
    eprintln!(
        "dump: wrote {count} rows x 9 words to {} ({:.1}s total)",
        dump_path.display(),
        t0.elapsed().as_secs_f64()
    );
    Ok(())
}

fn census(path: &str, max_word: u64, elems: usize) -> Result<(), String> {
    let t0 = std::time::Instant::now();
    let raw = std::fs::read(path).map_err(|e| format!("reading {path}: {e}"))?;
    if &raw[..8] != b"MAPHEXP1" {
        return Err("bad dump header".to_string());
    }
    let count = u64::from_le_bytes(raw[8..16].try_into().unwrap()) as usize;
    let words = u32::from_le_bytes(raw[16..20].try_into().unwrap()) as usize;
    let n = u64::from_le_bytes(raw[20..28].try_into().unwrap()) as usize;
    let body = &raw[28..];
    if body.len() != count * words * 8 {
        return Err(format!(
            "dump body {} bytes != count*words*8 = {}",
            body.len(),
            count * words * 8
        ));
    }
    eprintln!(
        "census: {count} rows x {words} words x {n} vertices, loaded {:.1}s",
        t0.elapsed().as_secs_f64()
    );

    // flatten + sort: the exact byte-distinct census
    let mut rows: Vec<[u64; 9]> = Vec::with_capacity(count);
    for r in 0..count {
        let mut key = [0u64; 9];
        for (wi, keyw) in key.iter_mut().enumerate() {
            let o = (r * words + wi) * 8;
            *keyw = u64::from_le_bytes(body[o..o + 8].try_into().unwrap());
        }
        rows.push(key);
    }
    rows.sort_unstable();
    eprintln!("census: sorted {:.1}s", t0.elapsed().as_secs_f64());

    let mut distinct = 0usize;
    let mut max_mult = 1usize;
    let mut mult_hist: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
    let mut i = 0usize;
    while i < count {
        let mut j = i + 1;
        while j < count && rows[j] == rows[i] {
            j += 1;
        }
        let mult = j - i;
        distinct += 1;
        max_mult = max_mult.max(mult);
        *mult_hist.entry(mult).or_insert(0) += 1;
        i = j;
    }
    let dup_frac = 1.0 - (distinct as f64) / (count as f64);
    println!(
        "CENSUS count={count} distinct={distinct} duplicates={} dup_frac={dup_frac:.6} max_mult={max_mult}",
        count - distinct
    );
    // the multiplicity distribution, bucketed
    let mut b1 = 0usize;
    let mut b2 = 0usize;
    let mut b3 = 0usize;
    let mut b4 = 0usize;
    for (m, c) in &mult_hist {
        match *m {
            1 => b1 += c,
            2 => b2 += c,
            3..=10 => b3 += c,
            _ => b4 += c,
        }
    }
    println!("MULT_HIST mult=1:{b1} mult=2:{b2} mult=3..10:{b3} mult>10:{b4}");

    // the orbit sample: ~200 random distinct rays x ~2000 random scenario-group
    // elements (random words in the walk's own generators)
    let gens = vertex_generators(2, 2, 2, 12);
    let order = order_from_generators(&gens, n);
    println!("GROUP |G|={order} generators={}", gens.len());
    let mut rng = 9941399u64
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut nxt = |m: u64| {
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (rng >> 33) % m
    };

    // sample R distinct ray positions (first occurrence of each distinct row)
    const R: usize = 200;
    let mut firsts: Vec<usize> = Vec::new();
    {
        let mut i = 0usize;
        while i < count {
            firsts.push(i);
            let mut j = i + 1;
            while j < count && rows[j] == rows[i] {
                j += 1;
            }
            i = j;
        }
    }
    let mut sample: Vec<[u64; 9]> = Vec::with_capacity(R);
    for _ in 0..R {
        sample.push(rows[firsts[nxt(firsts.len() as u64) as usize]]);
    }
    let mut hits = 0u64;
    let mut self_hits = 0u64;
    let mut per_ray = vec![0u64; R];
    for e in 0..elems {
        // a random group element: a random word in the generators
        let len = 1 + nxt(max_word) as usize;
        let mut p: Vec<usize> = (0..n).collect();
        for _ in 0..len {
            let g = &gens[nxt(gens.len() as u64) as usize];
            p = g.iter().map(|&x| p[x]).collect();
        }
        for (ri, mk) in sample.iter().enumerate() {
            let mut img = [0u64; 9];
            for (wi, &w) in mk.iter().enumerate() {
                let mut x = w;
                while x != 0 {
                    let b = x.trailing_zeros() as usize;
                    let v = wi * 64 + b;
                    let iv = p[v];
                    img[iv / 64] |= 1u64 << (iv % 64);
                    x &= x - 1;
                }
            }
            if img == *mk {
                self_hits += 1;
                hits += 1;
                per_ray[ri] += 1;
            } else if rows.binary_search(&img).is_ok() {
                hits += 1;
                per_ray[ri] += 1;
            }
        }
        if (e + 1) % 500 == 0 {
            eprintln!(
                "census: orbit sample {}/{} elements, hits so far {hits}",
                e + 1,
                elems
            );
        }
    }
    let pairs = (R * elems) as f64;
    let in_ray_hits: u64 = per_ray.iter().filter(|&&h| h > 0).count() as u64;
    println!(
        "ORBIT_SAMPLE max_word={max_word} elements={elems} pairs={:.0} hits={hits} self_hits={self_hits} other_hits={} hit_rate={:.6} rays_with_any_hit={in_ray_hits}/{R}",
        pairs,
        hits - self_hits,
        (hits as f64) / pairs
    );
    let mut sr: Vec<u64> = per_ray.clone();
    sr.sort_unstable();
    println!(
        "PER_RAY_HITS min={} p25={} med={} p75={} max={}",
        sr[0],
        sr[R / 4],
        sr[R / 2],
        sr[3 * R / 4],
        sr[R - 1]
    );
    println!("census done {:.1}s", t0.elapsed().as_secs_f64());
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("probe") => probe(),
        Some("dump") => {
            let dir = args.next().ok_or("dump needs an output dir")?;
            let cap = args
                .next()
                .and_then(|s| s.parse().ok())
                .unwrap_or(9_941_398usize);
            dump(&dir, cap)
        }
        Some("census") => {
            let path = args.next().ok_or("census needs a dump path")?;
            let max_word: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(12);
            let elems: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(2000);
            census(&path, max_word, elems)
        }
        _ => Err("usage: explosion_dedup_spike probe | dump <dir> [cap] | census <dump>".into()),
    }
}
