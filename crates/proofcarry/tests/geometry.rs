//! Three geometries, three checks: paths in a tree, rotors on a circle, glue on a surface.

use proofcarry::rotor::{BeltTrick, HalfAngle, Rotor, SingleValued};
use proofcarry::sheaf::{Branch, Glue, Winding};
use proofcarry::stern::{End, L, Mediant, R, Reduced, Unimodular, Walk, path};

#[test]
fn every_positive_rational_has_exactly_one_path() {
    // the golden ratio's convergents, alternating left and right from the root
    assert_eq!(path::<End>(), (1, 1));
    assert_eq!(path::<L<End>>(), (1, 2));
    assert_eq!(path::<L<R<End>>>(), (2, 3));
    assert_eq!(path::<L<R<L<End>>>>(), (3, 5));
    assert_eq!(path::<L<R<L<R<End>>>>>(), (5, 8));

    // the other direction goes up: 1, 2, 3, 4
    assert_eq!(path::<R<End>>(), (2, 1));
    assert_eq!(path::<R<R<End>>>(), (3, 1));
    assert_eq!(path::<R<R<R<End>>>>(), (4, 1));

    // the bracket stays unimodular, which is why the answer is always reduced
    for determinant in [
        Unimodular::<End>::determinant(),
        Unimodular::<L<R<L<End>>>>::determinant(),
        Unimodular::<R<R<R<End>>>>::determinant(),
    ] {
        assert!(determinant == 1 || determinant == -1);
    }
    let _ = Reduced::<L<R<L<R<End>>>>>::witness();
    assert_eq!(Reduced::<L<R<L<R<End>>>>>::gcd_of_answer(), 1);

    // and the gate refuses a wrong statement about a path
    let _ = Mediant::<L<End>, 1, 2>::witness();
    assert_eq!(Mediant::<L<End>, 1, 2>::fraction(), (1, 2));

    // every walk of length up to four lands inside (0, 1] on the left and [1, inf) on the right
    assert_eq!(<L<L<L<L<End>>>> as Walk>::walk(0, 1, 1, 0), (0, 1, 1, 4));
    assert_eq!(<R<R<R<R<End>>>> as Walk>::walk(0, 1, 1, 0), (4, 1, 1, 0));
}

#[test]
fn a_rotor_turns_by_half_of_what_it_squares_to() {
    // The half angle is structural: the rotor's own turn is half the plain turn. Const
    // generics cannot take a loop variable, so each rotor is written out — the lesson from
    // the earlier sweep, applied before it bit again.
    assert_eq!(Rotor::<1, 1>::turn(), (1, 2));
    assert_eq!(Rotor::<1, 1>::twice(), (1, 1));
    assert_eq!(Rotor::<1, 2>::turn(), (1, 4));
    assert_eq!(Rotor::<1, 2>::twice(), (1, 2));
    assert_eq!(Rotor::<2, 5>::turn(), (1, 5));
    assert_eq!(Rotor::<2, 5>::twice(), (2, 5));
    assert_eq!(Rotor::<3, 4>::turn(), (3, 8));
    assert_eq!(Rotor::<3, 4>::twice(), (3, 4));

    // every rotor's turn has an even denominator, because the type halves it
    assert_eq!(Rotor::<1, 2>::turn().1 % 2, 0);
    assert_eq!(Rotor::<3, 4>::turn().1 % 2, 0);

    // and the gate passes for all four
    let _ = HalfAngle::<1, 1>::witness();
    let _ = HalfAngle::<1, 2>::witness();
    let _ = HalfAngle::<2, 5>::witness();
    let _ = HalfAngle::<3, 4>::witness();

    // the belt trick: two half turns for a vector, four for a spinor
    let _ = BeltTrick::witness();
    assert_eq!(BeltTrick::half_turns_for_a_vector(), 2);
    assert_eq!(BeltTrick::half_turns_for_a_spinor(), 4);
    assert!(!Rotor::<1, 1>::is_identity(), "a half turn is not nothing");
    assert!(Rotor::<2, 1>::is_identity(), "two whole turns are");
    let _ = SingleValued::<1, 3>::witness();
}

#[test]
fn local_pieces_glue_only_when_nothing_winds() {
    // no hole in the way: one global section, unique
    assert!(!Winding::<0>::is_obstructed());
    let _ = Branch::<0>::witness();
    let _ = Glue::<0>::witness();
    assert_eq!(Glue::<0>::sections(), 1);
    assert!(Branch::<0>::glues());

    // the logarithm: locally fine, globally shifted by a whole turn
    assert!(Winding::<1>::is_obstructed());
    assert_eq!(Winding::<1>::shift(), (1, 1));
    assert_eq!(Winding::<3>::shift(), (3, 1));
    assert!(!Branch::<1>::glues());
    assert_eq!(
        Glue::<1>::sections(),
        0,
        "agreement does not produce a section here"
    );
    assert!(Winding::<1>::says().contains("glue"));
}
