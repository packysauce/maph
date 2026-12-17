//! The certificate the enumeration is for: one line per facet class of a local polytope — the facet
//! inequality (integer coefficients on the affine coordinates, constant last) and the vertices it is tight
//! on — plus the count of classes and the dimension and vertex count of the polytope.
//!
//! Search terms: facet certificate, Bell local polytope, facet classes, facet inequality, tight vertices,
//! adjacency closure, CERT_OK.

use super::facets::{affine_coordinates, behaviours, tight_mask};
use super::pivot::{canonical_mask_hybrid, gift_wrap_classes, neighbour, ridges_with_retry};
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
