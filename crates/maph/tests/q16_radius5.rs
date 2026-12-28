//! The q=16 radius-5 test (untracked probe): the aufbau scan's out-of-sample
//! prediction — at (2,2,2,16) the radius-5 ring (25 = 3²+4², the first
//! non-axis composite) should light for the first time. The shell rule's
//! sharper form is also on trial: no class may light an irrational-radius
//! mode.
//!
//! The census rides the same separable transform as the catalogue builder,
//! now over ModP<p>: a field has no zero divisors, so lit = F ≠ 0 exactly,
//! and two independent primes (65537 and 97, both ≡ 1 mod 16) confirm it —
//! the CRT split certifying the positive claims. The walk is the cost;
//! everything after it is seconds.

use maph::number::ring::Ring;
use maph::search::fourier_ring::{ModP, pow};
use maph::search::integer_rows::dot_int;
use maph::search::pivot_isa::{Face, Rows};

fn verts_of(mask: &[u64]) -> Vec<usize> {
    let mut out = Vec::new();
    for (w, word) in mask.iter().enumerate() {
        for b in 0..64u64 {
            if (word >> b) & 1 == 1 {
                out.push(w * 64 + b as usize);
            }
        }
    }
    out
}

/// The separable 4D transform, ring-generic: the layout v = (a0 + 2·a1)·q² +
/// b0 + q·b1, the b-axes ride the given root, the a-axes ride the given −1.
fn transform4d<R: Ring + Copy>(f: &[R], q: usize, zeta: R, minus_one: R) -> Vec<R> {
    let n = 4 * q * q;
    let at = |a0: usize, a1: usize, b0: usize, b1: usize| -> usize {
        (a0 + 2 * a1) * q * q + b0 + q * b1
    };
    let mut p1 = vec![R::ZERO; n];
    for a0 in 0..2 {
        for a1 in 0..2 {
            for b1 in 0..q {
                for k0 in 0..q {
                    let mut s = R::ZERO;
                    for b0 in 0..q {
                        s = s.plus(f[at(a0, a1, b0, b1)].times(pow(zeta, ((b0 * k0) % q) as u32)));
                    }
                    p1[at(a0, a1, k0, b1)] = s;
                }
            }
        }
    }
    let mut p2 = vec![R::ZERO; n];
    for a0 in 0..2 {
        for a1 in 0..2 {
            for k0 in 0..q {
                for k1 in 0..q {
                    let mut s = R::ZERO;
                    for b1 in 0..q {
                        s = s.plus(p1[at(a0, a1, k0, b1)].times(pow(zeta, ((b1 * k1) % q) as u32)));
                    }
                    p2[at(a0, a1, k0, k1)] = s;
                }
            }
        }
    }
    let mut p3 = vec![R::ZERO; n];
    for a1 in 0..2 {
        for k0 in 0..q {
            for k1 in 0..q {
                for h0 in 0..2 {
                    let mut s = R::ZERO;
                    for a0 in 0..2 {
                        s = s.plus(
                            p2[at(a0, a1, k0, k1)].times(pow(minus_one, ((a0 * h0) % 2) as u32)),
                        );
                    }
                    p3[at(h0, a1, k0, k1)] = s;
                }
            }
        }
    }
    let mut out = vec![R::ZERO; n];
    for h0 in 0..2 {
        for k0 in 0..q {
            for k1 in 0..q {
                for h1 in 0..2 {
                    let mut s = R::ZERO;
                    for a1 in 0..2 {
                        s = s.plus(
                            p3[at(h0, a1, k0, k1)].times(pow(minus_one, ((a1 * h1) % 2) as u32)),
                        );
                    }
                    out[((h0 * 2 + h1) * q + k0) * q + k1] = s;
                }
            }
        }
    }
    out
}

fn wrap(s: i128, p: u64) -> u64 {
    let pp = p as i128;
    (((s % pp) + pp) % pp) as u64
}

fn lit_modes_mod<const P: u64>(ray: &[i128], rows: &Rows, q: usize, zeta_u: u64) -> Vec<usize> {
    let n = 4 * q * q;
    let f: Vec<ModP<P>> = (0..n)
        .map(|v| ModP::<P>::new(wrap(dot_int(ray, rows.row(v)), P)))
        .collect();
    let zeta = ModP::<P>::new(zeta_u);
    let minus_one = ModP::<P>::new(P - 1);
    let fwd = transform4d(&f, q, zeta, minus_one);
    (0..n).filter(|&m| !fwd[m].is_zero()).collect()
}

/// The primitive 16-th root search over the field: the smallest g with
/// g^16 == 1 and g^8 != 1.
fn primitive16<const P: u64>() -> u64 {
    for g in 2u64..200 {
        let gp = ModP::<P>::new(g);
        if pow(gp, 16) == ModP::<P>::ONE && pow(gp, 8) != ModP::<P>::ONE {
            return g;
        }
    }
    panic!("no primitive 16-th root found below 200");
}

#[test]
fn the_radius5_ring_lights_at_q16() {
    // gated: the full (2,2,2,16) DD walk outgrows any CI budget (the
    // growth law's q = 16 territory: billions of facets; the walk
    // ground the CI suite for hours at 99% CPU). Launched
    // deliberately with Q16_R5=1, the crown_seed pattern.
    if std::env::var("Q16_R5").is_err() {
        eprintln!("skipped: Q16_R5 gates the q=16 radius-5 walk");
        return;
    }
    let q = 16usize;
    let rows = Rows::of_scenario(2, 2, 2, q).expect("the scenario certifies");
    eprintln!("the walk begins (2,2,2,16): n = {}", 4 * q * q);
    let report = maph::search::gale_dd::walk_classes(
        2,
        2,
        2,
        q,
        100_000,
        maph::search::gale_dd::HoloPolicy::Auto,
        None,
    )
    .expect("the q=16 walk");
    eprintln!("the walk found {} class masks", report.masks.len());
    let z1 = primitive16::<65537>();
    let z2 = primitive16::<97>();
    eprintln!("the carriers: root 65537 -> {z1}, root 97 -> {z2}");
    let mut radius5_classes = 0usize;
    let mut irrational_lit: Vec<(usize, usize, i64, i64)> = Vec::new();
    for (ci, mk) in report.masks.iter().enumerate() {
        let face = Face::certify(&rows, verts_of(mk)).expect("the class certifies");
        let (ray, _) = rows.facet_ray(face.verts()).expect("the ray computes");
        let l1 = lit_modes_mod::<65537>(&ray, &rows, q, z1);
        let l2 = lit_modes_mod::<97>(&ray, &rows, q, z2);
        let l1s: std::collections::BTreeSet<usize> = l1.iter().copied().collect();
        let certified: Vec<usize> = l2.into_iter().filter(|m| l1s.contains(m)).collect();
        let mut radii: std::collections::BTreeSet<u64> = std::collections::BTreeSet::new();
        for &m in &certified {
            let k1 = m % q;
            let k0 = (m / q) % q;
            let a = if k0 > q / 2 {
                k0 as i64 - q as i64
            } else {
                k0 as i64
            };
            let b = if k1 > q / 2 {
                k1 as i64 - q as i64
            } else {
                k1 as i64
            };
            let r2 = a * a + b * b;
            let r = (r2 as f64).sqrt();
            radii.insert(r2 as u64);
            if (r - r.round()).abs() > 1e-9 {
                irrational_lit.push((ci, m, a, b));
            }
        }
        let has5 = radii.contains(&25);
        if has5 {
            radius5_classes += 1;
        }
        eprintln!(
            "class {ci}: {} modes lit; radii² = {:?}; radius5 = {}",
            certified.len(),
            radii.iter().copied().collect::<Vec<_>>(),
            has5
        );
    }
    eprintln!("=== the verdict: {radius5_classes} classes light the radius-5 ring ===");
    eprintln!(
        "=== irrational-radius modes lit: {} (the rule says 0) ===",
        irrational_lit.len()
    );
    for (ci, m, a, b) in &irrational_lit {
        eprintln!("  VIOLATION: class {ci} mode {m} at ({a},{b})");
    }
    assert!(
        irrational_lit.is_empty(),
        "an irrational-radius mode lit — the shell rule is falsified"
    );
    assert!(
        radius5_classes > 0,
        "no class lights radius 5 — the prediction fails"
    );
}
