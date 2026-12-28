//! Demo-data exporter (untracked probe, never committed): runs the class tour
//! with the DD ridge supplier and prints one JSON blob for the visual.
//! Every number in the demo comes from this run — measured, not promised.

use maph::search::gale_dd::{HoloPolicy, walk_classes};
use maph::search::pivot::canonical_mask_hybrid;
use maph::search::pivot_isa::{Face, Ridge, Rows, execute_pivot};

fn tight_mask(verts: &[usize], n: usize) -> Vec<u64> {
    let mut mk = vec![0u64; n.div_ceil(64)];
    for &v in verts {
        mk[v / 64] |= 1u64 << (v % 64);
    }
    mk
}

fn verts_of(mask: &[u64]) -> Vec<usize> {
    let mut out = Vec::new();
    for (w, word) in mask.iter().enumerate() {
        for b in 0..64u64 {
            if (word >> b) & 1 == 1 {
                out.push(w * 64 + b as usize);
            }
        }
    }
    out
}

fn class_rep(report: &maph::search::gale_dd::WalkReport, m: usize) -> Vec<u64> {
    report
        .classes
        .iter()
        .zip(&report.masks)
        .find(|(c, _)| c.m == m)
        .map(|(_, mk)| mk.clone())
        .unwrap_or_else(|| panic!("no class at m = {m}"))
}

#[test]
fn export_the_tour() {
    let mut scenarios: Vec<serde_json::Value> = Vec::new();
    for (sa, oa, sb, ob, ray_cap) in [
        (2, 2, 2, 2, 1_000),
        (2, 2, 2, 3, 5_000),
        (2, 2, 2, 4, 20_000),
    ] {
        let rows = Rows::of_scenario(sa, oa, sb, ob).expect("the scenario certifies");
        let report =
            walk_classes(sa, oa, sb, ob, ray_cap, HoloPolicy::Auto, None).expect("the walk");
        let class_canonicals: Vec<Vec<u64>> = report
            .masks
            .iter()
            .map(|mk| canonical_mask_hybrid(sa, oa, sb, ob, mk))
            .collect();
        let classify = |verts: &[usize]| -> Option<usize> {
            let mk = tight_mask(verts, rows.count());
            class_canonicals
                .iter()
                .position(|c| *c == canonical_mask_hybrid(sa, oa, sb, ob, &mk))
        };

        let template_m = 2 * ob * ob;
        let seed =
            Face::certify(&rows, verts_of(&class_rep(&report, template_m))).expect("the seed");
        let seed_class = classify(seed.verts()).expect("the seed classifies");

        // frame: the facet we hop from, its executing DD-supplied landings
        // (one per class, with the crossing detail), and how many were tried
        struct Frame {
            landings: Vec<(usize, Vec<usize>, usize)>, // (class, verts, ridge_len)
            next: usize,
        }
        let build_frame = |verts: &[usize]| -> Frame {
            let face = Face::certify(&rows, verts.to_vec()).expect("the frontier certifies");
            let mut landings: Vec<(usize, Vec<usize>, usize)> = Vec::new();
            for cand in rows.ridges_of(face.verts()) {
                let Ok(ridge) = Ridge::of(&face, cand.clone()) else {
                    continue;
                };
                let Ok(trace) = execute_pivot(&face, &ridge) else {
                    continue;
                };
                if let Some(cid) = classify(trace.neighbour.verts()) {
                    if !landings.iter().any(|(c, _, _)| *c == cid) {
                        landings.push((cid, trace.neighbour.verts().to_vec(), ridge.verts().len()));
                    }
                }
            }
            Frame { landings, next: 0 }
        };

        // the drop-cap seed reach (the boundary receipt)
        let seed_frame_drops = {
            let face = &seed;
            let mut landings: Vec<(usize, usize)> = Vec::new();
            for cand in face.ridge_candidates(3) {
                let Ok(ridge) = Ridge::of(face, cand.clone()) else {
                    continue;
                };
                let Ok(trace) = execute_pivot(face, &ridge) else {
                    continue;
                };
                if let Some(cid) = classify(trace.neighbour.verts()) {
                    if !landings.iter().any(|(c, _)| *c == cid) {
                        landings.push((cid, trace.neighbour.verts().len()));
                    }
                }
            }
            landings
        };

        // the DD tour, with per-hop detail
        let seed_frame = build_frame(seed.verts());
        let mut stack: Vec<Frame> = vec![seed_frame];
        let mut path: Vec<(usize, Vec<usize>)> = Vec::new();
        let mut hops: Vec<serde_json::Value> = Vec::new();
        let mut budget = 12usize;
        let mut done = false;
        while let Some(frame) = stack.last_mut() {
            if done || budget == 0 {
                break;
            }
            let mut on_path: Vec<usize> = vec![seed_class];
            on_path.extend(path.iter().map(|(c, _)| *c));
            let mut took = false;
            while frame.next < frame.landings.len() {
                let (cid, verts, ridge_len) = frame.landings[frame.next].clone();
                frame.next += 1;
                if !on_path.contains(&cid) {
                    let from_m = if path.is_empty() {
                        seed.verts().len()
                    } else {
                        path.last().map(|(_, v)| v.len()).unwrap_or(0)
                    };
                    hops.push(serde_json::json!({
                        "from_m": from_m,
                        "to_class": cid,
                        "to_m": verts.len(),
                        "ridge_verts": ridge_len,
                    }));
                    path.push((cid, verts.clone()));
                    budget -= 1;
                    stack.push(build_frame(&verts));
                    took = true;
                    break;
                }
            }
            if !took {
                stack.pop();
                if !path.is_empty() && stack.len() == path.len() {
                    path.pop();
                    hops.pop();
                }
                continue;
            }
            let mut all: Vec<usize> = vec![seed_class];
            all.extend(path.iter().map(|(c, _)| *c));
            all.sort_unstable();
            all.dedup();
            if all.len() == class_canonicals.len() {
                done = true;
            }
        }

        // the rung-B crossing sweep, measured here for provenance
        let (candidates, crossings, landings, ridge_sizes) = if (sa, oa, sb, ob) == (2, 2, 2, 3) {
            let cands = seed.ridge_candidates(3);
            let mut cross = 0usize;
            let mut lands: Vec<Vec<usize>> = Vec::new();
            let mut sizes: Vec<usize> = Vec::new();
            for cand in &cands {
                let Ok(ridge) = Ridge::of(&seed, cand.clone()) else {
                    continue;
                };
                let Ok(trace) = execute_pivot(&seed, &ridge) else {
                    continue;
                };
                cross += 1;
                sizes.push(ridge.verts().len());
                if !lands
                    .iter()
                    .any(|l| l.as_slice() == trace.neighbour.verts())
                {
                    lands.push(trace.neighbour.verts().to_vec());
                }
            }
            (cands.len(), cross, lands.len(), sizes)
        } else {
            (0, 0, 0, Vec::new())
        };

        scenarios.push(serde_json::json!({
            "scenario": [sa, oa, sb, ob],
            "n": rows.count(),
            "width": rows.width(),
            "facets": report.facets,
            "group_order": report.group_order,
            "classes": report.classes.iter().map(|c| serde_json::json!({
                "id": c.id, "m": c.m, "orbit": c.orbit,
            })).collect::<Vec<_>>(),
            "seed": {"class": seed_class, "m": seed.verts().len()},
            "drop_reach": seed_frame_drops.iter().map(|(c, m)| serde_json::json!({
                "class": c, "m": m,
            })).collect::<Vec<_>>(),
            "tour": hops,
            "tour_closed": done,
            "crossing_sweep": {
                "candidates": candidates, "crossings": crossings,
                "landings": landings,
                "ridge_sizes": ridge_sizes.iter().fold(
                    std::collections::BTreeMap::<usize, usize>::new(),
                    |mut acc, &s| { *acc.entry(s).or_insert(0) += 1; acc }),
            },
        }));
    }
    println!(
        "===TOUR_JSON===\n{}\n===END===",
        serde_json::to_string_pretty(&scenarios).expect("the export serialises")
    );
}
