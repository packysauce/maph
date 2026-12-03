//! One declaration in, all the pieces out.
//!
//! The same statement has to exist three times to be fuzzed: as a body a person
//! can read, as a `Mirror` the tactic can call, and as a set of damaged siblings
//! it can kill. Writing those by hand is why the tactic had exactly one user.
//! This macro writes all three from the one thing somebody wants to type.

/// Declare a claim, its mirror, and the damaged siblings it should be able to
/// tell itself apart from.
///
/// ```
/// # use proofcarry_tactic::claim;
/// claim! {
///     /// Division leaves a quotient and a remainder.
///     QuotientAndRemainder(n: usize, d: usize) -> bool {
///         d != 0 && { let (q, r) = (n / d, n % d); q * d + r == n && r < d }
///     }
///
///     fault off_by_one "quotient off by one" (n: usize, d: usize) {
///         d != 0 && (n / d + 1) * d + n % d == n
///     }
/// }
///
/// let claim = QuotientAndRemainder::SOUND;
/// assert_eq!(QuotientAndRemainder::VARIANTS.len(), 2);
/// # use proofcarry_tactic::{Case, Mirror};
/// assert!(claim.holds(&Case::new([7, 2])));
/// ```
///
/// The declaration is the interface. Each claim gets `SOUND`, `VARIANTS`, a
/// `Mirror` impl and a `Mutation` impl, and the siblings keep the labels they
/// were given.
#[macro_export]
macro_rules! claim {
    // The shape without the body: everything a filled claim has, except that the
    // statement answers `Unknown` rather than guessing. A blank is not a failure
    // and not a pass, and the verdict reports it as such.
    (
        $(#[$meta:meta])*
        $name:ident ( $($arg:ident : $ty:ty),+ $(,)? ) -> bool blank
        $(
            $(#[$fmeta:meta])*
            fault $fault_fn:ident $label:literal ( $($farg:ident : $fty:ty),+ $(,)? ) $fault:block
        )*
    ) => {
        $crate::claim! {
            $(#[$meta])*
            $name ( $($arg: $ty),+ ) -> bool { $crate::Blank }
            $(
                $(#[$fmeta])*
                fault $fault_fn $label ( $($farg: $fty),+ ) $fault
            )*
        }
    };

    (
        $(#[$meta:meta])*
        $name:ident ( $($arg:ident : $ty:ty),+ $(,)? ) -> bool $sound:block
        $(
            $(#[$fmeta:meta])*
            fault $fault_fn:ident $label:literal ( $($farg:ident : $fty:ty),+ $(,)? ) $fault:block
        )*
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy)]
        pub struct $name {
            variant: usize,
        }

        impl $name {
            /// The statement as written.
            pub const SOUND: Self = Self { variant: 0 };

            /// Every variant, named. Index 0 is the claim itself.
            pub const VARIANTS: &'static [(&'static str, fn($($ty),+) -> $crate::Answer)] = &[
                ("sound", __pc_sound),
                $( ($label, $fault_fn), )*
            ];

            /// Which variant this value is: 0 for the claim, then the siblings.
            pub const fn variant(&self) -> usize {
                self.variant
            }
        }

        #[allow(non_snake_case)]
        fn __pc_sound($($arg: $ty),+) -> $crate::Answer {
            $crate::answer_of($sound)
        }

        $(
            $(#[$fmeta])*
            #[allow(non_snake_case)]
            fn $fault_fn($($farg: $fty),+) -> $crate::Answer {
                $crate::answer_of($fault)
            }
        )*

        impl $crate::Mirror for $name {
            fn answer(&self, case: &$crate::Case) -> $crate::Answer {
                let (_, variant) = Self::VARIANTS[self.variant];
                // One repetition per argument, so the count comes from the
                // declaration rather than from arithmetic in macro land.
                let mut next = 0usize;
                variant($({
                    let $arg = case.at(next);
                    next += 1;
                    $arg
                }),+)
            }
        }

        impl $crate::Mutation for $name {
            fn siblings(&self) -> Vec<$crate::Sibling<Self>> {
                (1..Self::VARIANTS.len())
                    .map(|i| $crate::Sibling::new(Self::VARIANTS[i].0, Self { variant: i }))
                    .collect()
            }
        }
    };
}
