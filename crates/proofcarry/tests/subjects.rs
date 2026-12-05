//! What a thing is about: the module table, and the marker types that override it.

#![cfg(feature = "registry")]

use proofcarry::registry::{ClaimSpec, inventory};
use proofcarry::subject::{ALL, MODULE_SUBJECTS, Metadata, Subject, subject_of_module};

/// Every registered module is assigned, so no claim can quietly land in a bucket called "unassigned".
///
/// This is the gate the table exists for: the assignment is a judgement, but its *completeness* is not. A new module
/// is named here on the first `cargo test` rather than appearing as a ninth subject nobody meant to create.
#[test]
fn every_module_has_a_subject() {
    let mut missing: Vec<&str> = Vec::new();
    for claim in inventory::iter::<ClaimSpec>() {
        if claim.subject.is_none()
            && subject_of_module(claim.module).is_none()
            && !missing.contains(&claim.module)
        {
            missing.push(claim.module);
        }
    }
    assert!(missing.is_empty(), "module(s) with no subject: {missing:?}");
}

/// Every assignment names a subject that exists, so the table cannot invent a bucket.
#[test]
fn every_assignment_names_a_real_subject() {
    for (module, subject) in MODULE_SUBJECTS {
        assert!(
            ALL.contains(subject),
            "`{module}` is assigned to `{subject}`, which is not one of {ALL:?}"
        );
    }
}

/// A claim that marks itself wins over its module, and the mark is a **type**.
///
/// The point of the marker is that this line cannot be a typo the compiler misses: `Analysis` is a type, and
/// `<Analysis as Subject>::NAME` is the same string the report groups by.
#[test]
fn a_mark_is_a_type_and_it_wins() {
    struct Trial;
    impl Metadata for Trial {
        type Domain = proofcarry::subject::Analysis;
    }
    assert_eq!(
        <Trial as Metadata>::Domain::NAME,
        "Analysis",
        "the marker type renders its own name"
    );
}
