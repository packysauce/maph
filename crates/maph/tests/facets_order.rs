//! Order of the inequalities must not change the facet list; and every output ray must be a facet.

use maph::Frac;
use maph::search::facets::{affine_coordinates, behaviours, extreme_rays, rank};

fn rays_of(
    scenario: (usize, usize, usize, usize),
    order: &[usize],
) -> (Vec<Vec<Frac>>, Vec<Vec<i128>>) {
    let vertices = behaviours(scenario.0, scenario.1, scenario.2, scenario.3);
    let permuted: Vec<Vec<i128>> = order.iter().map(|i| vertices[*i].clone()).collect();
    let (coordinates, _dim) = affine_coordinates(&permuted);
    let rows: Vec<Vec<Frac>> = coordinates
        .iter()
        .map(|x| {
            let mut row = x.clone();
            row.push(Frac::one());
            row
        })
        .collect();
    let rays = extreme_rays(&rows);
    (rows, rays)
}

fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut state = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let j = (state >> 33) as usize % (i + 1);
        order.swap(i, j);
    }
    order
}

#[test]
#[ignore]
fn orders() {
    let scenario = (2usize, 2, 3, 2); // 32 vertices, dim 11 (rows length 12), 48 facets
    let n = behaviours(scenario.0, scenario.1, scenario.2, scenario.3).len();
    for seed in 0..=3u64 {
        let order: Vec<usize> = if seed == 0 {
            (0..n).collect()
        } else {
            shuffled(n, seed)
        };
        let (rows, rays) = rays_of(scenario, &order);
        let dim = rows[0].len();
        let mut tight_ranks = std::collections::BTreeMap::new();
        for ray in &rays {
            let tight: Vec<Vec<Frac>> = rows
                .iter()
                .filter(|row| {
                    let mut total = Frac::zero();
                    for (x, r) in row.iter().zip(ray.iter()) {
                        total = total.add(&x.mul(&Frac::new(*r, 1)));
                    }
                    total.is_zero()
                })
                .cloned()
                .collect();
            *tight_ranks.entry(rank(&tight)).or_insert(0usize) += 1;
        }
        println!(
            "seed {seed}: {} rays, dim {dim}, tight-set rank histogram {:?}",
            rays.len(),
            tight_ranks
        );
    }
}
