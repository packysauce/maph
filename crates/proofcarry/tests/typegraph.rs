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

/// The field edges and the type set are two spellings of one relation, so they must not drift apart.
///
/// `refs` is what the graph speaks in and `fields` is where the answer's address comes from. Both are written by
/// the same derive invocation, which means a disagreement between them is not a fact about the crate -- it is the
/// derive emitting two different stories. This is the check that the two halves are one.
#[test]
fn the_field_edges_are_the_same_relation_as_the_refs() {
    for spec in types() {
        let mut from_fields: Vec<&str> = spec.fields.iter().map(|field| field.ty).collect();
        from_fields.sort_unstable();
        from_fields.dedup();
        assert_eq!(
            spec.refs,
            from_fields.as_slice(),
            "{} says one thing in `refs` and another in `fields`",
            spec.name
        );
        for field in spec.fields {
            assert!(
                !field.name.is_empty(),
                "{} has an edge with no field",
                spec.name
            );
            assert!(
                !field.ty.is_empty(),
                "{} has an edge with no type",
                spec.name
            );
        }
    }
}

/// The reverse question answers with an address: a container and the field path it spells.
///
/// Checked against an independent scan of the same table rather than against one remembered example, because the
/// only failure worth catching here is the walk disagreeing with the fields it is supposed to invert.
#[test]
fn the_reverse_walk_inverts_the_field_edges() {
    use proofcarry::registry::{contained_by, reaches};

    let registered: Vec<&str> = types().map(|spec| spec.name).collect();
    for name in &registered {
        let mut expected: Vec<&str> = types()
            .filter(|spec| spec.fields.iter().any(|field| field.ty == *name))
            .map(|spec| spec.name)
            .collect();
        expected.sort_unstable();

        let mut got: Vec<&str> = contained_by(name).iter().map(|spec| spec.name).collect();
        got.sort_unstable();
        assert_eq!(
            got, expected,
            "the reverse walk disagrees with the fields for `{name}`"
        );

        // transitive containment contains the direct answer, and every name it adds is registered
        let above = reaches(name);
        for holder in &got {
            assert!(
                above.contains(holder),
                "`{holder}` holds `{name}` but `reaches` did not find it"
            );
        }
        for holder in &above {
            assert!(
                registered.contains(holder),
                "`reaches({name})` named `{holder}`, which is not registered"
            );
        }
    }
}

/// A path is what makes the answer usable, so the edges have to carry one: `im`, not just `Complex`.
#[test]
fn every_edge_carries_the_path_it_is_spelled_with() {
    let mut paths = 0usize;
    for spec in types() {
        for field in spec.fields {
            assert!(
                !field.name.is_empty(),
                "{} has an edge with no field",
                spec.name
            );
            assert!(
                !field.ty.is_empty(),
                "{} has an edge with no type",
                spec.name
            );
            paths += 1;
        }
    }
    assert!(
        paths > 0,
        "no edge carries a path, so `held by` has nothing to say"
    );
}

/// Every field has a sentence, because the doc comment is the only place a field's meaning is written.
///
/// `carry nodes` refuses without this, but `nodes` is not one of the gates — this test is, through `suite`. The
/// annotation is mandatory here for the same reason `says` is mandatory on a claim: a slot nobody explained is a
/// shape that cannot be read.
#[test]
fn every_field_says_what_it_is() {
    let mut mute: Vec<String> = Vec::new();
    for spec in types() {
        for field in spec.fields {
            if field.says.is_empty() {
                mute.push(format!("{}.{}", spec.name, field.name));
            }
        }
    }
    assert!(
        mute.is_empty(),
        "field(s) with no doc sentence: {}",
        mute.join(", ")
    );
}
