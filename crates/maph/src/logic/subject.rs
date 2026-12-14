//! What a thing is *about*, as a type rather than a string.
//!
//! The crate's module names are precise and useless as a table of contents: `kronecker`, `tower`, `seidel` tell a
//! reader nothing about "the physics bit" or "the prime numbers bit". A subject is the coarse answer, and it is a
//! **marker type** so that a wrong one is a compile error rather than a wrong cell in a table:
//!
//! ```ignore
//! #[maph(subject = Physics)]
//! pub struct MassIsNotWeight;
//! ```
//!
//! That emits `impl Metadata for MassIsNotWeight { type Domain = Physics; }`, which is a real bound somebody can
//! write -- `fn needs<T: Metadata<Domain = Physics>>()` -- and the printable name the registry carries is
//! `<Physics as Subject>::NAME`, so the table and the type cannot disagree.
//!
//! The default comes from the module (`maph report` maps module to subject), because asking for the mark on 281
//! claims would be 281 lines of the same judgement. The mark is for the claims that disagree with their neighbours.

/// A subject, as a name a table can print.
pub trait Subject {
    /// The name a report shows.
    const NAME: &'static str;
}

macro_rules! subjects {
    ($($marker:ident => $name:literal),* $(,)?) => {
        $(
            #[doc = concat!("Claims about ", $name, ".")]
            pub struct $marker;
            impl Subject for $marker {
                const NAME: &'static str = $name;
            }
        )*

        /// Every subject, for a table that wants to be exhaustive.
        pub const ALL: &[&str] = &[ $($name),* ];
    };
}

subjects! {
    Numbers => "Numbers",
    NumberTheory => "Number theory",
    Algebra => "Algebra",
    Analysis => "Analysis",
    Statistics => "Statistics",
    Geometry => "Geometry",
    UnitsPhysics => "Units & physics",
    Picture => "Picture & tooling",
    Proofs => "Proof machinery",
}

/// `MODULE_SUBJECTS` used to live here: seventy-four rows mapping a module name to a subject, with a test to keep it
/// complete. It was a table describing where the code was, and every claim had to be looked up in it to find out what
/// it was about. The subject is written on the claim now -- `#[maph(subject = Analysis)]` -- so the fact lives with
/// the thing it is a fact about, and a new claim cannot land in a bucket nobody chose.
///
/// What a type is about.
///
/// An associated **type**, not an associated `const &str`: a mistyped marker is then a compile error at the impl,
/// and `Metadata<Domain = Analysis>` is a bound a claim or a tool can require.
pub trait Metadata {
    /// Which subject this belongs to.
    type Domain: Subject;
}
