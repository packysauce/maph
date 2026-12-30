//! The chamber: the U(1) link field with its conjugate momentum, exact.
//!
//! `link` holds the configuration (phases) and the two descent rules.
//! This module adds the other half of Hamilton's pairs so the field can
//! propagate instead of only settling: an integer electric field `E`
//! lives on the same links and is the momentum conjugate to the link
//! phase. `H = ½ Σ E² + ½ Σ f²`, with `f` the signed shortest-arc
//! plaquette flux; the exact integer leapfrog is `kick` then `drift`.
//! Two consequences, both bit-exact:
//!
//! - the charge is the divergence of `E` (not of the phase), so it is
//!   gauge-invariant, and the kick is a curl, so it preserves the charge
//!   site by site — Gauss's law is an identity of the dynamics;
//! - the force is linear in the flux, so a localized flux bump radiates
//!   two wave packets moving out at the lattice's causal speed.
//!
//! The tick's stability bound, and the kinetic matrix that meets it: with
//! the unit kinetic term the linearised dispersion is `ω²(k) = 4 − 2(cos
//! kx + cos ky) ∈ [0, 8]` (`ω = 2√2 ≈ 2.83` at the corner), and the
//! one-tick leapfrog is stable only for `ω² ≤ 4`: the corner grows
//! `3 + 2√2 ≈ 5.83` per tick. No rescaling of the phase or momentum
//! rings buys a fractional tick (`drift · kick = h² ∈ Z`, so `h = 1` is
//! the finest), so the fix is a term in `H`. `Kinetic` is one:
//! `H ⊃ ½ Σ (a E_r² + 2b E_r E_u + e E_u²)`, an integer symmetric 2×2 on
//! the two link families. Among the integer matrices with entries in
//! `[-2, 2]` only the rank-one `DIAGONAL` `½ Σ (E_r + E_u)²` stays inside
//! the band: `ω²(k) = 2 − 2 cos(kx − ky) ≤ 4`, a photon propagating on
//! the `(1, 1)` diagonal. Its edge `kx − ky = π` sits on the momentum
//! grid iff `SIDE` is even (256: marginal, the flux frozen and the
//! kernel momentum `E_r − E_u` growing four per tick); an odd torus is
//! strictly stable.
//!
//! A mixed term (phase × momentum, the rotor–translate cross term)
//! cannot help: the only local gauge-invariant integer one,
//! `c Σ f_p(θ) f_p(E)`, gives `ω² = λ(1 − c²λ)`, which is a tachyon at
//! the corner for every integer `c ≠ 0`.
//!
//! The modular chamber (`MOD = 65535`, `HALF = 2⁻¹ = 32768`,
//! `mod_kick`, `mod_drift`, `mod_step`, `mod_unstep`, `mod_omega`,
//! `mod_energy`): both the phase and the momentum live in `Z/MOD` with
//! `MOD` odd, so that 2 is a unit and the half tick exists exactly. The
//! step is linear over `Z/MOD`, invertible, and every momentum mode has
//! trace `2 − λ/4 ∈ [0, 2]` (`cos ω = 1 − λ/8`): the corner `λ = 8` is a
//! four-cycle (`ω = π/2`). The catch, measured: `2⁻¹ mod MOD = 32768` is
//! a permutation near `MOD/2`, not a small step — the half of an odd
//! residue jumps half-way around the ring — so a one-plaquette bump
//! scrambles through the ring (balanced energy 32 → ~1.4e13 in 80 ticks).
//! The algebra of the modular wave is exact; its field reading is not a
//! small-amplitude wave.
//!
//! `Rotor` adds the charged matter in the Hamiltonian form: a compact
//! phase σ per site with an integer angular momentum π, coupled through
//! `κ D²` where `D` is the signed covariant difference (gauge-invariant).
//! The conserved Gauss quantity is `div E + π`, and the loop closes in
//! both directions: the kick pushes `E` by `−κ D` (the field reacts to
//! matter) and `π` by `κ div D` (matter accelerates in the field), the
//! drift advances θ by E and σ by π.
//!
//! `census` names the localized excitations: connected lumps of the
//! energy density, called a `Photon` when no charged site sits inside,
//! a `FluxTube` when charged sites sum to zero, a `Charge` otherwise.
//!
//! Search terms: electric field, canonical momentum, Hamiltonian,
//! leapfrog, wave, photon, charge, flux tube, Gauss, cloud chamber,
//! particle census.

use super::link::{Links, Matter, SIDE, covariant_right, covariant_up, plaquette};

/// The signed shortest-arc flux of the plaquette `(x, y)`, in
/// `[-32768, 32767]`: the carrier whose square is the magnetic energy
/// and whose differences are the forces. `flux_distance` is its
/// absolute value.
pub fn signed_flux(links: &Links, x: usize, y: usize) -> i32 {
    let p = plaquette(links, x, y);
    if p >= 32768 {
        p as i32 - 65536
    } else {
        p as i32
    }
}

/// The electric field: integer momentum on the same two link families,
/// `right[(y, x)]` conjugate to `Links::right[(y, x)]`. Not wrapped — it
/// is a momentum, not an angle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Electric {
    pub right: Vec<i32>,
    pub up: Vec<i32>,
}

impl Electric {
    pub fn zero() -> Self {
        Electric {
            right: vec![0; SIDE * SIDE],
            up: vec![0; SIDE * SIDE],
        }
    }

    pub fn right(&self, x: usize, y: usize) -> i32 {
        self.right[(y % SIDE) * SIDE + x % SIDE]
    }

    pub fn up(&self, x: usize, y: usize) -> i32 {
        self.up[(y % SIDE) * SIDE + x % SIDE]
    }
}

/// Twice the electric energy, `Σ E²`.
pub fn electric_energy(e: &Electric) -> i64 {
    e.right
        .iter()
        .chain(e.up.iter())
        .map(|&v| (v as i64) * (v as i64))
        .sum()
}

/// Twice the magnetic energy, `Σ f²` over the plaquettes.
pub fn flux_energy(links: &Links) -> i64 {
    (0..SIDE * SIDE)
        .map(|i| {
            let f = signed_flux(links, i % SIDE, i / SIDE) as i64;
            f * f
        })
        .sum()
}

/// Twice the Hamiltonian: `Σ E² + Σ f²`. An integer, kept exact.
pub fn chamber_energy(links: &Links, e: &Electric) -> i64 {
    electric_energy(e) + flux_energy(links)
}

/// The electric charge at `(x, y)`: the lattice divergence of E,
/// `E_r(x,y) − E_r(x−1,y) + E_u(x,y) − E_u(x,y−1)`. Gauge-invariant (E
/// never transforms) and preserved exactly by `kick`, whose force is a
/// curl.
pub fn charge(e: &Electric, x: usize, y: usize) -> i32 {
    let xm = (x + SIDE - 1) % SIDE;
    let ym = (y + SIDE - 1) % SIDE;
    e.right(x, y) - e.right(xm, y) + e.up(x, y) - e.up(x, ym)
}

/// A site's share of the energy: `E_r² + E_u² + f²`, the three fields
/// whose source site is `(x, y)`. Summing over sites gives
/// `chamber_energy`.
pub fn site_energy(links: &Links, e: &Electric, x: usize, y: usize) -> i64 {
    let er = e.right(x, y) as i64;
    let eu = e.up(x, y) as i64;
    let f = signed_flux(links, x, y) as i64;
    er * er + eu * eu + f * f
}

/// The exact leapfrog's kick: `E += −∂H/∂θ` from the quadratic flux
/// energy `½ Σ f²`, which is the nearest-neighbour difference of the
/// signed flux. Because the force is a curl, `div E` does not move.
pub fn kick(links: &Links, e: &mut Electric) {
    for y in 0..SIDE {
        for x in 0..SIDE {
            let i = y * SIDE + x;
            let here = signed_flux(links, x, y);
            let below = signed_flux(links, x, (y + SIDE - 1) % SIDE);
            let left = signed_flux(links, (x + SIDE - 1) % SIDE, y);
            e.right[i] += below - here;
            e.up[i] += here - left;
        }
    }
}

/// The kinetic matrix of a site's two link families: the mixed electric
/// term `½ Σ (rr·E_r² + 2·ru·E_r·E_u + uu·E_u²)`. An integer symmetric
/// 2×2, so the drift `θ += K E` stays exact.
///
/// `UNIT` is the standard kinetic term `½ Σ E²`. `DIAGONAL` is the
/// rank-one `½ Σ (E_r + E_u)²` — one momentum per site shared by both
/// families. It is the one non-unit integer matrix whose linearised
/// dispersion is stable at the one-tick leapfrog:
/// `ω²(k) = 2 − 2 cos(kx − ky) ≤ 4`, a photon propagating only along
/// the `(1, 1)` diagonal. The extremum `ω² = 4` sits at `kx − ky = π`,
/// which is on the momentum grid only when `SIDE` is even (it is: 256).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kinetic {
    pub rr: i32,
    pub ru: i32,
    pub uu: i32,
}

/// `½ Σ (E_r² + E_u²)`, the standard kinetic term.
pub const UNIT: Kinetic = Kinetic {
    rr: 1,
    ru: 0,
    uu: 1,
};

/// `½ Σ (E_r + E_u)²`, the rank-one diagonal kinetic term.
pub const DIAGONAL: Kinetic = Kinetic {
    rr: 1,
    ru: 1,
    uu: 1,
};

/// Twice the electric energy with a kinetic matrix: `Σ Eᵀ K E`.
pub fn electric_energy_kinetic(e: &Electric, k: Kinetic) -> i64 {
    let (rr, ru, uu) = (k.rr as i64, k.ru as i64, k.uu as i64);
    (0..SIDE * SIDE)
        .map(|i| {
            let (er, eu) = (e.right[i] as i64, e.up[i] as i64);
            rr * er * er + 2 * ru * er * eu + uu * eu * eu
        })
        .sum()
}

/// Twice the Hamiltonian with a kinetic matrix: `Σ Eᵀ K E + Σ f²`.
pub fn chamber_energy_kinetic(links: &Links, e: &Electric, k: Kinetic) -> i64 {
    electric_energy_kinetic(e, k) + flux_energy(links)
}

/// The exact leapfrog's drift with a kinetic matrix: `θ += K E` in
/// `Z/65536`, i.e. `θ_r += rr·E_r + ru·E_u`, `θ_u += ru·E_r + uu·E_u`.
pub fn drift_kinetic(links: &mut Links, e: &Electric, k: Kinetic) {
    for i in 0..SIDE * SIDE {
        let (er, eu) = (e.right[i] as i64, e.up[i] as i64);
        links.right[i] =
            (links.right[i] as i64 + k.rr as i64 * er + k.ru as i64 * eu).rem_euclid(65536) as u16;
        links.up[i] =
            (links.up[i] as i64 + k.ru as i64 * er + k.uu as i64 * eu).rem_euclid(65536) as u16;
    }
}

/// The exact leapfrog's drift: `θ += E` in `Z/65536` (`UNIT` kinetic).
pub fn drift(links: &mut Links, e: &Electric) {
    drift_kinetic(links, e, UNIT);
}

/// One symplectic-Euler step of the pure gauge field with a kinetic
/// matrix: kick, then drift.
pub fn step_kinetic(links: &mut Links, e: &mut Electric, k: Kinetic) {
    kick(links, e);
    drift_kinetic(links, e, k);
}

/// One symplectic-Euler step of the pure gauge field: kick, then drift.
pub fn step(links: &mut Links, e: &mut Electric) {
    step_kinetic(links, e, UNIT);
}

/// The squared frequency of the linearised chamber at momentum
/// `(kx, ky)`, in radians per lattice spacing: `ω²(k) = v† K v` with
/// `v = (1 − e^{−i ky}, e^{−i kx} − 1)` the flux symbol and `K` the
/// kinetic matrix:
///
/// `ω² = rr·(2 − 2 cos ky) + uu·(2 − 2 cos kx) + 2·ru·(cos kx + cos ky − 1 − cos(kx − ky))`.
///
/// The one-tick leapfrog is stable at a momentum when `0 ≤ ω² ≤ 4`
/// (the map's trace is `2 − ω²`); `ω² > 4` grows exponentially, and
/// `ω² = 4` is the marginal double root −1.
pub fn dispersion(k: Kinetic, kx: f64, ky: f64) -> f64 {
    let (cx, cy) = (kx.cos(), ky.cos());
    let (rr, ru, uu) = (k.rr as f64, k.ru as f64, k.uu as f64);
    rr * (2.0 - 2.0 * cy) + uu * (2.0 - 2.0 * cx) + 2.0 * ru * (cx + cy - 1.0 - (kx - ky).cos())
}

/// The charge sheet from localized point charges `(x, y, q)`: entries
/// at the same site add. Its total must be zero for the torus.
pub fn point_charges(points: &[(usize, usize, i32)]) -> Vec<i32> {
    let mut sheet = vec![0i32; SIDE * SIDE];
    for &(x, y, q) in points {
        sheet[(y % SIDE) * SIDE + (x % SIDE)] += q;
    }
    sheet
}

/// Solve Gauss's law: an integer `E` with `charge(e, x, y) == charges[y *
/// SIDE + x]` everywhere, for a sheet whose total is zero. The field is
/// routed along the row-major snake through every site: a link carries
/// the running total of the charge up to it, so charges on one row get
/// the straight-line flux tube between them.
pub fn electric_for(charges: &[i32]) -> Electric {
    assert_eq!(charges.len(), SIDE * SIDE, "one charge per site");
    let total: i64 = charges.iter().map(|&q| q as i64).sum();
    assert_eq!(total, 0, "the torus accepts only a zero-total charge sheet");
    let site = |k: usize| -> (usize, usize) {
        let (y, c) = (k / SIDE, k % SIDE);
        (if y % 2 == 0 { c } else { SIDE - 1 - c }, y)
    };
    let n = SIDE * SIDE;
    let mut e = Electric::zero();
    let mut running = 0i32;
    for k in 0..n {
        let (x, y) = site(k);
        running += charges[y * SIDE + x];
        let (nx, ny) = site((k + 1) % n);
        if k + 1 == n {
            // the wrap edge from (0, SIDE−1) up to (0, 0); running is 0
            assert_eq!(running, 0, "the snake must close on a zero total");
            e.up[(SIDE - 1) * SIDE] = running;
        } else if ny == y {
            if nx == x + 1 {
                e.right[y * SIDE + x] = running;
            } else {
                debug_assert_eq!(nx + 1, x);
                e.right[y * SIDE + nx] = -running;
            }
        } else {
            debug_assert_eq!(nx, x);
            debug_assert_eq!(ny, y + 1);
            e.up[y * SIDE + x] = running;
        }
    }
    e
}

// ---------------------------------------------------------------------------
// The charged matter: a compact phase with angular momentum (the rotor)
// ---------------------------------------------------------------------------

/// Matter in Hamiltonian form: a compact phase per site (reusing
/// `Matter`, so the covariant differences are the same functions) and an
/// integer canonical momentum per site. The momentum is the rotor's
/// angular momentum; under the coupling its Gauss charge is `−π` once
/// `div E + π == 0` holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rotor {
    pub phase: Matter,
    pub momentum: Vec<i32>,
}

impl Rotor {
    pub fn zero() -> Self {
        Rotor {
            phase: Matter::zero(),
            momentum: vec![0; SIDE * SIDE],
        }
    }

    pub fn at(&self, x: usize, y: usize) -> i32 {
        self.momentum[(y % SIDE) * SIDE + x % SIDE]
    }
}

/// The rotor carrying a charge sheet: `momentum = −charges`, which makes
/// `div E + π == 0` for an `E` from `electric_for(charges)`.
pub fn rotor_for_charges(charges: &[i32]) -> Rotor {
    assert_eq!(charges.len(), SIDE * SIDE, "one charge per site");
    Rotor {
        phase: Matter::zero(),
        momentum: charges.iter().map(|&q| -q).collect(),
    }
}

fn arc(p: u16) -> i32 {
    if p >= 32768 {
        p as i32 - 65536
    } else {
        p as i32
    }
}

/// The signed covariant difference across the right link at `(x, y)`.
pub fn covariant_arc_right(links: &Links, rotor: &Rotor, x: usize, y: usize) -> i32 {
    arc(covariant_right(links, &rotor.phase, x, y))
}

/// The signed covariant difference across the up link at `(x, y)`.
pub fn covariant_arc_up(links: &Links, rotor: &Rotor, x: usize, y: usize) -> i32 {
    arc(covariant_up(links, &rotor.phase, x, y))
}

/// Twice the coupled Hamiltonian: `Σ E² + Σ f² + κ Σ D² + Σ π²`.
pub fn coupled_energy(links: &Links, e: &Electric, rotor: &Rotor, kappa: i32) -> i64 {
    let mut total = chamber_energy(links, e);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let dr = covariant_arc_right(links, rotor, x, y) as i64;
            let du = covariant_arc_up(links, rotor, x, y) as i64;
            let p = rotor.at(x, y) as i64;
            total += kappa as i64 * (dr * dr + du * du) + p * p;
        }
    }
    total
}

/// The conserved Gauss charge with matter: `div E + π` at `(x, y)`. It
/// is zero everywhere on a state built by `electric_for` +
/// `rotor_for_charges`, and the coupled leapfrog keeps it bit-exactly.
pub fn gauss(e: &Electric, rotor: &Rotor, x: usize, y: usize) -> i32 {
    charge(e, x, y) + rotor.at(x, y)
}

/// The coupled kick: the magnetic force on `E` as in `kick`, plus the
/// coupling force `−κ D` on each link, plus `κ div D` on the rotor's
/// momentum. The coupling potential is `κ/2 Σ D²`; its gradient is the
/// covariant difference.
pub fn coupled_kick(links: &Links, e: &mut Electric, rotor: &mut Rotor, kappa: i32) {
    for y in 0..SIDE {
        for x in 0..SIDE {
            let i = y * SIDE + x;
            let here = signed_flux(links, x, y);
            let below = signed_flux(links, x, (y + SIDE - 1) % SIDE);
            let left = signed_flux(links, (x + SIDE - 1) % SIDE, y);
            e.right[i] += below - here - kappa * covariant_arc_right(links, rotor, x, y);
            e.up[i] += here - left - kappa * covariant_arc_up(links, rotor, x, y);
        }
    }
    for y in 0..SIDE {
        for x in 0..SIDE {
            let div_d = covariant_arc_right(links, rotor, x, y)
                - covariant_arc_right(links, rotor, (x + SIDE - 1) % SIDE, y)
                + covariant_arc_up(links, rotor, x, y)
                - covariant_arc_up(links, rotor, x, (y + SIDE - 1) % SIDE);
            rotor.momentum[y * SIDE + x] += kappa * div_d;
        }
    }
}

/// The coupled drift: `θ += E` and `σ += π`, both in `Z/65536`.
pub fn coupled_drift(links: &mut Links, e: &Electric, rotor: &mut Rotor) {
    drift(links, e);
    for i in 0..SIDE * SIDE {
        rotor.phase.phase[i] =
            ((rotor.phase.phase[i] as i64 + rotor.momentum[i] as i64).rem_euclid(65536)) as u16;
    }
}

/// One symplectic-Euler step of the coupled gauge + matter system.
pub fn coupled_step(links: &mut Links, e: &mut Electric, rotor: &mut Rotor, kappa: i32) {
    coupled_kick(links, e, rotor, kappa);
    coupled_drift(links, e, rotor);
}

// ---------------------------------------------------------------------------
// The particle census
// ---------------------------------------------------------------------------

/// What the census calls a localized lump of field energy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Charged sites inside, net charge nonzero.
    Charge,
    /// Charged sites inside, net charge zero: a flux tube binds them.
    FluxTube,
    /// No charged site inside: a wave packet.
    Photon,
}

/// One named lump: a connected component of the energy density.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lump {
    pub kind: Kind,
    /// `Σ E² + Σ f²` over the lump's sites (twice its field energy).
    pub energy: i64,
    /// How many active sites the lump has.
    pub sites: usize,
    /// Net electric charge (`div E`) summed over the lump.
    pub net_charge: i32,
    /// The first active site in row-major scan order (the lump's anchor).
    pub x: usize,
    pub y: usize,
}

fn find(parent: &mut [usize], mut a: usize) -> usize {
    while parent[a] != a {
        parent[a] = parent[parent[a]];
        a = parent[a];
    }
    a
}

/// The particle census: every connected lump of the site energy density
/// (8-connected, torus-wrapped), named by the charges inside it. Charges
/// are the sites with `charge(e, x, y) != 0`.
pub fn census(links: &Links, e: &Electric) -> Vec<Lump> {
    let n = SIDE * SIDE;
    let mut energy = vec![0i64; n];
    let mut active = vec![false; n];
    for i in 0..n {
        let (y, x) = (i / SIDE, i % SIDE);
        let e_site = site_energy(links, e, x, y);
        energy[i] = e_site;
        active[i] = e_site != 0;
    }
    let mut parent: Vec<usize> = (0..n).collect();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let i = y * SIDE + x;
            if !active[i] {
                continue;
            }
            for (dx, dy) in [(1isize, 0isize), (0, 1), (1, 1), (1, -1)] {
                let nx = (x as isize + dx).rem_euclid(SIDE as isize) as usize;
                let ny = (y as isize + dy).rem_euclid(SIDE as isize) as usize;
                let j = ny * SIDE + nx;
                if active[j] {
                    let (ri, rj) = (find(&mut parent, i), find(&mut parent, j));
                    if ri != rj {
                        parent[rj] = ri;
                    }
                }
            }
        }
    }
    struct Acc {
        energy: i64,
        sites: usize,
        net_charge: i32,
        charged_sites: usize,
        x: usize,
        y: usize,
    }
    let mut acc: Vec<Option<Acc>> = (0..n).map(|_| None).collect();
    for i in 0..n {
        if !active[i] {
            continue;
        }
        let root = find(&mut parent, i);
        let (y, x) = (i / SIDE, i % SIDE);
        let q = charge(e, x, y);
        let a = acc[root].get_or_insert(Acc {
            energy: 0,
            sites: 0,
            net_charge: 0,
            charged_sites: 0,
            x,
            y,
        });
        a.energy += energy[i];
        a.sites += 1;
        a.net_charge += q;
        if q != 0 {
            a.charged_sites += 1;
        }
    }
    let mut lumps: Vec<Lump> = acc
        .into_iter()
        .enumerate()
        .filter_map(|(i, a)| {
            a.map(|a| Lump {
                kind: if a.charged_sites == 0 {
                    Kind::Photon
                } else if a.net_charge == 0 {
                    Kind::FluxTube
                } else {
                    Kind::Charge
                },
                energy: a.energy,
                sites: a.sites,
                net_charge: a.net_charge,
                x: a.x,
                y: a.y,
            })
        })
        .collect();
    lumps.sort_by_key(|l| (l.y, l.x));
    lumps
}

// ---------------------------------------------------------------------------
// The modular chamber: both canonical variables in Z/M, M odd
// ---------------------------------------------------------------------------

/// The modulus of the modular chamber: odd, so that 2 is a unit and the
/// half tick exists as an exact integer operation.
pub const MOD: i32 = 65535;

/// The half tick `h = 2⁻¹ mod MOD = (MOD + 1)/2`.
pub const HALF: i32 = (MOD + 1) / 2;

/// `x mod MOD` as the residue in `0..MOD`.
pub fn residue(x: i64) -> i32 {
    x.rem_euclid(MOD as i64) as i32
}

/// A residue's balanced representative in `[−32767, 32767]`.
pub fn balanced(x: i32) -> i32 {
    let r = x.rem_euclid(MOD);
    if r > MOD / 2 { r - MOD } else { r }
}

/// The modular chamber's plaquette flux at `(x, y)`: the linear sum of
/// the four link phases mod `MOD`. No shortest arc is taken — the field
/// lives in the ring, so the whole map is linear over `Z/MOD`.
pub fn mod_flux(links: &Links, x: usize, y: usize) -> i32 {
    let p = links.right(x, y) as i64 + links.up((x + 1) % SIDE, y) as i64
        - links.right(x, (y + 1) % SIDE) as i64
        - links.up(x, y) as i64;
    residue(p)
}

/// The half-tick kick: `E += h·F(θ)` mod `MOD`, with `h = 2⁻¹` and the
/// flux curl `F_r(x, y) = f(x, y−1) − f(x, y)`,
/// `F_u(x, y) = f(x, y) − f(x−1, y)`.
pub fn mod_kick(links: &Links, e: &mut Electric) {
    let h = HALF as i64;
    for y in 0..SIDE {
        for x in 0..SIDE {
            let i = y * SIDE + x;
            let here = mod_flux(links, x, y) as i64;
            let below = mod_flux(links, x, (y + SIDE - 1) % SIDE) as i64;
            let left = mod_flux(links, (x + SIDE - 1) % SIDE, y) as i64;
            e.right[i] = residue(e.right[i] as i64 + h * (below - here));
            e.up[i] = residue(e.up[i] as i64 + h * (here - left));
        }
    }
}

/// The half-tick drift: `θ += h·E` mod `MOD`.
pub fn mod_drift(links: &mut Links, e: &Electric) {
    let h = HALF as i64;
    for i in 0..SIDE * SIDE {
        links.right[i] = residue(links.right[i] as i64 + h * e.right[i] as i64) as u16;
        links.up[i] = residue(links.up[i] as i64 + h * e.up[i] as i64) as u16;
    }
}

/// One modular tick: half kick, then half drift — a linear map over
/// `Z/MOD` whose every momentum mode has trace `2 − λ/4 ∈ [0, 2]`, so
/// every mode rotates instead of growing.
pub fn mod_step(links: &mut Links, e: &mut Electric) {
    mod_kick(links, e);
    mod_drift(links, e);
}

/// The exact inverse of `mod_step`: un-drift with the old momentum, then
/// un-kick at the recovered phase.
pub fn mod_unstep(links: &mut Links, e: &mut Electric) {
    let h = HALF as i64;
    for i in 0..SIDE * SIDE {
        links.right[i] = residue(links.right[i] as i64 - h * e.right[i] as i64) as u16;
        links.up[i] = residue(links.up[i] as i64 - h * e.up[i] as i64) as u16;
    }
    for y in 0..SIDE {
        for x in 0..SIDE {
            let i = y * SIDE + x;
            let here = mod_flux(links, x, y) as i64;
            let below = mod_flux(links, x, (y + SIDE - 1) % SIDE) as i64;
            let left = mod_flux(links, (x + SIDE - 1) % SIDE, y) as i64;
            e.right[i] = residue(e.right[i] as i64 - h * (below - here));
            e.up[i] = residue(e.up[i] as i64 - h * (here - left));
        }
    }
}

/// The rotation angle per modular tick of the linearised mode at
/// momentum `(kx, ky)`: `cos ω = 1 − λ/8` with
/// `λ = 4 − 2(cos kx + cos ky)`, so `0 ≤ ω ≤ π/2` for every mode (the
/// corner `λ = 8` is `ω = π/2`, a four-cycle).
pub fn mod_omega(kx: f64, ky: f64) -> f64 {
    let lambda = 4.0 - 2.0 * (kx.cos() + ky.cos());
    (1.0 - lambda / 8.0).clamp(-1.0, 1.0).acos()
}

/// Twice the balanced modular energy: `Σ bal(E)² + Σ bal(f)²`. A reading
/// of the field while it stays far from the wrap `MOD/2`; in the ring
/// there is no quadratic invariant (the map is a permutation).
pub fn mod_energy(links: &Links, e: &Electric) -> i64 {
    let mut total = 0i64;
    for i in 0..SIDE * SIDE {
        let er = balanced(e.right[i]) as i64;
        let eu = balanced(e.up[i]) as i64;
        total += er * er + eu * eu;
    }
    for y in 0..SIDE {
        for x in 0..SIDE {
            let f = balanced(mod_flux(links, x, y)) as i64;
            total += f * f;
        }
    }
    total
}
