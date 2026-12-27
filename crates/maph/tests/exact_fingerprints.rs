//! The exact fingerprints (untracked probe): the tower's class spectra
//! re-computed over the cyclotomic carrier — the 4D separable transform
//! entirely in Q(ζ_q) via the B2 ring, the lit-mode check as the exact
//! F·conj(F) ≠ 0 with no float threshold. The float scan (the catalogue's
//! baked spectra) is the comparison target: the screener is validated or
//! corrected by this run.

use maph::number::Frac;
use maph::number::ring::Ring;
use maph::search::cyclo::{Cyclo, MAX_PHI, cyclotomic_poly, euler_phi};
use maph::search::fourier_ring::{check_root, dft_raw, idft_raw, pow};
use maph::search::integer_rows::dot_int;
use maph::search::pivot_isa::Rows;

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

fn parse_checkpoint(path: &str) -> (Vec<usize>, Vec<Vec<i128>>) {
    let text = std::fs::read_to_string(path).expect("the checkpoint reads");
    let lines: Vec<&str> = text.lines().collect();
    let scenario: Vec<usize> = lines[1]
        .strip_prefix("scenario ")
        .expect("the scenario header")
        .split_whitespace()
        .map(|t| t.parse().expect("a scenario int"))
        .collect();
    let out: usize = lines[2]
        .strip_prefix("out ")
        .expect("the out header")
        .parse()
        .expect("an out int");
    let rays: Vec<Vec<i128>> = lines
        .iter()
        .skip(3)
        .take(out)
        .map(|l| {
            l.split_whitespace()
                .map(|t| t.parse::<i128>().expect("a ray integer"))
                .collect()
        })
        .collect();
    (scenario, rays)
}

/// The conjugate automorphism: ζ ↦ ζ^{q−1} — the coefficients walk to
/// ζ^{(q−k) mod q}, re-reduced through Φ_q.
fn conj<const Q: usize>(e: &Cyclo<Q>, q: usize) -> Cyclo<Q> {
    let mut acc = vec![Frac::ZERO; q.max(MAX_PHI) + 1];
    for (k, c) in e.coeffs.iter().enumerate() {
        if c.is_zero() {
            continue;
        }
        let kk = (q - k) % q;
        acc[kk] = acc[kk].plus(*c);
    }
    // the reduction: x^φ ≡ −(Φ_q − x^φ) — Φ_q's own coefficients
    let phi_poly: Vec<Frac> = maph::search::cyclo::cyclotomic_poly(q)
        .into_iter()
        .map(|c| Frac::new(c.into(), 1))
        .collect();
    let phi = maph::search::cyclo::euler_phi(q);
    let mut m = acc.len() - 1;
    while m >= phi {
        let lead = acc[m];
        if !lead.is_zero() {
            for i in 0..phi {
                acc[m - phi + i] = acc[m - phi + i].minus(lead.times(phi_poly[i]));
            }
            acc[m] = Frac::ZERO;
        }
        if m == 0 {
            break;
        }
        m -= 1;
    }
    let mut out = [Frac::ZERO; MAX_PHI];
    out[..phi].copy_from_slice(&acc[..phi]);
    Cyclo { coeffs: out }
}

/// The separable 4D transform over Q(ζ_Q), parameterized by the b-root: the
/// forward rides ζ, the inverse rides ζ^{−1} = ζ^{Q−1}. The a-axes ride −1
/// always (the 2-point transform is self-inverse).
fn transform4d<const Q: usize>(f: &[Cyclo<Q>], q: usize, zeta: Cyclo<Q>) -> Vec<Cyclo<Q>> {
    let n = 4 * q * q;
    // the index helpers: v = (a0 + 2*a1)*q*q + b0 + q*b1
    let at = |a0: usize, a1: usize, b0: usize, b1: usize| -> usize {
        (a0 + 2 * a1) * q * q + b0 + q * b1
    };
    let minus_one = Cyclo::<Q>::from_frac(Frac::new(-1, 1));
    // pass 1: the b0 axis (size q, root ζ)
    let mut p1 = vec![Cyclo::<Q>::ZERO; n];
    for a0 in 0..2 {
        for a1 in 0..2 {
            for b1 in 0..q {
                for k0 in 0..q {
                    let mut s = Cyclo::<Q>::ZERO;
                    for b0 in 0..q {
                        s = s.plus(f[at(a0, a1, b0, b1)].times(pow(zeta, ((b0 * k0) % q) as u32)));
                    }
                    p1[at(a0, a1, k0, b1)] = s;
                }
            }
        }
    }
    // pass 2: the b1 axis
    let mut p2 = vec![Cyclo::<Q>::ZERO; n];
    for a0 in 0..2 {
        for a1 in 0..2 {
            for k0 in 0..q {
                for k1 in 0..q {
                    let mut s = Cyclo::<Q>::ZERO;
                    for b1 in 0..q {
                        s = s.plus(p1[at(a0, a1, k0, b1)].times(pow(zeta, ((b1 * k1) % q) as u32)));
                    }
                    p2[at(a0, a1, k0, k1)] = s;
                }
            }
        }
    }
    // passes 3+4: the a axes (size 2, root −1)
    let mut p3 = vec![Cyclo::<Q>::ZERO; n];
    for a1 in 0..2 {
        for k0 in 0..q {
            for k1 in 0..q {
                for h0 in 0..2 {
                    let mut s = Cyclo::<Q>::ZERO;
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
    let mut out = vec![Cyclo::<Q>::ZERO; n];
    for h0 in 0..2 {
        for k0 in 0..q {
            for k1 in 0..q {
                for h1 in 0..2 {
                    let mut s = Cyclo::<Q>::ZERO;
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

fn run_scenario<const Q: usize>() {
    let path = format!("/Users/packy/haskell-playground/scratch/ckpt_test_222{Q}.masks");
    let alt = format!("/Users/packy/haskell-playground/scratch/bell_222{Q}_recheck.masks");
    if !std::path::Path::new(&path).exists() && !std::path::Path::new(&alt).exists() {
        eprintln!("skipped (2,2,2,{Q}): no banked checkpoint on this machine");
        return;
    }
    let (scenario, rays) = if std::path::Path::new(&path).exists() {
        parse_checkpoint(&path)
    } else {
        parse_checkpoint(&alt)
    };
    assert_eq!(scenario, vec![2, 2, 2, Q], "the header is the authority");
    let rows = Rows::of_scenario(2, 2, 2, Q).expect("the scenario certifies");
    let n = 4 * Q * Q;
    eprintln!("=== (2,2,2,{Q}): the exact lit sets over Q(zeta_{Q}) ===");
    for (ci, ray) in rays.iter().enumerate() {
        // the exact vertex-value function, as constants of Q(ζ_Q)
        let f: Vec<Cyclo<Q>> = (0..n)
            .map(|v| {
                let s = dot_int(ray, rows.row(v));
                Cyclo::<Q>::from_frac(Frac::new(s as i128, 1))
            })
            .collect();
        let fwd = transform4d(&f, Q, Cyclo::<Q>::root());
        // the root check rides the same ring: ζ_Q at n = Q passes both laws
        assert!(check_root(Q, Cyclo::<Q>::root()).is_ok());
        // the exact lit check: F·conj(F) ≠ 0 — no threshold
        let mut exact_lit: Vec<usize> = Vec::new();
        for (m, e) in fwd.iter().enumerate() {
            let energy = e.times(conj(e, Q));
            if !energy.is_zero() {
                exact_lit.push(m);
            }
        }
        let tight = (0..rows.count())
            .filter(|&v| dot_int(ray, rows.row(v)) == 0)
            .count();
        eprintln!(
            "class {ci} (m {tight}): {} modes lit exactly: {:?}",
            exact_lit.len(),
            exact_lit
        );
        // the round-trip receipt: the 4D inverse (the b-axes ride ζ^{−1}, the
        // a-axes self-inverse) composed with the forward = n·f, exact
        let back = transform4d(&fwd, Q, pow(Cyclo::<Q>::root(), (Q - 1) as u32));
        let nf = Cyclo::<Q>::from_frac(Frac::new(n as i128, 1));
        for (i, b) in back.iter().enumerate() {
            assert_eq!(*b, f[i].times(nf), "the exact round-trip at {i}");
        }
    }
}

#[test]
fn the_tower_fingerprints_are_exact() {
    run_scenario::<3>();
    run_scenario::<4>();
    run_scenario::<8>();
}
