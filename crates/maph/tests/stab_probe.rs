//! The seed (positivity) facet's stabiliser orbits on its tight vertices: how the leftover symmetry lumps the
//! facet's own vertex polytope — the handle for a symmetry-aware ridge double description.

use maph::search::pivot::seed_stabiliser_orbits;

#[test]
fn the_seed_facets_stabiliser_lumps_its_tight_vertices() {
    let mut o = seed_stabiliser_orbits(2, 4, 2, 4);
    o.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(
        o,
        vec![144, 96],
        "seed facet tight-vertex orbits at (2,4,2,4)"
    );
    let mut o3 = seed_stabiliser_orbits(2, 3, 2, 4);
    o3.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(o3, vec![72, 36, 24]);
}
