//! The analytic toolbox, one **marker type per tool**.
//!
//! Each tool is a type with `#[math(tool(...))]`, which submits a `ToolSpec` to the link-time registry. Numbers
//! are **assigned by sorted name**, so a row is added by writing one type and no counter is maintained anywhere.
//! That is the point: there is no table to keep, no text file to parse, and no number to hand out.

use proofcarry_macros::math;

/// `euler product`.
#[math(tool(name = "euler product", have = "whole", needs = ""))]
pub struct EulerProduct;

/// `abel summation`.
#[math(tool(name = "abel summation", have = "whole", needs = ""))]
pub struct AbelSummation;

/// `functional equation`.
#[math(tool(name = "functional equation", have = "part", needs = "limits"))]
pub struct FunctionalEquation;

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
#[math(tool(name = "landau", have = "none", needs = "L(s, chi);uniform conductor"))]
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
#[math(tool(name = "poisson", have = "part", needs = ""))]
pub struct Poisson;

/// `theta modularity`.
#[math(tool(name = "theta modularity", have = "none", needs = "poisson;limits"))]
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
#[math(tool(name = "wobble S(T)", have = "part", needs = ""))]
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
