use maph::Frac;
use maph::search::facets::{affine_coordinates, behaviours};
use maph::search::gale_dd::{
    enumerate_ns_vertices, gale_constraints, gale_dual_dd, scenario_group_order,
};

#[test]
fn ns_2222_has_24_extreme_points() {
    // Classic CHSH No-Signaling polytope NS(2,2,2,2): 16 local deterministic + 8 PR boxes = 24
    let ns = enumerate_ns_vertices(2, 2, 2, 2, 10_000).expect("NS(2,2,2,2) succeeds");
    assert!(!ns.capped);
    assert_eq!(ns.m, 16);
    assert_eq!(ns.dim, 8);
    assert_eq!(ns.k, 7);
    assert_eq!(ns.total_vertices, 24);
    assert_eq!(ns.support_histogram.get(&4), Some(&16));
    assert_eq!(ns.support_histogram.get(&8), Some(&8));
}

#[test]
fn ns_2233_has_1161_extreme_points() {
    // NS(2,3,2,3): 81 deterministic (pop=4) + 648 P_2 (pop=8) + 432 P_3 (pop=12) = 1,161 extreme points
    let ns = enumerate_ns_vertices(2, 3, 2, 3, 100_000).expect("NS(2,3,2,3) succeeds");
    assert!(!ns.capped);
    assert_eq!(ns.m, 36);
    assert_eq!(ns.dim, 24);
    assert_eq!(ns.k, 11);
    assert_eq!(ns.total_vertices, 1161);
    assert_eq!(ns.support_histogram.get(&4), Some(&81));
    assert_eq!(ns.support_histogram.get(&8), Some(&648));
    assert_eq!(ns.support_histogram.get(&12), Some(&432));
}

#[test]
fn gale_dual_dd_recovers_chsh_positivity_ridges() {
    // In (2,2,2,2), a positivity facet has m = 12 tight vertices in dim 8 (rank 8), so k = 4.
    // Every ridge of the positivity facet is a 6D face; exact count is 17 ridges!
    let vertices = behaviours(2, 2, 2, 2);
    let (coords, dim) = affine_coordinates(&vertices);
    assert_eq!(dim, 8);
    let tight: Vec<Vec<Frac>> = (0..vertices.len())
        .filter(|&i| {
            let fa = i / 4;
            let fb = i % 4;
            !(fa % 2 == 0 && fb % 2 == 0)
        })
        .map(|i| {
            let mut r = coords[i].clone();
            r.push(Frac::one());
            r
        })
        .collect();
    assert_eq!(tight.len(), 12);
    let eqs = gale_constraints(&tight);
    assert_eq!(eqs.len(), 4);
    let res = gale_dual_dd(tight.len(), &eqs, 10_000, true).expect("Gale DD succeeds");
    assert!(!res.capped);
    assert_eq!(res.mask_words, 2);
    assert!(res.has_holo);
    assert_eq!(res.masks.len(), 17);
    assert_eq!(res.rays.len(), 17);
    // Every ray must satisfy G^T * r == 0 and r >= 0
    for ray in &res.rays {
        assert!(ray.iter().all(|&x| x >= 0));
        for eq in &eqs {
            let dot: i128 = eq.iter().zip(ray.iter()).map(|(a, b)| a * b).sum();
            assert_eq!(dot, 0);
        }
    }
    assert_eq!(scenario_group_order(2, 2, 2, 2), 128);
    assert_eq!(scenario_group_order(2, 4, 2, 4), 2_654_208);

    // HoloPolicy::Force promotes exact power-of-two multiples to leave a spare top word
    assert_eq!(maph::structure::pow2_mask::words_for_bits_with_holo(64), 2);
    assert_eq!(maph::structure::pow2_mask::words_for_bits_with_holo(65), 4);
    assert_eq!(maph::structure::pow2_mask::words_for_bits_with_holo(128), 4);
    assert_eq!(maph::structure::pow2_mask::words_for_bits_with_holo(192), 4);
    assert_eq!(maph::structure::pow2_mask::words_for_bits_with_holo(193), 8);
    assert_eq!(maph::structure::pow2_mask::words_for_bits_with_holo(256), 8);

    // Auto, Force, and Off agree on exact ridge count
    let res_force = maph::search::gale_dd::gale_dual_dd_with_holo(
        tight.len(),
        &eqs,
        10_000,
        false,
        maph::search::gale_dd::HoloPolicy::Force,
    )
    .expect("Force succeeds");
    let res_off = maph::search::gale_dd::gale_dual_dd_with_holo(
        tight.len(),
        &eqs,
        10_000,
        false,
        maph::search::gale_dd::HoloPolicy::Off,
    )
    .expect("Off succeeds");
    assert!(res_force.has_holo);
    assert!(!res_off.has_holo);
    assert_eq!(res_force.masks.len(), 17);
    assert_eq!(res_off.masks.len(), 17);
}
