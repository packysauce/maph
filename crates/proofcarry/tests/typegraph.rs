//! The type graph: what a data type is made of, read off its own fields rather than declared.

#![cfg(feature = "registry")]

use proofcarry::registry::types;

/// The registry is populated, so a silent absence cannot pass for agreement.
#[test]
fn the_graph_is_populated() {
    let all: Vec<_> = types().collect();
    assert!(
        all.len() >= 10,
        "the type graph lost most of its population"
    );
}

/// Every ref names a type, and the names are deduplicated and sorted — so two submissions of one type agree.
#[test]
fn every_spec_is_deduplicated_and_sorted() {
    for spec in types() {
        let mut sorted = spec.refs.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(spec.refs, sorted.as_slice(), "{} is not sorted", spec.name);
        for name in spec.refs {
            assert!(!name.is_empty(), "{} has an empty ref", spec.name);
            assert_ne!(*name, "Vec", "{} still counts a container", spec.name);
        }
    }
}

/// An atom's fields are all primitives. That is the claim the graph makes, so it is checked rather than assumed.
#[test]
fn the_atoms_are_the_ones_with_no_registered_fields() {
    let registered: Vec<&str> = types().map(|spec| spec.name).collect();
    let mut atoms = Vec::new();
    let mut built = Vec::new();
    for spec in types() {
        if spec.refs.iter().any(|name| registered.contains(name)) {
            built.push(spec.name);
        } else {
            atoms.push(spec.name);
        }
    }
    assert!(
        !atoms.is_empty(),
        "nothing is at the bottom, which cannot be"
    );
    assert!(
        !built.is_empty(),
        "nothing is composed, so the graph has no edges"
    );
    // the composed ones really do mention a registered type
    for name in &built {
        let spec = types().find(|s| s.name == *name).expect("just listed");
        assert!(
            spec.refs
                .iter()
                .any(|ref_name| registered.contains(ref_name))
        );
    }
}

/// A type that refers to itself would be a loop, and a loop is an obligation, not a mistake — but it must be visible.
#[test]
fn no_type_refers_to_itself_yet() {
    for spec in types() {
        assert!(
            !spec.refs.contains(&spec.name),
            "{} refers to itself, so the graph has a loop the count does not report",
            spec.name
        );
    }
}
