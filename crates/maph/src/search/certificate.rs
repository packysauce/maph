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

/// Left-pad or truncate a mask to four words: scenario 2424 has 256 vertices (4 words), 2324 has 144 (3 words).
fn mask4(raw: &[u64]) -> [u64; 4] {
    let mut out = [0u64; 4];
    let mut i = 0usize;
    while i < raw.len() && i < 4 {
        out[i] = raw[i];
        i += 1;
    }
    out
}

/// Canonicalise a batch of raw masks: GPU grid canonicaliser when a daemon/runner is configured,
/// otherwise the precomputed CPU canonicaliser with a raw-mask cache.
fn canonicalize_batch(
    raws: &[[u64; 4]],
    canon: &Canonicaliser,
    cache: &mut std::collections::HashMap<[u64; 4], [u64; 4]>,
) -> Vec<[u64; 4]> {
    if !raws.is_empty() {
        if std::env::var("METAL_GRID_DAEMON").is_ok() || std::env::var("METAL_GRID_RUNNER").is_ok()
        {
            let mut out: Vec<[u64; 4]> = Vec::with_capacity(raws.len());
            let mut start = 0usize;
            while start < raws.len() {
                let end = (start + 65_536).min(raws.len());
                if let Some(got) = crate::search::kernel::canonical_masks_metal(&raws[start..end]) {
                    out.extend(got);
                } else {
                    for raw in &raws[start..end] {
                        let k = match cache.get(raw) {
                            Some(k) => *k,
                            None => {
                                let m = canon.mask(raw);
                                let k4 = mask4(&m);
                                cache.insert(*raw, k4);
                                k4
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
            Some(k) => *k,
            None => {
                let m = canon.mask(raw);
                let k4 = mask4(&m);
                cache.insert(*raw, k4);
                k4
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
    const GENS: usize = 64;
    const N: usize = 256;
    const W: usize = 4;
    const TABLE: usize = 1 << 18;
    let masks: Vec<[u64; W]> = ridges
        .iter()
        .map(|r| {
            let mut m = [0u64; W];
            for &v in r {
                m[v / 64] |= 1u64 << (v % 64);
            }
            m
        })
        .collect();
    let gen_count = generators.len().min(GENS);
    let mut gens_set = crate::search::orbit_masks::GeneratorSet::<GENS, N, 1, 64>::empty();
    for (gi, g) in generators.iter().take(GENS).enumerate() {
        gens_set.set(gi, g);
    }
    let mut table: Box<[u32; TABLE]> = vec![0u32; TABLE].into_boxed_slice().try_into().unwrap();
    let mut orbit_u = vec![u32::MAX; ridges.len()];
    let mut reps_u = vec![0u32; ridges.len()];
    let mut sizes_u = vec![0u32; ridges.len()];
    let mut stack = vec![0u32; ridges.len()];
    let (rc, _complete) =
        crate::search::orbit_masks::orbit_reduce_masks_indexed::<GENS, N, W, TABLE, 1, 64>(
            &masks,
            ridges.len(),
            gen_count,
            &gens_set,
            &mut *table,
            &mut orbit_u,
            &mut reps_u,
            &mut sizes_u,
            &mut stack,
        );
    let orbit_of: Vec<usize> = orbit_u
        .into_iter()
        .map(|x| {
            if x == u32::MAX {
                usize::MAX
            } else {
                x as usize
            }
        })
        .collect();
    let reps: Vec<usize> = reps_u[..rc].iter().map(|&x| x as usize).collect();
    let sizes: Vec<usize> = sizes_u[..rc].iter().map(|&x| x as usize).collect();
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
    let masks: Vec<[u64; 4]> = rays
        .iter()
        .map(|r| {
            let m = tight_mask(r, &coordinates);
            mask4(&m)
        })
        .collect();
    let keys: Vec<[u64; 4]> = masks
        .iter()
        .map(|m| {
            let k = canon.mask(m);
            mask4(&k)
        })
        .collect();
    let mut key_cache: std::collections::HashMap<[u64; 4], [u64; 4]> =
        std::collections::HashMap::new();
    for (m, k) in masks.iter().zip(keys.iter()) {
        key_cache.insert(*m, *k);
    }
    let seed_mask = {
        let m = tight_mask(
            &positivity_seed(settings_a, outcomes_a, settings_b, outcomes_b),
            &coordinates,
        );
        mask4(&m)
    };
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
    let hits = if seed_index.is_some() {
        let seed_vecs: Vec<Vec<u64>> = masks.iter().map(|m| m.to_vec()).collect();
        seed_block_ridge_hits(settings_a, outcomes_a, settings_b, outcomes_b, &seed_vecs)
    } else {
        Vec::new()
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
                let raw_m = tight_mask(&other, &coordinates);
                let raw = mask4(&raw_m);
                let key = match key_cache.get(&raw) {
                    Some(k) => *k,
                    None => {
                        let m = canon.mask(&raw);
                        let k4 = mask4(&m);
                        key_cache.insert(raw, k4);
                        k4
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
        let rep_raws: Vec<[u64; 4]> = rep_indices
            .iter()
            .map(|&ri| {
                let other = neighbour(&ridges[ri], &rows, ray, d);
                let m = tight_mask(&other, &coordinates);
                mask4(&m)
            })
            .collect();
        let rep_keys = canonicalize_batch(&rep_raws, &canon, &mut key_cache);
        let mut rep_across: Vec<usize> = Vec::with_capacity(rep_keys.len());
        for key in rep_keys {
            match keys.iter().position(|k| *k == key) {
                Some(j) => rep_across.push(j),
                None => {
                    rep_across.push(usize::MAX);
                    closed = false;
                }
            }
        }
        let across: Vec<usize> = orbit_of.iter().map(|&oid| rep_across[oid]).collect();
        if trace {
            eprintln!(
                "cert class {index}: ridges {ridge_count} orbit reps {} orbits {:?} {:.2}s cache {}",
                rep_indices.len(),
                orbit_sizes,
                tclass.elapsed().as_secs_f64(),
                key_cache.len()
            );
        }
        use std::fmt::Write as _;
        let mut line = String::new();
        let _ = write!(
            &mut line,
            "class {index}: inequality [{}] tight [{}] ridges {} across [",
            coefficients.join(" "),
            tight_text.join(" "),
            ridge_count
        );
        for (i, &a) in across.iter().enumerate() {
            if i > 0 {
                line.push(' ');
            }
            if a == usize::MAX {
                line.push_str("unlisted");
            } else {
                let _ = write!(&mut line, "{a}");
            }
        }
        line.push_str("]\n");
        out.push_str(&line);
    }
    out.push_str(&format!(
        "closed under adjacency: {}\n",
        if closed { "yes" } else { "no" }
    ));
    out
}
