//! The analytic toolbox, one **marker type per tool**.
//!
//! Each tool is a type with `#[math(tool(...))]`, which submits a `ToolSpec` to the link-time registry. Numbers
//! are **assigned by sorted name**, so a row is added by writing one type and no counter is maintained anywhere.
//! That is the point: there is no table to keep, no text file to parse, and no number to hand out.
//!
//! # Why these are not `#[function]` nodes
//!
//! A tool and a function look alike -- both are nodes -- and they are two different graphs. A `#[function]`'s edges
//! say *defined by*; a tool's `needs` say *must be proved before*. Merging them was attempted three ways and each
//! failed for its own reason:
//!
//! - `have` from the body's shape: `l_series` calls into the exponential and so would read `whole`, though it is
//!   written for one modulus and not for every conductor. The limitation is in the **signature's family**, not in
//!   the body, so no property of the body can report it.
//! - `needs` from the calls: `N(T)` rests on more than it calls.
//! - `needs` from the `where` bounds: `zero_count` is defined by `wobble` and `wobble` by `zero_count`, so the
//!   derived toolbox would have a cycle -- and [`crate::toolbox::load_for`] asserts a cycle away, because a load is
//!   pushed back from a goal and would never settle.
//!
//! A mutual definition is legal and a cyclic load is not, which is exactly why the two edges cannot be one edge.
//! `tests/functions.rs` pins both halves: the definition cycle exists, and every goal's load settles.

use maph_macros::math;

/// `euler product`.
#[math(tool(name = "euler product", have = "whole", needs = ""))]
pub struct EulerProduct;

/// `abel summation`.
#[math(tool(name = "abel summation", have = "whole", needs = ""))]
pub struct AbelSummation;

/// `functional equation`.
///
/// It needs two things it never declared: the **archimedean factor** `Gamma((s+a)/2)` that completes the series, and
/// the **root number** `tau/sqrt(q)` that multiplies the reflected side. Both were in the crate — `symbol::Gamma`
/// with its three rules, and `gauss`'s `tau^2 = chi(-1) q` — and the table said the equation waited on `limits`
/// alone, which is the analytic half and not the whole of it.
#[math(tool(
    name = "functional equation",
    have = "part",
    needs = "limits;archimedean factor;root number"
))]
pub struct FunctionalEquation;

/// `archimedean factor`.
///
/// `Gamma((s+a)/2)` is a **symbol with rules** in [`crate::symbol`]: the recurrence, the factorial at whole points,
/// and `Gamma(1/2) = sqrt(pi)`, which is where Gamma meets pi. `GammaAtWhole` checks the recurrence against two
/// factorial algorithms. So the factor's arithmetic is whole; what is not is the continuous argument.
#[math(tool(name = "archimedean factor", have = "part", needs = ""))]
pub struct ArchimedeanFactor;

/// `root number`.
///
/// The constant `tau(chi)/sqrt(q)` that multiplies the reflected side of the functional equation. Its **arithmetic**
/// is done: `|tau|^2 = q` and `tau^2 = chi(-1) q`, both claims in [`crate::gauss`]. What is not is `tau` for a
/// character the crate has no table for -- the field `Q(zeta_q)` has to exist first.
#[math(tool(name = "root number", have = "part", needs = "kronecker and gauss"))]
pub struct RootNumber;

/// `divisors`.
#[math(tool(name = "divisors", have = "part", needs = ""))]
pub struct Divisors;

/// `derivative operator`.
#[math(tool(name = "derivative operator", have = "whole", needs = ""))]
pub struct DerivativeOperator;

/// `re log`.
#[math(tool(name = "re log", have = "whole", needs = ""))]
pub struct ReLog;

/// `contour integral`.
#[math(tool(name = "contour integral", have = "part", needs = ""))]
pub struct ContourIntegral;

/// `argument principle`.
#[math(tool(name = "argument principle", have = "part", needs = "contour integral"))]
pub struct ArgumentPrinciple;

/// `littlewood`.
#[math(tool(
    name = "littlewood",
    have = "none",
    needs = "re log;contour integral;argument principle;limits"
))]
pub struct Littlewood;

/// `limits`.
#[math(tool(name = "limits", have = "whole", needs = ""))]
pub struct Limits;

/// `kronecker and gauss`.
#[math(tool(name = "kronecker and gauss", have = "whole", needs = ""))]
pub struct KroneckerAndGauss;

/// `L(s, chi)`.
#[math(tool(
    name = "L(s, chi)",
    have = "part",
    needs = "euler product;kronecker and gauss"
))]
pub struct LSChi;

/// `uniform conductor`.
#[math(tool(name = "uniform conductor", have = "part", needs = "L(s, chi)"))]
pub struct UniformConductor;

/// `landau`.
///
/// `part`, not `none`: the non-vanishing at `s = 1` is the crate's oldest analytic content -- `L(1, chi_4) = pi/4`,
/// with the coefficient identity checked in [`crate::leibniz::LeibnizAtOne`] and the shape of `L` checked in
/// [`crate::lseries`] (the Euler product is the Dirichlet series, coefficient for coefficient). What is *not* here is
/// Landau's own theorem: a **zero-free region** to the left of `1`, which is what the exponent argument needs.
#[math(tool(name = "landau", have = "part", needs = "L(s, chi);uniform conductor"))]
pub struct Landau;

/// `N(T)`.
#[math(tool(name = "N(T)", have = "part", needs = "re log;argument principle"))]
pub struct NT;

/// `zero density`.
#[math(tool(name = "zero density", have = "none", needs = "N(T);explicit formula"))]
pub struct ZeroDensity;

/// `mean values`.
#[math(tool(name = "mean values", have = "part", needs = ""))]
pub struct MeanValues;

/// `poisson`.
#[math(
    tool(name = "poisson", have = "part", needs = ""),
    cite(
        authors = "Poisson, S. D.",
        year = "1823",
        title = "Mémoire sur la théorie du magnétisme",
        venue = "Mémoires de l'Académie royale des sciences de l'Institut de France"
    )
)]
pub struct Poisson;

/// `theta modularity`.
#[math(
    tool(name = "theta modularity", have = "none", needs = "poisson;limits"),
    cite(
        authors = "Jacobi, C. G. J.",
        year = "1829",
        title = "Fundamenta nova theoriae functionum ellipticarum",
        venue = "Königsberg"
    )
)]
pub struct ThetaModularity;

/// `theta lifts`.
#[math(tool(name = "theta lifts", have = "none", needs = "theta modularity"))]
pub struct ThetaLifts;

/// `hecke and euler systems`.
#[math(tool(name = "hecke and euler systems", have = "none", needs = "L(s, chi)"))]
pub struct HeckeAndEulerSystems;

/// `prime-counting error`.
#[math(tool(name = "prime-counting error", have = "part", needs = ""))]
pub struct PrimeCountingError;

/// `wobble S(T)`.
///
/// The shape dump already says what this is: [`crate::wobble`]'s `defines` is `S(T) = (1/pi) arg zeta(1/2 + iT)`, the
/// **winding of zeta on the critical line**, and its `rests on` names `zero_count`. So the edge below is Riemann's
/// twice: the wobble is the argument of zeta *at* `1/2 + iT`, and it is the error term of the count the argument
/// principle produces, which is why it cannot be started from nothing however much of its ladder is here.
///
/// `part` is honest about the half that is: the **sizes** are ordered by shape arithmetic in [`crate::rate`] --
/// `log T` with no hypothesis (Backlund), `log T / log log T` under it (Littlewood), `sqrt(log log T)` typically
/// (Selberg) -- and what is missing is the count it wobbles about, which is itself only partly built.
#[math(tool(name = "wobble S(T)", have = "part", needs = "N(T)"))]
pub struct WobbleST;

/// `explicit formula`.
#[math(tool(
    name = "explicit formula",
    have = "part",
    needs = "prime-counting error;wobble S(T);limits"
))]
pub struct ExplicitFormula;

/// `inert-prime count`.
#[math(tool(
    name = "inert-prime count",
    have = "part",
    needs = "abel summation;kronecker and gauss"
))]
pub struct InertPrimeCount;

/// `twisted zero density`.
#[math(tool(
    name = "twisted zero density",
    have = "none",
    needs = "zero density;kronecker and gauss;second moment"
))]
pub struct TwistedZeroDensity;

/// `cm divisibility`.
#[math(tool(name = "cm divisibility", have = "part", needs = "kronecker and gauss"))]
pub struct CmDivisibility;

/// `gram determinant`.
#[math(tool(
    name = "gram determinant",
    have = "part",
    needs = "cm divisibility;chowla-selberg period;linear algebra"
))]
pub struct GramDeterminant;

/// `seesaw identity`.
#[math(tool(
    name = "seesaw identity",
    have = "part",
    needs = "theta modularity;gram determinant"
))]
pub struct SeesawIdentity;

/// `lift budget`.
#[math(tool(name = "lift budget", have = "whole", needs = ""))]
pub struct LiftBudget;

/// `theorems A and B`.
#[math(tool(
    name = "theorems A and B",
    have = "none",
    needs = "seesaw identity;lift budget;second moment",
    unnamed
))]
pub struct TheoremsAAndB;

/// `theorem C`.
#[math(tool(
    name = "theorem C",
    have = "none",
    needs = "lift budget;hecke and euler systems",
    unnamed
))]
pub struct TheoremC;

/// `the h cancels`.
#[math(tool(
    name = "the h cancels",
    have = "part",
    needs = "theorems A and B;theorem C"
))]
pub struct TheHCancels;

/// `the exponent is one half`.
#[math(tool(
    name = "the exponent is one half",
    have = "none",
    needs = "landau;the h cancels"
))]
pub struct TheExponentIsOneHalf;

/// `chowla-selberg period`.
#[math(tool(name = "chowla-selberg period", have = "part", needs = ""))]
pub struct ChowlaSelbergPeriod;

/// `second moment`.
#[math(tool(name = "second moment", have = "part", needs = ""))]
pub struct SecondMoment;

/// `linear algebra`.
#[math(tool(name = "linear algebra", have = "whole", needs = ""))]
pub struct LinearAlgebra;
