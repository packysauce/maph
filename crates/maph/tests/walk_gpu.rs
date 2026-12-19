//! Writes the class representatives of a rung's facet class walk (`WALK_KEYS_OUT=<path>`), so a CPU run and a
//! run with `SWEEP_RUNNER=<path>` (GPU DD) can be diffed. Env `WALK_SCENARIO=a,b,c,d` (default `2,3,2,4`).

use maph::number::frac::Frac;
use maph::search::facets::{affine_coordinates, behaviours, integer_ray};
use maph::search::pivot::{canonical_mask_hybrid, gift_wrap_classes};

fn tight_mask(ray: &[i128], rows: &[Vec<i128>]) -> Vec<u64> {
    let words = rows.len().div_ceil(64);
    let mut mask = vec![0u64; words];
    for (i, row) in rows.iter().enumerate() {
        let d: i128 = ray.iter().zip(row.iter()).map(|(a, b)| a * b).sum();
        if d == 0 {
            mask[i / 64] |= 1 << (i % 64);
        }
    }
    mask
}

#[test]
fn walk_writes_its_keys() {
    let Some(path) = std::env::var_os("WALK_KEYS_OUT") else {
        return;
    };
    let scenario = std::env::var("WALK_SCENARIO").unwrap_or_else(|_| "2,3,2,4".to_string());
    let p: Vec<usize> = scenario.split(',').map(|s| s.parse().unwrap()).collect();
    let vertices = behaviours(p[0], p[1], p[2], p[3]);
    let (coords, _) = affine_coordinates(&vertices);
    let rows: Vec<Vec<i128>> = coords
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            integer_ray(&r)
        })
        .collect();
    let reps = gift_wrap_classes(p[0], p[1], p[2], p[3]);
    let mut keys: Vec<Vec<u64>> = reps
        .iter()
        .map(|r| canonical_mask_hybrid(p[0], p[1], p[2], p[3], &tight_mask(r, &rows)))
        .collect();
    keys.sort();
    let mut text = format!("classes {}\n", keys.len());
    for k in &keys {
        text.push_str(
            &k.iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(" "),
        );
        text.push('\n');
    }
    std::fs::write(path, text).unwrap();
}
