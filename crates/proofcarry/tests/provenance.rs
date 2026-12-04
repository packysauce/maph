//! A proof term is a record of its type and its axioms, not a readable argument.

use proofcarry::provenance::{Axiom, DependsOnlyOnTheStandardThree, TheStatementIsTheArtefact};

const CLASSICAL: DependsOnlyOnTheStandardThree<3> = DependsOnlyOnTheStandardThree::<3>::witness();
const CONSTRUCTIVE: DependsOnlyOnTheStandardThree<0> =
    DependsOnlyOnTheStandardThree::<0>::witness();
const STATEMENT: TheStatementIsTheArtefact = TheStatementIsTheArtefact::witness();

#[test]
fn the_standard_three_are_the_whole_list() {
    let _ = (CLASSICAL, CONSTRUCTIVE, STATEMENT);
    assert_eq!(Axiom::count(), 3);
    assert_eq!(Axiom::ALL.len(), 3);
    for axiom in Axiom::ALL {
        assert!(axiom.is_standard());
        assert!(!axiom.says().is_empty());
    }
    // the ranks name a permutation of three, so an audit count cannot collide
    let mut ranks: Vec<usize> = Axiom::ALL.iter().map(|a| a.rank()).collect();
    ranks.sort_unstable();
    assert_eq!(ranks, vec![0, 1, 2]);
}

#[test]
fn a_proof_may_use_fewer_but_not_more() {
    assert_eq!(DependsOnlyOnTheStandardThree::<3>::used(), 3);
    assert_eq!(DependsOnlyOnTheStandardThree::<0>::used(), 0);
    assert!(DependsOnlyOnTheStandardThree::<3>::is_classical());
    assert!(!DependsOnlyOnTheStandardThree::<0>::is_classical());
    // and the names are the three, in order
    let names = DependsOnlyOnTheStandardThree::<3>::names();
    assert_eq!(names[0], "propositions that imply each other are equal");
    assert_eq!(names[2], "a choice function exists");
}

#[test]
fn what_a_reader_can_use_is_the_type_and_the_axioms() {
    assert!(TheStatementIsTheArtefact::says().contains("mirror the statement"));
    assert_eq!(TheStatementIsTheArtefact::what_a_reader_needs().len(), 2);
    assert!(DependsOnlyOnTheStandardThree::<3>::says().contains("audit"));
}
