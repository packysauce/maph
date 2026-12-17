//! The certificate the enumeration is for: one line per facet class of a local polytope — the facet
//! inequality (integer coefficients on the affine coordinates, constant last) and the vertices it is tight
//! on — plus the count of classes and the dimension and vertex count of the polytope.
//!
//! Search terms: facet certificate, Bell local polytope, facet classes, facet inequality, tight vertices,
//! adjacency closure, CERT_OK.

use super::facets::{affine_coordinates, behaviours, tight_mask};
use super::pivot::{
    canonical_mask_hybrid, gift_wrap_classes, neighbour, positivity_seed, ridges_with_retry,
    seed_block_ridge_hits,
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
    let masks: Vec<Vec<u64>> = rays.iter().map(|r| tight_mask(r, &coordinates)).collect();
    let keys: Vec<Vec<u64>> = masks
        .iter()
        .map(|m| canonical_mask_hybrid(settings_a, outcomes_a, settings_b, outcomes_b, m))
        .collect();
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
                let key = canonical_mask_hybrid(
                    settings_a,
                    outcomes_a,
                    settings_b,
                    outcomes_b,
                    &tight_mask(&other, &coordinates),
                );
                match keys.iter().position(|x| *x == key) {
                    Some(j) => across.push(j.to_string()),
                    None => {
                        across.push("unlisted".to_string());
                        closed = false;
                    }
                }
            }
            ridge_count = hits.len();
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
