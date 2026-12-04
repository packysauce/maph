//! The socket structure axis: what the node editor draws as a shape, and its one-way wiring rule.

use proofcarry::nodegraph::{ABroadcastIsFreeAndASamplingIsNot, Structure, broadcasts_into};

const LAW: ABroadcastIsFreeAndASamplingIsNot = ABroadcastIsFreeAndASamplingIsNot::witness();

const ALL: [Structure; 4] = [
    Structure::Single,
    Structure::Field,
    Structure::Grid,
    Structure::List,
];

#[test]
fn the_claim_evaluates_at_compile_time() {
    let _ = LAW;
}

#[test]
fn every_structure_accepts_itself() {
    for here in ALL {
        assert!(broadcasts_into(here, here), "{here:?} refused itself");
    }
}

#[test]
fn the_relation_is_strictly_asymmetric_on_the_one_free_lift() {
    assert!(broadcasts_into(Structure::Single, Structure::Field));
    assert!(
        !broadcasts_into(Structure::Field, Structure::Single),
        "a field would be accepted where a single value is wanted"
    );
}

#[test]
fn grid_and_list_are_never_interchangeable() {
    assert!(!broadcasts_into(Structure::Grid, Structure::List));
    assert!(!broadcasts_into(Structure::List, Structure::Grid));
    assert!(!broadcasts_into(Structure::Single, Structure::Grid));
    assert!(!broadcasts_into(Structure::Grid, Structure::Single));
    assert!(!broadcasts_into(Structure::Single, Structure::List));
    assert!(!broadcasts_into(Structure::List, Structure::Single));
}

#[test]
fn five_of_the_sixteen_wirings_are_free() {
    let allowed: Vec<(Structure, Structure)> = ALL
        .iter()
        .flat_map(|from| ALL.iter().map(move |to| (*from, *to)))
        .filter(|(from, to)| broadcasts_into(*from, *to))
        .collect();
    assert_eq!(
        ALL.len() * ALL.len(),
        16,
        "the sweep did not cover every pair"
    );
    assert_eq!(
        allowed.len(),
        5,
        "the free wirings were {allowed:?}: four identities plus one broadcast, and nothing else"
    );
}
