//! The transform squared is a reflection, and the reflection fixes the middle.

use proofcarry::fourier::{FourierSquaresToReflection, MiddleIsFixed, reflect, twice};

#[test]
fn the_transform_squared_is_a_reflection_at_every_size() {
    for n in 2..64usize {
        // the squared transform and the reflection agree everywhere
        for j in 0..n {
            assert_eq!(twice(j, n), reflect(j, n), "at j = {j}, n = {n}");
        }
        // and the reflection is its own inverse
        for j in 0..n {
            assert_eq!(reflect(reflect(j, n), n), j, "at j = {j}, n = {n}");
        }
    }
    // a few gate instances, including the size the doctest uses
    let _ = FourierSquaresToReflection::<2>::witness();
    let _ = FourierSquaresToReflection::<8>::witness();
    let _ = FourierSquaresToReflection::<9>::witness();
    assert_eq!(FourierSquaresToReflection::<8>::fixed_points(), 2);
    assert_eq!(FourierSquaresToReflection::<9>::fixed_points(), 1);
}

#[test]
fn the_fixed_points_are_nothing_and_the_middle() {
    // even: two fixed points, 0 and N/2 — the discrete critical line
    for n in [2usize, 4, 10, 64] {
        assert_eq!(reflect(0, n), 0);
        assert_eq!(reflect(n / 2, n), n / 2);
        assert_eq!(FourierSquaresToReflection::<10>::fixed_points(), 2);
        let _ = n;
    }
    // odd: only nothing is fixed, which is why the line has no half-way point to sit on
    assert_eq!(FourierSquaresToReflection::<9>::fixed_points(), 1);

    let _ = MiddleIsFixed::<10>::witness();
    assert!(MiddleIsFixed::<10>::fixes_the_middle());
    assert_eq!(MiddleIsFixed::<10>::middle(), 5);
    assert_eq!(MiddleIsFixed::<10>::fixed_point_count(), 2);

    // an odd count is refused: there is no halfway point to fix
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let refused = catch_unwind(AssertUnwindSafe(|| {
        let _ = MiddleIsFixed::<9>::witness();
    }))
    .is_err();
    std::panic::set_hook(previous);
    assert!(refused, "an odd size has no middle");
}
