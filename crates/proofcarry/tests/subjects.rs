//! What a thing is about: the marker types, and the mark on each claim.

#![cfg(feature = "registry")]

use proofcarry::registry::{ClaimSpec, inventory};
use proofcarry::subject::{ALL, Metadata, Subject};

/// Every claim says what it is about, and says it with a name that exists.
///
/// The subject used to be looked up from the module in a seventy-four-row table, with its own completeness test. The
/// mark is on the claim now, so the gate is simpler and stricter: a claim with no subject is named here, and a subject
/// that is not one of [`ALL`] cannot be marked at all, because the mark is a type.
#[test]
fn every_claim_has_a_subject() {
    let mut missing: Vec<&str> = Vec::new();
    for claim in inventory::iter::<ClaimSpec>() {
        match claim.subject {
            Some(subject) if ALL.contains(&subject) => {}
            Some(subject) => panic!(
                "`{}` has subject `{subject}`, which is not one of {ALL:?}",
                claim.name
            ),
            None => missing.push(claim.name),
        }
    }
    assert!(missing.is_empty(), "claim(s) with no subject: {missing:?}");
}

/// A claim marks itself, and the mark is a **type**.
///
/// The point of the marker is that the line cannot be a typo the compiler misses: `Analysis` is a type, and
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

/// A citation names an author, a year and a title — the three fields that make it checkable.
///
/// `venue` is allowed to be empty: a result attributed to a person with no publication behind it is still a source,
/// and demanding a journal would invite a fancier lie.
#[test]
fn every_citation_is_checkable() {
    let mut cited = 0usize;
    for claim in inventory::iter::<ClaimSpec>() {
        let Some(citation) = claim.citation else {
            continue;
        };
        cited += 1;
        assert!(
            citation.missing().is_none(),
            "`{}` is missing its {}",
            claim.name,
            citation.missing().unwrap_or("")
        );
        assert!(
            !citation.apa().is_empty(),
            "`{}` renders nothing in APA",
            claim.name
        );
        assert!(
            citation.mla().ends_with('.'),
            "`{}` renders no terminator in MLA",
            claim.name
        );
    }
    assert!(
        cited >= 5,
        "the crate cites nothing, so nothing is borrowed"
    );
}
