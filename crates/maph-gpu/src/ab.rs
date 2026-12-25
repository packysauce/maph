//! Rung 5: the A/B harness — the screen (and adjacency) over the DD's
//! *real intermediate state*, CPU against GPU.
//!
//! The trick that makes it real without instrumenting the DD: the DD's cut
//! loop processes the gale rows in order, so its live set after `j` cuts is
//! exactly the ray set of the **prefix system** (rows `0..j`). Run the DD
//! on the prefix, and the output is the genuine intermediate pool; the next
//! row of the full system is the genuine next cut, with `max_u = j + 2` and
//! the bucket-sorted `pop_end` built from the live rays exactly as the DD
//! builds them. The CPU side filters with maph's own `#[metal]` core
//! (`pair_union_popcount_w4`) — the shared body — and the GPU side runs the
//! dispatched kernel; the candidate sets must match exactly, and both sides
//! are timed: the port's first real performance numbers.

use crate::{screen_pairs_gpu, test_adj_gpu};
use maph::search::gale_dd::{HoloPolicy, gale_dual_dd_with_holo, ns_gale_constraints};
use maph::search::gale_metal::pair_union_popcount_w4;
use std::time::Instant;

/// One A/B: the scenario, the prefix depth `j` (the cut index), and the
/// receipts — the pool sizes, the candidate count, the exact-set verdict,
/// and both sides' timings.
pub struct AbReport {
    pub scenario: (usize, usize, usize, usize),
    pub cut: usize,
    pub pos: usize,
    pub neg: usize,
    pub candidates: usize,
    pub cpu_ms: f64,
    pub gpu_ms: f64,
    pub sets_equal: bool,
    /// true when the pools were giant and the comparison was count-only
    /// (the kernel's atomic count vs the CPU's tally — still exact)
    pub count_only: bool,
}

/// The screen A/B over the DD's real intermediate pools.
pub fn screen_ab(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    cut: usize,
) -> Result<AbReport, String> {
    let (m, k, rows) = ns_gale_constraints(sa, oa, sb, ob);
    // the bound is the rows' own length — the construction can normalise
    // a dependent row away, so the tuple's k and rows.len() disagree; one
    // clamp at the top covers both the prefix slice and the cut row
    let cut = cut.min(rows.len().saturating_sub(1));
    if k == 0 {
        return Err("the scenario produced no rows".into());
    }
    // the prefix system: rows 0..cut — its DD output is the live set the
    // full DD holds entering cut `cut`
    let prefix: Vec<Vec<i128>> = rows[..cut].to_vec();
    let result = if prefix.is_empty() {
        // cut 0's live set: the m unit rays, supports as singleton masks
        (0..m)
            .map(|i| {
                let mut ray = vec![0i128; m];
                ray[i] = 1;
                ray
            })
            .collect::<Vec<_>>()
    } else {
        gale_dual_dd_with_holo(m, &prefix, 2_000_000, true, HoloPolicy::Off)
            .map_err(|e| format!("the prefix DD: {e}"))?
            .rays
    };

    // the pools: the sign partition of the live rays against the cut row
    let row = &rows[cut];
    let mut pos: Vec<[u64; 4]> = Vec::new();
    let mut neg: Vec<[u64; 4]> = Vec::new();
    let mut pos_rays: Vec<i32> = Vec::new();
    let mut neg_rays: Vec<i32> = Vec::new();
    for (r, ray) in result.iter().enumerate() {
        let dot: i128 = row.iter().zip(ray.iter()).map(|(a, b)| a * b).sum();
        // the support mask as [u64; 4]: bit v set iff ray[v] != 0
        let mut mk = [0u64; 4];
        for (v, &val) in ray.iter().enumerate() {
            if val != 0 && v < 256 {
                mk[v / 64] |= 1u64 << (v % 64);
            }
        }
        if dot > 0 {
            pos.push(mk);
            pos_rays.push(r as i32);
        } else if dot < 0 {
            neg.push(mk);
            neg_rays.push(r as i32);
        }
    }
    // the cut's dimension bound, exactly the DD's: max_u = step + 2
    let max_u = (cut + 2) as u32;

    // the CPU screen: the shared core. Count-only when the pools are
    // giant — materializing a billion candidates is its own problem (the
    // CPU's Vec would be 18GB, the GPU's buffer is capped at 300M), and
    // the count is the exact aggregate either way: the kernel's atomic
    // counter tallies every pass, unbounded by the emit cap.
    let count_only = pos.len() * neg.len() > 50_000_000;
    let t_cpu = Instant::now();
    let mut cpu: Vec<(u32, u32, u32)> = Vec::new();
    let mut cpu_count: u64 = 0;
    for (pi, p) in pos.iter().enumerate() {
        for (ni, n) in neg.iter().enumerate() {
            let pop = pair_union_popcount_w4(p[0], p[1], p[2], p[3], n[0], n[1], n[2], n[3], 0);
            if (pop as u32) <= max_u {
                cpu_count += 1;
                if !count_only {
                    cpu.push((pi as u32, ni as u32, pop as u32));
                }
            }
        }
    }
    let cpu_ms = t_cpu.elapsed().as_secs_f64() * 1000.0;
    cpu.sort();

    // the GPU screen: the dispatched kernel over the same pools
    let t_gpu = Instant::now();
    let (gpu, gpu_total) = screen_pairs_gpu(&pos, &neg, false, max_u)?;
    let gpu_ms = t_gpu.elapsed().as_secs_f64() * 1000.0;
    let sets_equal = if count_only {
        gpu_total as u64 == cpu_count
    } else {
        let mut gpu_sorted = gpu;
        gpu_sorted.sort();
        gpu_sorted == cpu
    };
    Ok(AbReport {
        scenario: (sa, oa, sb, ob),
        cut,
        pos: pos.len(),
        neg: neg.len(),
        candidates: cpu_count as usize,
        cpu_ms,
        gpu_ms,
        sets_equal,
        count_only,
    })
}

/// The regen sweep: the playground's `regen_all.sh` workflow, in-crate —
/// for one NS scenario, the A/B at EVERY cut of the solve (the prefix-DD
/// trick per cut), reporting the pool sizes, the candidate counts, both
/// engines' timings, and the exact-set verdict. This is where the
/// crossover lives or dies: the walked rungs' pools were too small, and
/// the wider scenarios' mid-solve pools are where the GPU's O(pos x neg)
/// parallelism either pays for its dispatch or the CPU keeps the loop.
pub fn regen_sweep(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    max_cut: Option<usize>,
) -> Result<Vec<AbReport>, String> {
    let (m, k, _rows) = ns_gale_constraints(sa, oa, sb, ob);
    println!(
        "regen ({sa},{oa},{sb},{ob}): m={m}, k={k} rows — the cut-by-cut A/B"
    );
    let mut out = Vec::new();
    let last = max_cut.unwrap_or(k - 1).min(k - 1);
    for cut in 1..=last {
        let r = screen_ab(sa, oa, sb, ob, cut)?;
        println!(
            "  cut {:>2}: pools {:>5}x{:<5} candidates {:>7}  cpu {:>7.2}ms  gpu {:>6.2}ms  {}{}",
            r.cut,
            r.pos,
            r.neg,
            r.candidates,
            r.cpu_ms,
            r.gpu_ms,
            if r.sets_equal { "EQUAL" } else { "DIFFER" },
            if r.count_only { " (count-only)" } else { "" }
        );
        if !r.sets_equal {
            return Err(format!(
                "cut {cut}: the sets differ — the A/B is broken, stop the sweep"
            ));
        }
        out.push(r);
    }
    Ok(out)
}

/// The full regen report: the scenario list of the playground's
/// head-to-head era, every cut, plus the wider binary rungs — the
/// artifact `regen_all.sh` used to produce, now from the crate.
pub fn regen_report() -> Result<String, String> {
    let mut text = String::from("maph-gpu regen — the NS solve, cut by cut, CPU vs GPU\n\n");
    let scenarios: Vec<(usize, usize, usize, usize)> = vec![
        (2, 2, 2, 2),
        (2, 2, 2, 3),
        (2, 2, 2, 4),
        (2, 2, 2, 5),
        (2, 3, 2, 3),
        (2, 2, 2, 6),
        (2, 2, 4, 4),
    ];
    for (sa, oa, sb, ob) in scenarios {
        let reports = regen_sweep(sa, oa, sb, ob, None)?;
        let total_cpu: f64 = reports.iter().map(|r| r.cpu_ms).sum();
        let total_gpu: f64 = reports.iter().map(|r| r.gpu_ms).sum();
        let biggest: usize = reports.iter().map(|r| r.candidates).max().unwrap_or(0);
        let line = format!(
            "({sa},{oa},{sb},{ob}): {} cuts, {:.1}ms cpu total, {:.1}ms gpu total, biggest cut {} candidates\n",
            reports.len(),
            total_cpu,
            total_gpu,
            biggest
        );
        text.push_str(&line);
    }
    Ok(text)
}
/// The full screen A/B across the walked rungs, printed as the receipt.
pub fn screen_ab_sweep() -> Result<Vec<AbReport>, String> {
    let runs: Vec<((usize, usize, usize, usize), usize)> = vec![
        ((2, 2, 2, 2), 4),
        ((2, 2, 2, 2), 6),
        ((2, 2, 2, 3), 4),
        ((2, 2, 2, 4), 6),
        ((2, 3, 2, 3), 8),
    ];
    let mut out = Vec::new();
    for ((sa, oa, sb, ob), cut) in runs {
        let r = screen_ab(sa, oa, sb, ob, cut)?;
        println!(
            "({sa},{oa},{sb},{ob}) cut {cut}: pools {}x{}, candidates {}, cpu {:.1}ms, gpu {:.1}ms, sets {}",
            r.pos,
            r.neg,
            r.candidates,
            r.cpu_ms,
            r.gpu_ms,
            if r.sets_equal { "EQUAL" } else { "DIFFER" }
        );
        out.push(r);
    }
    Ok(out)
}

/// The adjacency A/B over the same real state: the screen's candidates,
/// the real transposed table, the real budget.
pub fn adjacency_ab(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    cut: usize,
) -> Result<(usize, usize), String> {
    let (m, _k, rows) = ns_gale_constraints(sa, oa, sb, ob);
    let cut = cut.min(rows.len().saturating_sub(1));
    let row = &rows[cut];
    let prefix: Vec<Vec<i128>> = rows[..cut].to_vec();
    let rays = if prefix.is_empty() {
        (0..m)
            .map(|i| {
                let mut ray = vec![0i128; m];
                ray[i] = 1;
                ray
            })
            .collect::<Vec<_>>()
    } else {
        gale_dual_dd_with_holo(m, &prefix, 2_000_000, true, HoloPolicy::Off)
            .map_err(|e| format!("the prefix DD: {e}"))?
            .rays
    };
    let mut pos: Vec<[u64; 4]> = Vec::new();
    let mut neg: Vec<[u64; 4]> = Vec::new();
    let mut pos_rays: Vec<i32> = Vec::new();
    let mut neg_rays: Vec<i32> = Vec::new();
    let mut live: Vec<Vec<i128>> = Vec::new();
    for (r, ray) in rays.iter().enumerate() {
        let dot: i128 = row.iter().zip(ray.iter()).map(|(a, b)| a * b).sum();
        let mut mk = [0u64; 4];
        for (v, &val) in ray.iter().enumerate() {
            if val != 0 && v < 256 {
                mk[v / 64] |= 1u64 << (v % 64);
            }
        }
        if dot > 0 {
            pos.push(mk);
            pos_rays.push(r as i32);
            live.push(ray.clone());
        } else if dot < 0 {
            neg.push(mk);
            neg_rays.push(r as i32);
            live.push(ray.clone());
        }
    }
    let max_u = (cut + 2) as u32;

    // the candidates (the screen, both engines — reuse the CPU side)
    let mut cands: Vec<(u32, u32, u32)> = Vec::new();
    for (pi, p) in pos.iter().enumerate() {
        for (ni, n) in neg.iter().enumerate() {
            let pop = pair_union_popcount_w4(p[0], p[1], p[2], p[3], n[0], n[1], n[2], n[3], 0);
            if (pop as u32) <= max_u {
                cands.push((pi as u32, ni as u32, pop as u32));
            }
        }
    }
    if cands.is_empty() {
        return Ok((0, 0));
    }

    // the real transposed table: one row per data bit, one ray-word per
    // row (the live rays, pos-then-neg ordering, exactly the kernel's
    // pos/neg ray indexing)
    let n_rays = live.len();
    let rw_stride = ((n_rays.div_ceil(32)) + 3) & !3;
    let mut zero_bit32 = vec![0u32; 256 * rw_stride];
    for (r, ray) in live.iter().enumerate() {
        for (b, &val) in ray.iter().enumerate() {
            if b < 256 && val == 0 {
                // ray r vanishes at bit b: set the bit
                zero_bit32[b * rw_stride + r / 32] |= 1u32 << (r % 32);
            }
        }
    }
    // the real budget: the DD's bucket sort — pop_end[p] = the number of
    // live rays with popcount > p
    let mut counts = vec![0usize; 257];
    for ray in &live {
        let pop = ray.iter().filter(|&&v| v != 0).count();
        counts[pop] += 1;
    }
    let mut pop_end = vec![0i32; 257];
    let mut acc = 0usize;
    for p in (0..256).rev() {
        acc += counts[p + 1];
        pop_end[p] = acc as i32;
    }

    // the CPU adjacency (the tested reimplementation of the kernel's
    // algorithm, over the real table and budget)
    let mut expected: Vec<(u32, u32)> = Vec::new();
    for &(pi, ni, u_pop) in &cands {
        let limit = pop_end[u_pop as usize];
        if limit <= 0 {
            expected.push((pi, ni));
            continue;
        }
        let u: [u64; 4] = {
            let mut x = [0u64; 4];
            for w in 0..4 {
                x[w] = pos[pi as usize][w] | neg[ni as usize][w];
            }
            x
        };
        let free: Vec<usize> = (0..m)
            .filter(|&z| (u[z / 64] >> (z % 64)) & 1 == 0)
            .collect();
        let mut adjacent = true;
        'windows: for w_base in (0..limit as usize).step_by(32) {
            let mut cand: u32 = if w_base + 32 <= limit as usize {
                0xFFFFFFFF
            } else {
                (1u32 << (limit as usize - w_base)) - 1
            };
            let rp = pos_rays[pi as usize] as usize;
            let rn = (pos.len() + neg_rays[ni as usize] as usize) as usize;
            if rp / 32 == w_base / 32 && rp >= w_base && rp < w_base + 32 {
                cand &= !(1u32 << (rp % 32));
            }
            if rn / 32 == w_base / 32 && rn >= w_base && rn < w_base + 32 {
                cand &= !(1u32 << (rn % 32));
            }
            for &z in &free {
                cand &= zero_bit32[z * rw_stride + w_base / 32];
                if cand == 0 {
                    continue 'windows;
                }
            }
            if cand != 0 {
                adjacent = false;
                break;
            }
        }
        if adjacent {
            expected.push((pi, ni));
        }
    }
    expected.sort();

    let gpu = test_adj_gpu(
        &pos,
        &neg,
        &pos_rays,
        &neg_rays,
        &pop_end,
        &zero_bit32,
        rw_stride,
        &cands,
        m as u32,
        (cands.len() as u32).max(1),
    )?;
    let mut gpu_sorted = gpu;
    gpu_sorted.sort();
    if gpu_sorted != expected {
        return Err(format!(
            "adjacency mismatch: cpu {} vs gpu {}",
            expected.len(),
            gpu_sorted.len()
        ));
    }
    Ok((expected.len(), cands.len()))
}
