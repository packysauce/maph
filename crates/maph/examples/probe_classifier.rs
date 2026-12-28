//! The probe-tone classifier (untracked): can an orbit be named by its
//! resonance — cheaply? The signature: each class's vertex-value function has
//! per-party marginals, and the sorted marginal multisets are orbit
//! invariants (the group permutes the strategies within each party, so the
//! marginals permute with it). The classifier: an unseen facet's ray → its
//! vertex-value function → its two marginal multisets → the match against
//! the banked class profiles. Ground truth: the lazy orbit BFS over the
//! walk's representatives. The receipt: the accuracy over all 129,096
//! facets, plus both timings.

use maph::number::Frac;
use maph::search::facets::{affine_coordinates, behaviours, vertex_generators};
use maph::search::gale_dd::{HoloPolicy, ray_from_tight_mask, walk_classes};
use maph::search::integer_rows::dot_int;

fn main() {
    let (sa, oa, sb, ob) = (2usize, 2usize, 2usize, 8usize);
    let report = walk_classes(sa, oa, sb, ob, 200_000, HoloPolicy::Auto, None).expect("the walk");
    println!(
        "the walk: {} facets in {} classes, {:.1}s",
        report.facets,
        report.classes.len(),
        report.elapsed_s
    );
    let vertices = behaviours(sa, oa, sb, ob);
    let n = vertices.len();
    let (coordinates, _affine_dim) = affine_coordinates(&vertices);
    let hom_rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();

    // the truth: the orbit BFS from the walk's representatives — the same
    // machinery the walk's classification uses, recorded per mask
    let t_bfs = std::time::Instant::now();
    let generators = vertex_generators(sa, oa, sb, ob);
    let words = n.div_ceil(64);
    let tail = n % 64;
    let mut truth: std::collections::HashMap<Vec<u64>, usize> = std::collections::HashMap::new();
    let mut orbits: Vec<Vec<Vec<u64>>> = Vec::new();
    for (ci, mk) in report.masks.iter().enumerate() {
        let id = ci + 1;
        let mut orbit = vec![mk.clone()];
        truth.insert(mk.clone(), id);
        let mut head = 0usize;
        while head < orbit.len() {
            let cur = orbit[head].clone();
            head += 1;
            for g in &generators {
                let mut img = vec![0u64; words];
                for v in 0..n {
                    if (cur[v / 64] >> (v % 64)) & 1 == 1 {
                        let w = g[v];
                        img[w / 64] |= 1u64 << (w % 64);
                    }
                }
                if truth.insert(img.clone(), id).is_none() {
                    orbit.push(img);
                }
            }
        }
        orbits.push(orbit);
    }
    let bfs_s = t_bfs.elapsed().as_secs_f64();
    let total: usize = orbits.iter().map(|o| o.len()).sum();
    println!(
        "the orbit BFS: {} classes, {} masks, {:.1}s",
        orbits.len(),
        total,
        bfs_s
    );

    // the classifier: the marginal multisets, banked from the reps, matched
    // per facet — scored against the BFS's truth
    let fibres_b = ob.pow(sb as u32);
    let fibres_a = oa.pow(sa as u32);
    let t_cls = std::time::Instant::now();
    let mut profile_of_class: std::collections::HashMap<usize, (Vec<i128>, Vec<i128>)> =
        std::collections::HashMap::new();
    for (ci, rep) in report.masks.iter().enumerate() {
        let ray = ray_from_tight_mask(rep, &hom_rows).expect("the rep's ray");
        let (ma, mb) = marginals(&ray, &hom_rows, n, fibres_a, fibres_b);
        profile_of_class.insert(ci + 1, (ma, mb));
    }
    let profiles: Vec<(usize, (Vec<i128>, Vec<i128>))> = profile_of_class
        .iter()
        .map(|(k, v)| (*k, v.clone()))
        .collect();
    let mut matched = 0usize;
    let mut mismatched = 0usize;
    for orbit in &orbits {
        let truth_id = truth[&orbit[0]];
        for mk in orbit.iter().skip(1) {
            let ray = ray_from_tight_mask(mk, &hom_rows).expect("the ray");
            let (ma, mb) = marginals(&ray, &hom_rows, n, fibres_a, fibres_b);
            let mut got = 0usize;
            // the ± calibration: the ray's sign is arbitrary per facet, so the
            // profile can be the rep's exact negation — the sorted negation is
            // the reversed negation
            let ma_n: Vec<i128> = ma.iter().rev().map(|x| -x).collect();
            let mb_n: Vec<i128> = mb.iter().rev().map(|x| -x).collect();
            for (cid, (pa, pb)) in &profiles {
                let pos = *pa == ma && *pb == mb;
                let neg = *pa == ma_n && *pb == mb_n;
                if pos || neg {
                    got = *cid;
                    break;
                }
            }
            if got == truth_id {
                matched += 1;
            } else {
                mismatched += 1;
                if mismatched <= 5 {
                    let m: u64 = mk.iter().map(|w| w.count_ones() as u64).sum();
                    println!(
                        "  a mismatch: the truth class {truth_id}, the profile match {got} (m {m})"
                    );
                }
            }
        }
    }
    let cls_s = t_cls.elapsed().as_secs_f64();
    println!(
        "\n=== the receipt: {matched} matched, {mismatched} mismatched over {} facets ===",
        matched + mismatched
    );
    println!(
        "=== the timings: the orbit BFS {bfs_s:.1}s vs the marginal classifier {cls_s:.1}s ==="
    );
}

fn marginals(
    ray: &[i128],
    hom_rows: &[Vec<Frac>],
    n: usize,
    fibres_a: usize,
    fibres_b: usize,
) -> (Vec<i128>, Vec<i128>) {
    // f(v) = dot(ray, hom_row(v)) — the homogenized row, exactly the rows the
    // ray was solved against
    let mut ma = vec![0i128; fibres_a];
    let mut mb = vec![0i128; fibres_b];
    for v in 0..n {
        let fa = v / fibres_b;
        let fb = v % fibres_b;
        let row = &hom_rows[v];
        let mut s = 0i128;
        for (r, x) in ray.iter().zip(row.iter()) {
            s += r * x.numerator();
        }
        ma[fa] += s;
        mb[fb] += s;
    }
    ma.sort_unstable();
    mb.sort_unstable();
    (ma, mb)
}
