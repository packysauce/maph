//! The certificate the enumeration is for: one line per facet class of a local polytope — the facet
//! inequality (integer coefficients on the affine coordinates, constant last) and the vertices it is tight
//! on — plus the count of classes and the dimension and vertex count of the polytope.
//!
//! Search terms: facet certificate, Bell local polytope, facet classes, facet inequality, tight vertices,
//! adjacency closure, CERT_OK.

use super::facets::{affine_coordinates, behaviours, tight_mask};
use super::pivot::{
    Canonicaliser, canonical_mask_hybrid, gift_wrap_classes, neighbour, positivity_seed,
    ridges_with_retry, seed_block_ridge_hits, stabiliser_generators_of,
};
use crate::number::frac::Frac;

/// The certificate of the class walk started from `seed`, as text: header, then one block per class.
pub fn certificate(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
) -> String {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, dim) = affine_coordinates(&vertices);
    let classes = gift_wrap_classes(settings_a, outcomes_a, settings_b, outcomes_b);
    let mut out = String::new();
    out.push_str(&format!(
        "maph facet certificate ({settings_a},{outcomes_a},{settings_b},{outcomes_b})\n\
         vertices {} dimension {} facet classes {}\n",
        vertices.len(),
        dim,
        classes.len()
    ));
    // class keys: the canonical form of each representative's tight set, so a neighbour's class is a lookup
    let keys: Vec<Vec<u64>> = classes
        .iter()
        .map(|ray| {
            canonical_mask_hybrid(
                settings_a,
                outcomes_a,
                settings_b,
                outcomes_b,
                &tight_mask(ray, &coordinates),
            )
        })
        .collect();
    let d = dim + 1;
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let mut closed = true;
    for (index, ray) in classes.iter().enumerate() {
        let mask = tight_mask(ray, &coordinates);
        let mut tight: Vec<usize> = Vec::new();
        for (word, bits) in mask.iter().enumerate() {
            let mut bits = *bits;
            while bits != 0 {
                tight.push(word * 64 + bits.trailing_zeros() as usize);
                bits &= bits - 1;
            }
        }
        let tight_text: Vec<String> = tight.iter().map(|i| i.to_string()).collect();
        let coefficients: Vec<String> = ray.iter().map(|c| c.to_string()).collect();
        // ridges of the representative; each ridge's other facet's class should be on the list
        let ridges = ridges_with_retry(&tight, &vertices, None, 1).unwrap_or_default();
        let mut across: Vec<String> = Vec::new();
        for ridge in &ridges {
            let other = neighbour(ridge, &rows, ray, d);
            let key = canonical_mask_hybrid(
                settings_a,
                outcomes_a,
                settings_b,
                outcomes_b,
                &tight_mask(&other, &coordinates),
            );
            match keys.iter().position(|k| *k == key) {
                Some(j) => across.push(j.to_string()),
                None => {
                    across.push("unlisted".to_string());
                    closed = false;
                }
            }
        }
        out.push_str(&format!(
            "class {index}: inequality [{}] tight [{}] ridges {} across [{}]\n",
            coefficients.join(" "),
            tight_text.join(" "),
            ridges.len(),
            across.join(" ")
        ));
    }
    out.push_str(&format!(
        "closed under adjacency: {}\n",
        if closed { "yes" } else { "no" }
    ));
    out
}

/// Canonicalise a batch of raw masks: GPU grid canonicaliser when a daemon/runner is configured,
/// otherwise the precomputed CPU canonicaliser with a raw-mask cache.
fn canonicalize_batch(
    raws: &[Vec<u64>],
    canon: &Canonicaliser,
    cache: &mut std::collections::HashMap<Vec<u64>, Vec<u64>>,
) -> Vec<Vec<u64>> {
    if !raws.is_empty() && raws.iter().all(|m| m.len() == 4) {
        if std::env::var("METAL_GRID_DAEMON").is_ok() || std::env::var("METAL_GRID_RUNNER").is_ok()
        {
            let mut out: Vec<Vec<u64>> = Vec::with_capacity(raws.len());
            let mut start = 0usize;
            while start < raws.len() {
                let end = (start + 65_536).min(raws.len());
                let packed: Vec<[u64; 4]> = raws[start..end]
                    .iter()
                    .map(|m| [m[0], m[1], m[2], m[3]])
                    .collect();
                if let Some(got) = crate::search::kernel::canonical_masks_metal(&packed) {
                    out.extend(got.into_iter().map(|m| m.to_vec()));
                } else {
                    for raw in &raws[start..end] {
                        let k = match cache.get(raw) {
                            Some(k) => k.clone(),
                            None => {
                                let k = canon.mask(raw);
                                cache.insert(raw.clone(), k.clone());
                                k
                            }
                        };
                        out.push(k);
                    }
                }
                start = end;
            }
            return out;
        }
    }
    raws.iter()
        .map(|raw| match cache.get(raw) {
            Some(k) => k.clone(),
            None => {
                let k = canon.mask(raw);
                cache.insert(raw.clone(), k.clone());
                k
            }
        })
        .collect()
}

/// Reduce a ridge list to orbits under the facet stabiliser generators.
/// Returns `(ridge_orbit_id, orbit_rep_ridge_index, orbit_size)` with `ridge_orbit_id[i]` giving the
/// orbit index of ridge `i`.
fn ridge_orbit_reduce(
    ridges: &[Vec<usize>],
    generators: &[Vec<usize>],
) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let mut index: std::collections::HashMap<Vec<usize>, usize> =
        std::collections::HashMap::with_capacity(ridges.len());
    for (i, r) in ridges.iter().enumerate() {
        index.insert(r.clone(), i);
    }
    let mut orbit_of = vec![usize::MAX; ridges.len()];
    let mut reps: Vec<usize> = Vec::new();
    let mut sizes: Vec<usize> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    for start in 0..ridges.len() {
        if orbit_of[start] != usize::MAX {
            continue;
        }
        let id = reps.len();
        reps.push(start);
        orbit_of[start] = id;
        stack.clear();
        stack.push(start);
        let mut size = 0usize;
        while let Some(k) = stack.pop() {
            size += 1;
            for g in generators {
                let mut img: Vec<usize> = ridges[k].iter().map(|&v| g[v]).collect();
                img.sort_unstable();
                if let Some(&j) = index.get(&img) {
                    if orbit_of[j] == usize::MAX {
                        orbit_of[j] = id;
                        stack.push(j);
                    }
                }
            }
        }
        sizes.push(size);
    }
    (orbit_of, reps, sizes)
}

/// The certificate built from a precomputed class list (affine rays of the class representatives): for the
/// positivity class, whose ridge DD is the expensive one, the across list is the digit-block closure
/// (`seed_block_ridge_hits`, exact rank, across by `neighbour`) instead of the ridge DD.
pub fn certificate_of(
    settings_a: usize,
    outcomes_a: usize,
    settings_b: usize,
    outcomes_b: usize,
    rays: &[Vec<i128>],
) -> String {
    let vertices = behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
    let (coordinates, dim) = affine_coordinates(&vertices);
    let canon = Canonicaliser::new(settings_a, outcomes_a, settings_b, outcomes_b);
    let masks: Vec<Vec<u64>> = rays.iter().map(|r| tight_mask(r, &coordinates)).collect();
    let keys: Vec<Vec<u64>> = masks.iter().map(|m| canon.mask(m)).collect();
    let mut key_cache: std::collections::HashMap<Vec<u64>, Vec<u64>> =
        std::collections::HashMap::new();
    for (m, k) in masks.iter().zip(keys.iter()) {
        key_cache.insert(m.clone(), k.clone());
    }
    let seed_mask = tight_mask(
        &positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b),
        &coordinates,
    );
    let seed_index = masks.iter().position(|m| *m == seed_mask);
    let d = dim + 1;
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let hits = match seed_index {
        Some(_) => seed_block_ridge_hits(settings_a, outcomes_a, settings_b, outcomes_b, &masks),
        None => Vec::new(),
    };
    let mut out = String::new();
    out.push_str(&format!(
        "maph facet certificate ({settings_a},{outcomes_a},{settings_b},{outcomes_b})\n\
         vertices {} dimension {} facet classes {}\n",
        vertices.len(),
        dim,
        rays.len()
    ));
    let mut closed = true;
    for (index, ray) in rays.iter().enumerate() {
        let tclass = std::time::Instant::now();
        let trace = std::env::var_os("CERT_TRACE").is_some();
        let mask = &masks[index];
        let mut tight: Vec<usize> = Vec::new();
        for (word, bits) in mask.iter().enumerate() {
            let mut bits = *bits;
            while bits != 0 {
                tight.push(word * 64 + bits.trailing_zeros() as usize);
                bits &= bits - 1;
            }
        }
        let tight_text: Vec<String> = tight.iter().map(|i| i.to_string()).collect();
        let coefficients: Vec<String> = ray.iter().map(|c| c.to_string()).collect();
        let ridge_count;
        if Some(index) == seed_index && !hits.is_empty() {
            // block closure: every witness ridge T_k \ B and the neighbour across it
            let mut across: Vec<String> = Vec::new();
            let fibres_b = outcomes_b.pow(settings_b as u32);
            for (k, b) in &hits {
                let [pa, alpha, pb, beta] = *b;
                let mut ridge: Vec<usize> = Vec::new();
                for (w, word) in masks[*k].iter().enumerate() {
                    let mut word = *word;
                    while word != 0 {
                        let v = w * 64 + word.trailing_zeros() as usize;
                        word &= word - 1;
                        let fa = v / fibres_b;
                        let fb = v % fibres_b;
                        if !(((fa / outcomes_a.pow(pa as u32)) % outcomes_a) == alpha
                            && ((fb / outcomes_b.pow(pb as u32)) % outcomes_b) == beta)
                        {
                            ridge.push(v);
                        }
                    }
                }
                let other = neighbour(&ridge, &rows, &rays[*k], d);
                let raw = tight_mask(&other, &coordinates);
                let key = match key_cache.get(&raw) {
                    Some(k) => k.clone(),
                    None => {
                        let k = canon.mask(&raw);
                        key_cache.insert(raw, k.clone());
                        k
                    }
                };
                match keys.iter().position(|x| *x == key) {
                    Some(j) => across.push(j.to_string()),
                    None => {
                        across.push("unlisted".to_string());
                        closed = false;
                    }
                }
            }
            ridge_count = hits.len();
            if trace {
                eprintln!(
                    "cert class {index}: block hits {} {:.2}s cache {}",
                    hits.len(),
                    tclass.elapsed().as_secs_f64(),
                    key_cache.len()
                );
            }
            out.push_str(&format!(
                "class {index}: inequality [{}] tight [{}] ridges {} across [{}] (block closure)\n",
                coefficients.join(" "),
                tight_text.join(" "),
                ridge_count,
                across.join(" ")
            ));
            continue;
        }
        let cap: usize = std::env::var("CERT_CAP")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1_000_000);
        let attempts: u64 = std::env::var("CERT_ATTEMPTS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(6);
        let ridges = match ridges_with_retry(&tight, &vertices, Some(cap), attempts) {
            Some(r) => r,
            None => {
                closed = false;
                out.push_str(&format!(
                    "class {index}: inequality [{}] tight [{}] ridges CAPPED({cap}) across [capped]\n",
                    coefficients.join(" "),
                    tight_text.join(" ")
                ));
                continue;
            }
        };
        ridge_count = ridges.len();
        let gens = stabiliser_generators_of(settings_a, outcomes_a, settings_b, outcomes_b, mask)
            .unwrap_or_default();
        let (orbit_of, rep_indices, orbit_sizes) = ridge_orbit_reduce(&ridges, &gens);
        let rep_raws: Vec<Vec<u64>> = rep_indices
            .iter()
            .map(|&ri| {
                let other = neighbour(&ridges[ri], &rows, ray, d);
                tight_mask(&other, &coordinates)
            })
            .collect();
        let rep_keys = canonicalize_batch(&rep_raws, &canon, &mut key_cache);
        let mut rep_across = Vec::with_capacity(rep_keys.len());
        for key in rep_keys {
            match keys.iter().position(|k| *k == key) {
                Some(j) => rep_across.push(j.to_string()),
                None => {
                    rep_across.push("unlisted".to_string());
                    closed = false;
                }
            }
        }
        let mut across: Vec<String> = Vec::with_capacity(ridges.len());
        for &oid in &orbit_of {
            across.push(rep_across[oid].clone());
        }
        if trace {
            eprintln!(
                "cert class {index}: ridges {ridge_count} orbit reps {} orbits {:?} {:.2}s cache {}",
                rep_indices.len(),
                orbit_sizes,
                tclass.elapsed().as_secs_f64(),
                key_cache.len()
            );
        }
        out.push_str(&format!(
            "class {index}: inequality [{}] tight [{}] ridges {} across [{}]\n",
            coefficients.join(" "),
            tight_text.join(" "),
            ridge_count,
            across.join(" ")
        ));
    }
    out.push_str(&format!(
        "closed under adjacency: {}\n",
        if closed { "yes" } else { "no" }
    ));
    out
}
