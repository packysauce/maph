//! The trichotomy and `core::cmp::Ordering` must never disagree.

use core::cmp::Ordering;

use proofcarry::binary::{Larger, Same, Smaller, Twice, TwicePlusOne, Zero};
use proofcarry::order::{AsOrdering, of, ordering_of};

#[test]
fn shape_comparison_speaks_std() {
    assert_eq!(ordering_of::<Zero, Zero>(), Ordering::Equal);
    assert_eq!(ordering_of::<Zero, TwicePlusOne<Zero>>(), Ordering::Less);
    assert_eq!(ordering_of::<TwicePlusOne<Zero>, Zero>(), Ordering::Greater);
    assert_eq!(
        ordering_of::<Twice<TwicePlusOne<Zero>>, Twice<TwicePlusOne<Zero>>>(),
        Ordering::Equal
    );
}

#[test]
fn the_markers_convert_both_ways() {
    assert_eq!(Ordering::from(Smaller), Ordering::Less);
    assert_eq!(Ordering::from(Same), Ordering::Equal);
    assert_eq!(Ordering::from(Larger), Ordering::Greater);
    assert_eq!(of::<Smaller>(), Ordering::Less);
    assert_eq!(Smaller::ORDERING, Ordering::Less);
    assert_eq!(Same::ORDERING, Ordering::Equal);
    assert_eq!(Larger::ORDERING, Ordering::Greater);
}
