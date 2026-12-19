//! The seed (positivity) facet's stabiliser orbits on its tight vertices — the ladder.

use maph::search::pivot::seed_stabiliser_orbits;

#[test]
fn the_seed_facets_stabiliser_lumps_its_tight_vertices() {
    for (sa, oa, sb, ob) in [
        (2, 2, 2, 2),
        (2, 2, 3, 2),
        (2, 3, 2, 2),
        (2, 4, 2, 2),
        (2, 2, 3, 3),
        (2, 3, 2, 3),
        (2, 2, 4, 3),
        (2, 3, 2, 4),
        (2, 4, 2, 4),
    ] {
        let mut o = seed_stabiliser_orbits(sa, oa, sb, ob);
        o.sort_unstable_by(|a, b| b.cmp(a));
        eprintln!(
            "({sa},{oa},{sb},{ob}): orbits {o:?} total {}",
            o.iter().sum::<usize>()
        );
        if (sa, oa, sb, ob) == (2, 4, 2, 4) {
            assert_eq!(o, vec![144, 96]);
        }
    }
}
