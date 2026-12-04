//! The fn form's two experiments: the statement must hold everywhere, and every fault must die somewhere.

#![cfg(feature = "fuzz")]

use proofcarry::mathfn::DivisibilityIsReflexive;

/// Every whole number divides itself -- the statement, run over a window.
#[test]
fn the_statement_holds_over_a_window() {
    for value in 0usize..64 {
        let (_, sound) = DivisibilityIsReflexive::VARIANTS[0];
        assert!(sound(value), "the statement failed at {value}");
    }
}

/// And at least one fault must be **killed**, or the statement does not separate two different things.
///
/// A fault nothing can kill is a survivor: it means the claim is under-specified rather than proved, which is the
/// result worth having and the reason mutation is an experiment rather than decoration.
#[test]
fn every_fault_is_killed_somewhere() {
    let (_, sound) = DivisibilityIsReflexive::VARIANTS[0];
    let window: Vec<usize> = (0usize..64).collect();

    let mut survivors = Vec::new();
    let mut killed = 0usize;
    for (label, fault) in DivisibilityIsReflexive::VARIANTS.iter().skip(1) {
        // a fault is "killed" when the statement says true and the fault says false
        let witness = window
            .iter()
            .copied()
            .find(|value| sound(*value) && !fault(*value));
        match witness {
            Some(value) => {
                killed += 1;
                assert!(sound(value) && !fault(value));
            }
            None => survivors.push(*label),
        }
    }

    assert_eq!(
        DivisibilityIsReflexive::VARIANTS.len() - 1,
        killed,
        "these faults survived the whole window, so the statement does not separate them: {survivors:?}"
    );
    assert!(killed > 0, "no fault was ever killed");
}

/// The sound variant is index zero and the faults follow, which the variant table has to keep.
#[test]
fn the_variant_table_starts_with_the_statement() {
    let (label, _) = DivisibilityIsReflexive::VARIANTS[0];
    assert_eq!(label, "sound");
    assert!(
        DivisibilityIsReflexive::VARIANTS.len() > 1,
        "a claim with no fault cannot be doubted"
    );
}

use proofcarry::mathfn::RatioPlusOne;

/// The mutation experiment on a real mirror: the statement holds, and the plausible slip is caught.
///
/// `RatioPlusOne` computes with the crate's own `Frac`, so this is not a shape test — a case is two arguments and
/// the identity is `a/b + 1 = (a+b)/b`.
#[test]
fn the_ratio_statement_holds_over_a_window_and_its_fault_dies() {
    let (_, sound) = RatioPlusOne::VARIANTS[0];
    let (_, fault) = RatioPlusOne::VARIANTS[1];

    let mut killed = 0usize;
    let mut survivors = Vec::new();
    for top in 0usize..12 {
        for bottom in 0usize..12 {
            assert!(
                sound(top, bottom),
                "the statement failed at {top}/{bottom}, so the mirror is wrong"
            );
            if !fault(top, bottom) {
                killed += 1;
            }
        }
    }
    assert!(
        killed > 0,
        "the fault survived the whole window, so the statement does not separate it"
    );
    if killed == 0 {
        survivors.push("one_to_the_top");
    }
    assert!(survivors.is_empty());

    // and the fault is not merely always false: at denominator one it agrees with the statement
    assert!(
        fault(3, 0),
        "the fault disagreed even where a/b + 1 really is (a+1)/b, so it is a stub rather than a slip"
    );
}
