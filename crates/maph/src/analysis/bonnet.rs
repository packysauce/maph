//! The phase field: ζ as a potential, its gradient as a field, and the fall along it.
//!
//! [`crate::zeta::zeta`] records the function and [`crate::logarithm::logarithm`] records the log. Neither records
//! what the two compose into, and the composition is where every picture in `web/` comes from. `log ζ` is a
//! harmonic potential on the sphere minus its defects, so its two real parts are conjugate, and both are one
//! derivative of the same field:
//!
//! ```text
//!   F(s)             =  zeta'(s) / zeta(s)          the field
//!   grad log|zeta|   =  conj F                      the brightness gradient
//!   grad arg zeta    =  i conj F                    the phase gradient
//! ```
//!
//! The two gradients are perpendicular and of equal length, `|F|`, because `F` is a holomorphic derivative. That is
//! the radiation condition, and it is why a brightness map and a phase map are two readings of one object rather
//! than two objects.
//!
//! The third reading is what makes a ruffle a *behaviour* rather than a shape. Along
//!
//! ```text
//!   ds/dt = - zeta(s) / zeta'(s)
//! ```
//!
//! `d zeta / dt = zeta' . s' = - zeta`, so the value is multiplied by `e^(-t)`: `arg zeta` is exactly constant and
//! `log|zeta|` falls at unit speed. The isophase curves, the steepest-descent lines of `log|zeta|`, and the
//! trajectories of this field are therefore **the same curves**, which is why a picture of the phase already
//! contains the flow.

use crate::complex::Complex;
use crate::logarithm::logarithm;
use crate::zeta::zeta;
use core::marker::PhantomData;
use maph_macros::maph;

/// The potential `L(s) = log zeta(s)`.
///
/// Its real part is `log|zeta|` and its imaginary part is `arg zeta`, so the potential is the one object the two
/// pictures are slices of. It is harmonic wherever ζ is neither zero nor the pole, which is the reason the two
/// gradients are conjugate.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"L(s) = \log\zeta(s)",
    typst = "L(s) = log zeta(s)",
    definition = r"L(s) = \log\zeta(s), \qquad \Re L = \log|\zeta|, \qquad \Im L = \arg\zeta",
    definition_typst = "L(s) = log zeta(s), quad Re L = log |zeta|, quad Im L = arg zeta",
    rule(
        "the real part of the potential is the logarithm of the modulus",
        "Re log z = log |z|, applied pointwise to zeta; checked on the exact complex factors where both sides are rational",
        "the_real_part_of_a_log_is_the_log_of_a_modulus"
    ),
    rule(
        "a modulus map cannot see the phase",
        "conjugating and negating leave |z| unchanged, and two distinct points can share a modulus, so the imaginary part is not recoverable from the real one",
        "the_modulus_forgets_the_phase"
    )
)]
pub const fn log_potential<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
) -> LogPotentialAt<RN, RD, IN, ID> {
    // the potential is the logarithm composed with zeta, and both are nodes: log is under the composition
    let _ = (zeta(s), logarithm(s.re()));
    // what makes it a potential rather than a second notation: the real part is the log-modulus, and the modulus
    // cannot see the phase, so the imaginary part is a thing of its own
    let _ = crate::relog::the_real_part_of_a_log_is_the_log_of_a_modulus();
    let _ = crate::relog::the_modulus_forgets_the_phase();
    LogPotentialAt(PhantomData)
}

/// The field `F(s) = zeta'(s) / zeta(s)`: the logarithmic derivative, one derivative below the potential.
///
/// At a simple zero the field is `1/(s - rho)` -- radial, unit strength -- and at the pole it is `1/(s - 1)` with
/// the sign reversed. Every residue is real, so the flux through a loop is `2 pi` times the number of zeros inside
/// fewer the pole, which is a Gauss law with unit charges.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"F(s) = \frac{\zeta'(s)}{\zeta(s)}",
    typst = "F(s) = (zeta'(s)) / (zeta(s))",
    definition = r"F(s) = \frac{\zeta'(s)}{\zeta(s)} = \frac{d}{ds}\log\zeta(s)",
    definition_typst = "F(s) = (zeta'(s)) / (zeta(s)) = d/(d s) log zeta(s)",
    rule(
        "the winding of the field around a loop is the number of zeros inside it",
        "F has a simple pole of residue one at every zero and one of residue minus one at the pole, so walking the loop counts what it encloses",
        "the_winding_number_counts_the_zeros"
    ),
    rule(
        "the field is the potential one derivative down",
        "d/ds log zeta = zeta'/zeta, which is the potential's own gradient rather than a second construction",
        ""
    )
)]
pub const fn log_derivative<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
) -> LogDerivativeAt<RN, RD, IN, ID> {
    // the field is the potential's derivative, so the potential is the edge and there is no second definition
    let _ = (zeta(s), log_potential(s));
    // and it is what makes the argument principle a count: the winding around a loop is the zeros inside it
    let _ = crate::contour::the_winding_number_counts_the_zeros();
    LogDerivativeAt(PhantomData)
}

/// The phase `arg zeta(s)`: the imaginary part of the potential, and the level scalar a bonnet is made of.
///
/// Around each zero the phase turns exactly once, so the frill count of a level set is the argument principle
/// rather than a decoration. The phase's creases are the critical points, where its gradient vanishes.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\arg\zeta(s)",
    typst = "arg zeta(s)",
    definition = r"\arg\zeta(s) = \Im \log\zeta(s)",
    definition_typst = "arg zeta(s) = Im log zeta(s)",
    rule(
        "the modulus forgets the phase, so the phase is a node of its own",
        "|conj z| = |z| = |-z|, so no quantity built from the modulus alone can carry the argument; the phase is what the modulus throws away",
        "the_modulus_forgets_the_phase"
    ),
    rule(
        "the phase turns once around each zero",
        "the winding number of zeta around a loop is the count of zeros inside, checked by walking the image curve and counting crossings",
        "the_winding_number_counts_the_zeros"
    )
)]
pub const fn phase<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
) -> PhaseAt<RN, RD, IN, ID> {
    // the phase is the potential's imaginary part, and it is the count of zeros when walked
    let _ = (zeta(s), log_potential(s));
    let _ = crate::relog::the_modulus_forgets_the_phase();
    let _ = crate::contour::the_winding_number_counts_the_zeros();
    PhaseAt(PhantomData)
}

/// The fall `-zeta(s) / zeta'(s)`: the direction a particle travels when it is carried by the value.
///
/// This is the one field whose trajectories are the isophase curves. Along it `d zeta / dt = - zeta`, so the phase
/// is constant and the modulus decays like `e^(-t)`: a particle released anywhere slides down the brightness at
/// unit speed, frozen at its own hue, and reaches a zero only in infinite time.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"-\frac{\zeta(s)}{\zeta'(s)}",
    typst = "-(zeta(s)) / (zeta'(s))",
    definition = r"\frac{ds}{dt} = -\frac{\zeta(s)}{\zeta'(s)} \quad\Longrightarrow\quad \zeta(t) = \zeta(0)e^{-t}",
    definition_typst = "(d s)/(d t) = -(zeta(s)) / (zeta'(s)) quad => quad zeta(t) = zeta(0) e^(-t)",
    rule(
        "along the fall the phase is constant and the modulus decays",
        "d zeta / dt = zeta' . (-zeta/zeta') = -zeta, which is multiplication by e^(-t): the argument cannot change and the modulus falls at unit speed",
        ""
    ),
    rule(
        "the fall is undefined exactly where zeta' vanishes",
        "the field is zeta over zeta', so a critical point is a pole of the direction rather than a point of it",
        ""
    )
)]
pub const fn newton_flow<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
) -> NewtonFlowAt<RN, RD, IN, ID> {
    // the fall is the value over its field, so both the value and the field are edges
    let _ = (zeta(s), log_derivative(s));
    NewtonFlowAt(PhantomData)
}

/// The energy density `|zeta'(s) / zeta(s)|^2`: the squared modulus of the field.
///
/// It is `1/r^2` at every zero and at the pole, so a volume of it is a field of point lights rather than a field of
/// holes. It is also the shared length of the two gradients, which is why a density map cannot tell the brightness
/// field from the phase field.
#[maph(
    subject = crate::subject::NumberTheory,
    tex = r"\left|\frac{\zeta'(s)}{\zeta(s)}\right|^2",
    typst = "abs((zeta'(s)) / (zeta(s)))^2",
    definition = r"\left|\frac{\zeta'(s)}{\zeta(s)}\right|^2 = |\nabla\log|\zeta||^2 = |\nabla\arg\zeta|^2",
    definition_typst = "abs((zeta'(s)) / (zeta(s)))^2 = abs(grad log abs(zeta))^2 = abs(grad arg zeta)^2",
    rule(
        "the energy is unbounded at a zero and at the pole",
        "the field is 1/(s - rho) at a simple zero and 1/(s - 1) at the pole, so the square is 1/r^2 in both places: a light in one and a light of the opposite charge in the other",
        ""
    )
)]
pub const fn energy_density<const RN: usize, const RD: usize, const IN: usize, const ID: usize>(
    s: Complex<RN, RD, IN, ID>,
) -> EnergyDensityAt<RN, RD, IN, ID> {
    // the energy is the field against itself
    let _ = log_derivative(s);
    EnergyDensityAt(PhantomData)
}
