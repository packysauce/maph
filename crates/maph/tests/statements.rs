//! A statement carries the same Lean slot a claim type does.
//!
//! `#[maph] fn` used to parse `lean(prop, by, body)`, compile, and drop it: the macro never read the slot and
//! `SentenceSpec` had nowhere to put it. This registers a sentence by hand — the macro's own emission is tested in
//! `maph-macros` — and checks that the population `maph lean` walks sees it.

#![cfg(feature = "registry")]

use maph::registry::{SentenceSpec, inventory, lean_claims};

inventory::submit! {
    SentenceSpec {
        name: "a_sentence_with_a_mirror",
        module: module_path!(),
        needs: &[],
        citation: None,
        lean: Some((
            "theSentence = true",
            "decide",
            "def theSentence : Bool := true",
        )),
    }
}

#[test]
fn a_sentence_reaches_the_lean_population() {
    let found = lean_claims();
    assert!(
        found.iter().any(|(name, prop, by, body)| {
            *name == "a_sentence_with_a_mirror"
                && *prop == "theSentence = true"
                && *by == "decide"
                && *body == "def theSentence : Bool := true"
        }),
        "the sentence's Lean statement did not reach `maph lean`: {found:?}"
    );
}
