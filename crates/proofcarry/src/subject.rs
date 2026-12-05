//! What a thing is *about*, as a type rather than a string.
//!
//! The crate's module names are precise and useless as a table of contents: `kronecker`, `tower`, `seidel` tell a
//! reader nothing about "the physics bit" or "the prime numbers bit". A subject is the coarse answer, and it is a
//! **marker type** so that a wrong one is a compile error rather than a wrong cell in a table:
//!
//! ```ignore
//! #[math(subject = Physics)]
//! pub struct MassIsNotWeight;
//! ```
//!
//! That emits `impl Metadata for MassIsNotWeight { type Domain = Physics; }`, which is a real bound somebody can
//! write -- `fn needs<T: Metadata<Domain = Physics>>()` -- and the printable name the registry carries is
//! `<Physics as Subject>::NAME`, so the table and the type cannot disagree.
//!
//! The default comes from the module (`carry report` maps module to subject), because asking for the mark on 281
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
    Geometry => "Geometry",
    UnitsPhysics => "Units & physics",
    Picture => "Picture & tooling",
    Proofs => "Proof machinery",
}

/// Which subject each **module** belongs to, by its last path segment.
///
/// The crate's module names are precise and useless as a table of contents: `kronecker`, `tower`, `seidel` say
/// nothing to somebody looking for "the physics bit" or "the prime numbers bit". This is the coarse answer.
///
/// It is a hand table because it is a **judgement** -- `moment` is analysis here and could be number theory, and no
/// derivation would be more right than this. What is not a judgement is whether it is *complete*:
/// `every_module_has_a_subject` names any module that is missing, so a new module cannot quietly land in a bucket
/// called "unassigned".
///
/// A claim that disagrees with its neighbours marks itself instead: `#[math(subject = Analysis)]`.
pub const MODULE_SUBJECTS: &[(&str, &str)] = &[
    ("algebra", "Algebra"),
    ("answer", "Proof machinery"),
    ("binary", "Numbers"),
    ("bound", "Analysis"),
    ("calculus", "Analysis"),
    ("camera", "Picture & tooling"),
    ("character", "Number theory"),
    ("circulation", "Geometry"),
    ("coins", "Numbers"),
    ("complex", "Algebra"),
    ("cone", "Geometry"),
    ("contour", "Analysis"),
    ("converge", "Analysis"),
    ("cover", "Geometry"),
    ("demo", "Picture & tooling"),
    ("divisors", "Number theory"),
    ("domain", "Analysis"),
    ("error", "Numbers"),
    ("euler", "Number theory"),
    ("explicit", "Number theory"),
    ("family", "Analysis"),
    ("foundation", "Proof machinery"),
    ("fourier", "Algebra"),
    ("gauss", "Number theory"),
    ("gon", "Number theory"),
    ("gradient", "Analysis"),
    ("gram", "Algebra"),
    ("graph", "Picture & tooling"),
    ("handoff", "Numbers"),
    ("inert", "Number theory"),
    ("interval", "Analysis"),
    ("kronecker", "Number theory"),
    ("leibniz", "Analysis"),
    ("lemniscate", "Number theory"),
    ("limit", "Analysis"),
    ("linear", "Algebra"),
    ("log", "Analysis"),
    ("log2", "Analysis"),
    ("matrix", "Algebra"),
    ("moment", "Analysis"),
    ("monomial", "Algebra"),
    ("nodegraph", "Picture & tooling"),
    ("octonion", "Algebra"),
    ("period", "Number theory"),
    ("phase", "Geometry"),
    ("physics", "Units & physics"),
    ("planes", "Algebra"),
    ("poisson", "Analysis"),
    ("preview", "Picture & tooling"),
    ("progression", "Number theory"),
    ("provenance", "Proof machinery"),
    ("quadratic", "Number theory"),
    ("quaternion", "Algebra"),
    ("radix", "Numbers"),
    ("rate", "Analysis"),
    ("ratio", "Numbers"),
    ("real", "Proof machinery"),
    ("region", "Number theory"),
    ("relog", "Analysis"),
    ("rotor", "Algebra"),
    ("seesaw", "Analysis"),
    ("sheaf", "Algebra"),
    ("signed", "Numbers"),
    ("spectrum", "Algebra"),
    ("sphere", "Geometry"),
    ("stern", "Numbers"),
    ("symbol", "Number theory"),
    ("toolbox", "Picture & tooling"),
    ("tower", "Algebra"),
    ("tube", "Geometry"),
    ("unitary", "Algebra"),
    ("units", "Units & physics"),
    ("wavelet", "Analysis"),
    ("zero", "Number theory"),
];

/// The subject a module belongs to, by its last path segment.
pub fn subject_of_module(module: &str) -> Option<&'static str> {
    let last = module.rsplit("::").next().unwrap_or(module);
    MODULE_SUBJECTS
        .iter()
        .find(|(name, _)| *name == last)
        .map(|(_, subject)| *subject)
}

/// What a type is about.
///
/// An associated **type**, not an associated `const &str`: a mistyped marker is then a compile error at the impl,
/// and `Metadata<Domain = Analysis>` is a bound a claim or a tool can require.
pub trait Metadata {
    /// Which subject this belongs to.
    type Domain: Subject;
}
