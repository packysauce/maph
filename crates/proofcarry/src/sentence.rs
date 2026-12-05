//! A sentence about arithmetic, written once and evaluated twice.
//!
//! A check that only runs under `cargo test` is weaker than one the compiler performs; a check that only the
//! compiler performs has no name a person can grep for. [`sentence!`] gives one body both: the `const` item is
//! evaluated while the crate compiles -- so a false statement fails the **build** -- and the `#[test]` is the same
//! block under the sentence's name, so `cargo test the_eighth_turn` finds it.
//!
//! ```
//! proofcarry::sentence!(two_and_two_are_four, {
//!     assert!(2 + 2 == 4);
//! });
//! ```
//!
//! The two items live in different namespaces on purpose: the `const` is a value, the module is a type, so one
//! identifier carries both without a second name to keep in step.

/// Evaluate `body` at compile time and again as a test named after `name`.
///
/// The test is `name::sentence`, because a function inside the module cannot also be called `name`.
///
/// A sentence that rests on other checks says so, and the dependency graph keeps the edge:
///
/// ```
/// proofcarry::sentence!(the_second_follows, needs = ["two_and_two_are_four"], {
///     assert!(2 + 2 == 4);
/// });
/// ```
#[macro_export]
macro_rules! sentence {
    ($(#[$meta:meta])* $name:ident, $body:block) => {
        $crate::sentence!($(#[$meta])* $name, needs = [], $body);
    };
    ($(#[$meta:meta])* $name:ident, needs = [$($need:literal),* $(,)?], $body:block) => {
        $(#[$meta])*
        #[allow(non_upper_case_globals, dead_code)]
        const $name: () = $body;

        #[cfg(feature = "registry")]
        $crate::registry::inventory::submit! {
            $crate::registry::SentenceSpec {
                name: stringify!($name),
                module: module_path!(),
                needs: &[$($need),*],
            }
        }

        $(#[$meta])*
        #[cfg(test)]
        mod $name {
            #[allow(unused_imports)]
            use super::*;

            #[test]
            fn sentence() $body
        }
    };
}
