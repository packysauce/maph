//! One row step of the sweep on (2,2,2,2): writes the oracle for the GPU step (`STEP_ORACLE=<path>`) —
//! the row, the rays and masks before it, and the rays and masks after it, from `sweep_state`.
//! Rays are padded to the GPU kernels' DIM = 49 with zeros; the dot products and the dedupe do not see the padding.

use maph::number::frac::Frac;
use maph::search::facets::{affine_coordinates, behaviours, integer_ray, sweep_state};

const PAD: usize = 49;

fn pad(v: &[i128]) -> Vec<i128> {
    let mut out = v.to_vec();
    out.resize(PAD, 0);
    out
}

#[test]
fn the_step_oracle_of_the_smallest_rung() {
    let Some(path) = std::env::var_os("STEP_ORACLE") else {
        return;
    };
    let vertices = behaviours(2, 2, 2, 2);
    let (coordinates, dim) = affine_coordinates(&vertices);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let d = dim + 1;
    let (rays0, masks0, done0, _) = sweep_state(&rows, d, 100_000);
    let (rays1, masks1, done1, _) = sweep_state(&rows, d + 1, 100_000);
    let fresh: Vec<usize> = done1
        .iter()
        .copied()
        .filter(|i| !done0.contains(i))
        .collect();
    assert_eq!(
        fresh.len(),
        1,
        "one row should have been processed: {fresh:?}"
    );
    let i = fresh[0];
    let row = pad(&integer_ray(&rows[i]));
    let mut text = String::new();
    text.push_str(&format!(
        "dim {dim}\nrow_index {i}\nmin_shared {}\n",
        dim - 2
    ));
    text.push_str(&format!(
        "row {}\n",
        row.iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    ));
    for (label, rays, masks) in [("before", &rays0, &masks0), ("after", &rays1, &masks1)] {
        text.push_str(&format!("{label} {}\n", rays.len()));
        for t in 0..rays.len() {
            let ray = pad(&rays[t]);
            let mask: Vec<String> = masks[t].iter().take(4).map(|w| w.to_string()).collect();
            text.push_str(&format!(
                "ray {} | {}\n",
                ray.iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
                mask.join(" ")
            ));
        }
    }
    std::fs::write(path, text).unwrap();
}
