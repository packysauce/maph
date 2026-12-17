//! The certificate the enumeration is for: one line per facet class of a local polytope — the facet
//! inequality (integer coefficients on the affine coordinates, constant last) and the vertices it is tight
//! on — plus the count of classes and the dimension and vertex count of the polytope.
//!
//! Search terms: facet certificate, Bell local polytope, facet classes, facet inequality, tight vertices,
//! adjacency closure, CERT_OK.

use super::facets::{affine_coordinates, behaviours, tight_mask};
use super::pivot::gift_wrap_classes;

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
    for (index, ray) in classes.iter().enumerate() {
        let mask = tight_mask(ray, &coordinates);
        let mut tight: Vec<String> = Vec::new();
        for (word, bits) in mask.iter().enumerate() {
            let mut bits = *bits;
            while bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                tight.push((word * 64 + bit).to_string());
                bits &= bits - 1;
            }
        }
        let coefficients: Vec<String> = ray.iter().map(|c| c.to_string()).collect();
        out.push_str(&format!(
            "class {index}: inequality [{}] tight [{}]\n",
            coefficients.join(" "),
            tight.join(" ")
        ));
    }
    out
}
