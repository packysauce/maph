//! The two-setting, two-outcome local polytope: facets and their orbits under the symmetry group.

use maph::local_polytope::{
    FACET_COUNT, TheTwoSettingPolytopyHasTwoFacetOrbits, VERTEX_COUNT, behaviour, facets,
    generators, induced_on_facets,
};
use maph::orbit::{closure, orbit_count, orbit_size, orbits};

const CLAIM: TheTwoSettingPolytopyHasTwoFacetOrbits =
    TheTwoSettingPolytopyHasTwoFacetOrbits::witness();

#[test]
fn the_claim_is_evaluated() {
    let _ = CLAIM;
}

#[test]
fn the_counts_of_the_small_polytope() {
    let f = facets();
    let g = generators();
    assert_eq!(f.len(), FACET_COUNT);
    assert_eq!(f.len(), 24);
    // 16 distinct deterministic behaviours
    let mut distinct = [0u16; VERTEX_COUNT];
    for v in 0..VERTEX_COUNT {
        distinct[v] = behaviour((v / 4) as u8, (v % 4) as u8);
    }
    for i in 0..VERTEX_COUNT {
        for j in i + 1..VERTEX_COUNT {
            assert_ne!(distinct[i], distinct[j]);
        }
    }
    // the group has order 128 and is transitive on the 16 vertices
    let (_, order) = closure::<VERTEX_COUNT, 7, 256>(&g);
    assert_eq!(order, 128);
    let vertex_orbits = orbits::<VERTEX_COUNT>(&g);
    assert_eq!(orbit_count(&vertex_orbits), 1);
    assert_eq!(orbit_size(&vertex_orbits, 0), 16);
    // the induced action on the 24 facets: two orbits, 16 and 8
    let mut induced = [[0usize; FACET_COUNT]; 7];
    for k in 0..7 {
        induced[k] = induced_on_facets(&g[k], &f);
    }
    let facet_orbits = orbits::<FACET_COUNT>(&induced);
    assert_eq!(orbit_count(&facet_orbits), 2);
    let mut sizes = [0usize; 2];
    let mut seen = 0usize;
    for r in 0..FACET_COUNT {
        if facet_orbits[r] == r {
            sizes[seen] = orbit_size(&facet_orbits, r);
            seen += 1;
        }
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(sizes, [16, 8]);
    // sixteen facets touch 12 vertices and eight touch 8: the positivity and correlation families
    let mut twelves = 0;
    let mut eights = 0;
    for mask in f {
        match mask.count_ones() {
            12 => twelves += 1,
            8 => eights += 1,
            other => panic!("a facet touched {other} vertices"),
        }
    }
    assert_eq!((twelves, eights), (16, 8));
}
