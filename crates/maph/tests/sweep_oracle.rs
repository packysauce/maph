//! The sweep of a whole rung on the GPU: writes the oracle (`SWEEP_ORACLE=<path>`) — the rows in the order
//! `sweep_state` processes them (with their indices), the basis state before them, and the final state of
//! `sweep_state` after all rows, for (2,2,2,2). Rays are padded to the kernels' DIM = 49 with zeros.

use maph::number::frac::Frac;
use maph::search::facets::{affine_coordinates, behaviours, integer_ray, sweep_state};

const PAD: usize = 49;

fn pad(v: &[i128]) -> Vec<i128> {
    let mut out = v.to_vec();
    out.resize(PAD, 0);
    out
}

fn state_lines(label: &str, rays: &[Vec<i128>], masks: &[[u64; 8]]) -> String {
    let mut text = format!("{label} {}\n", rays.len());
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
    text
}

#[test]
fn the_sweep_oracle_of_the_smallest_rung() {
    let Some(path) = std::env::var_os("SWEEP_ORACLE") else {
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
    let (rays1, masks1, done1, _) = sweep_state(&rows, rows.len() + d, 100_000);
    // the rows in the order the sweep processes them: natural index order, skipping the chosen basis rows
    let order: Vec<usize> = (0..rows.len()).filter(|i| !done0.contains(i)).collect();
    let mut text = format!(
        "dim {dim}\nmin_shared {}\npending {}\n",
        dim - 2,
        order.len()
    );
    for i in &order {
        let row = pad(&integer_ray(&rows[*i]));
        text.push_str(&format!(
            "row {i} {}\n",
            row.iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    text.push_str(&state_lines("initial", &rays0, &masks0));
    text.push_str(&state_lines("final", &rays1, &masks1));
    // per-row checkpoints: the state after m more rows
    for m in 1..=order.len() {
        let (rm, mm, _, _) = sweep_state(&rows, d + m, 100_000);
        text.push_str(&state_lines(&format!("state {m}"), &rm, &mm));
    }
    assert_eq!(done1.len(), rows.len(), "all rows should be done");
    std::fs::write(path, text).unwrap();
}
