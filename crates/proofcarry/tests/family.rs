//! One behaviour, four cases, written once.

// A constant assertion is this crate's idiom: the check happens at compile time and the test only names it.
#![allow(clippy::assertions_on_constants)]
use proofcarry::family::{BlockCount, Case, Complete, Exclusion, Kind, Regrouping, Shown, Squeeze};

const REGROUP: Shown<Regrouping> = Shown::<Regrouping>::witness();
const COUNT: Shown<BlockCount> = Shown::<BlockCount>::witness();
const EXCLUDE: Shown<Exclusion> = Shown::<Exclusion>::witness();
const SQUEEZE: Shown<Squeeze> = Shown::<Squeeze>::witness();
const COMPLETE: Complete = Complete::witness();

#[test]
fn the_same_impl_serves_every_case() {
    let _ = (REGROUP, COUNT, EXCLUDE, SQUEEZE, COMPLETE);
    assert_eq!(Shown::<Regrouping>::kind(), Kind::Regroup);
    assert_eq!(Shown::<BlockCount>::kind(), Kind::Count);
    assert_eq!(Shown::<Exclusion>::kind(), Kind::Sign);
    assert_eq!(Shown::<Squeeze>::kind(), Kind::Positivity);
    assert_eq!(Shown::<Regrouping>::name(), "products regrouped");
    assert_eq!(Shown::<Squeeze>::name(), "a square that cannot be negative");
}

#[test]
fn behaviour_keyed_on_the_marker_is_written_once() {
    // the same method decides differently for two cases, with one definition
    assert!(!REGROUP.excludes());
    assert!(!COUNT.excludes());
    assert!(EXCLUDE.excludes());
    assert!(SQUEEZE.excludes());
}

#[test]
fn the_family_is_complete_over_the_four_kinds() {
    assert!(Complete::is_complete());
    assert_eq!(Complete::cases(), Complete::kinds());
    assert_eq!(Complete::kinds(), 4);
    // and every case's arithmetic was demonstrated at compile time
    assert!(Regrouping::DEMONSTRATES);
    assert!(BlockCount::DEMONSTRATES);
    assert!(Exclusion::DEMONSTRATES);
    assert!(Squeeze::DEMONSTRATES);
}
