//! The class catalogue builder — the tower's periodic table, end to end in
//! Rust, no python anywhere.
//!
//! The pipeline: the banked walk checkpoints → the exact integer rays
//! (`facet_ray`) → the exact 4D transform over Q(ζ_q) (`search::cyclo`) →
//! the energies as conjugation-fixed ring elements (rational below q = 8;
//! a + b√2 at q = 8) → the exact lit sets (F·conj(F) ≠ 0, no threshold) →
//! the UPGMA tree (the f64 projection documented as the rendering metric)
//! → `catalogue.json` written, and the HTML's `const DATA` block refreshed
//! in place.
//!
//! Run: cargo run -p maph --all-features --example class_catalogue

use maph::number::Frac;
use maph::number::ring::Ring;
use maph::search::cyclo::{Cyclo, MAX_PHI, cyclotomic_poly, euler_phi};
use maph::search::fourier_ring::{check_root, dft_raw, pow};
use maph::search::integer_rows::dot_int;
use maph::search::periodic::families;
use maph::search::pivot_isa::{Face, Rows};

// ---------------------------------------------------------------- the tower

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

// ------------------------------------------------- the exact 4D transform

fn conj<const Q: usize>(e: &Cyclo<Q>, q: usize) -> Cyclo<Q> {
    let mut acc = vec![Frac::ZERO; q + 1];
    for (k, c) in e.coeffs.iter().enumerate() {
        if c.is_zero() {
            continue;
        }
        let kk = (q - k) % q;
        acc[kk] = acc[kk].plus(*c);
    }
    let phi_poly: Vec<Frac> = cyclotomic_poly(q)
        .into_iter()
        .map(|c| Frac::new(c.into(), 1))
        .collect();
    let phi = euler_phi(q);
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

fn transform4d<const Q: usize>(f: &[Cyclo<Q>], q: usize, zeta: Cyclo<Q>) -> Vec<Cyclo<Q>> {
    let n = 4 * q * q;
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
    // passes 3+4: the a axes (size 2, root −1, self-inverse)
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

// --------------------------------------------- the energies, exactly

/// The conjugation-fixed energy F·conj(F) as an exact pair (e₀, e₁): the
/// value in the real subfield — plain Q below q = 8 (e₁ = 0), a + b√2 at
/// q = 8 (ζ − ζ³ = √2). The e₂ = 0 and e₃ = −e₁ invariants are asserted:
/// the energy is verified to live in the real subfield, by execution.
fn exact_energy<const Q: usize>(f: &Cyclo<Q>, q: usize) -> (Frac, Frac) {
    let energy = f.times(conj(f, q));
    let e: Vec<Frac> = energy.coeffs.to_vec();
    match q {
        8 => {
            assert!(
                e[2].is_zero(),
                "the ζ²-pair vanishes: the energy is real-subfield"
            );
            assert!(e[3] == e[1].neg(), "the conjugate-skew pairing: e₃ = −e₁");
            (e[0], e[1])
        }
        _ => {
            for c in e.iter().skip(1) {
                assert!(c.is_zero(), "below q = 8 the real subfield is Q");
            }
            (e[0], Frac::ZERO)
        }
    }
}

// ------------------------------------------------------- the UPGMA tree

fn upgma(specs: &[(Vec<f64>, String)]) -> String {
    // the average linkage over the cosine distance of the f64 projections —
    // the rendering metric; the data itself stays exact in the bundle
    let n = specs.len();
    let norms: Vec<f64> = specs
        .iter()
        .map(|(v, _)| v.iter().map(|x| x * x).sum::<f64>().sqrt())
        .collect();
    let dist = |i: usize, j: usize| -> f64 {
        let dot: f64 = specs[i].0.iter().zip(&specs[j].0).map(|(a, b)| a * b).sum();
        1.0 - dot / (norms[i] * norms[j])
    };
    let mut clusters: Vec<(Vec<usize>, String)> =
        (0..n).map(|i| (vec![i], specs[i].1.clone())).collect();
    // the member-level cosine matrix, never mutated: the average linkage is
    // the mean over the cross member distances, taken fresh each merge —
    // no index bookkeeping to get wrong
    let d_full: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| if i == j { 0.0 } else { dist(i, j) })
                .collect()
        })
        .collect();
    let pair_d = |a: &[usize], b: &[usize]| -> f64 {
        let mut s = 0.0f64;
        let mut cnt = 0usize;
        for &x in a {
            for &y in b {
                s += d_full[x][y];
                cnt += 1;
            }
        }
        s / cnt as f64
    };
    while clusters.len() > 1 {
        // the closest pair
        let (bi, bj) = {
            let mut best = (0usize, 1usize);
            let mut bd = f64::INFINITY;
            for i in 0..clusters.len() {
                for j in i + 1..clusters.len() {
                    let d = pair_d(&clusters[i].0, &clusters[j].0);
                    if d < bd {
                        bd = d;
                        best = (i, j);
                    }
                }
            }
            best
        };
        let (ia, ib) = (clusters[bi].0.clone(), clusters[bj].0.clone());
        let name = format!("({},{})", clusters[bi].1, clusters[bj].1);
        // merge: remove j, replace i with the union of the member sets
        clusters.remove(bj);
        let merged = (ia.iter().chain(&ib).copied().collect(), name);
        clusters[bi] = merged;
    }
    clusters[0].1.clone()
}

// ------------------------------------------------------------- the build

fn build_scenario<const Q: usize>(out: &mut Vec<String>) -> serde_json::Value {
    let rows = Rows::of_scenario(2, 2, 2, Q).expect("the scenario certifies");
    // q = 2 has no banked checkpoint: the two classes are walked live and
    // their rays computed exactly; the wider rungs read the banked files
    let (rays, _scenario) = if Q == 2 {
        let report = maph::search::gale_dd::walk_classes(
            2,
            2,
            2,
            2,
            1_000,
            maph::search::gale_dd::HoloPolicy::Auto,
            None,
        )
        .expect("the q=2 walk");
        let mut rays = Vec::new();
        for mk in &report.masks {
            let face = Face::certify(&rows, verts_of(mk)).expect("the class certifies");
            let (ray, _) = rows.facet_ray(face.verts()).expect("the ray computes");
            rays.push(ray);
        }
        (rays, vec![2, 2, 2, 2])
    } else {
        let path = format!("/Users/packy/haskell-playground/scratch/ckpt_test_222{Q}.masks");
        let alt = format!("/Users/packy/haskell-playground/scratch/bell_222{Q}_recheck.masks");
        let (scenario, rays) = if std::path::Path::new(&path).exists() {
            parse_checkpoint(&path)
        } else {
            parse_checkpoint(&alt)
        };
        assert_eq!(scenario, vec![2, 2, 2, Q], "the header is the authority");
        (rays, scenario)
    };
    let n = 4 * Q * Q;
    assert!(
        check_root(Q, Cyclo::<Q>::root()).is_ok(),
        "the root's two laws"
    );
    let zeta = Cyclo::<Q>::root();
    let mut cards = Vec::new();
    let mut specs_f64: Vec<(Vec<f64>, String)> = Vec::new();
    let mut all_modes: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    for (ci, ray) in rays.iter().enumerate() {
        let f: Vec<Cyclo<Q>> = (0..n)
            .map(|v| {
                let s = dot_int(ray, rows.row(v));
                Cyclo::<Q>::from_frac(Frac::new(s as i128, 1))
            })
            .collect();
        let tight = (0..rows.count())
            .filter(|&v| dot_int(ray, rows.row(v)) == 0)
            .count();
        let fwd = transform4d(&f, Q, zeta);
        let mut lit = 0usize;
        let mut spec = vec![0.0f64; n];
        let mut exact_pairs: Vec<(String, String)> = Vec::new();
        let mut top: Vec<(f64, usize)> = Vec::new();
        for (m, e) in fwd.iter().enumerate() {
            let (e0, e1) = exact_energy(e, Q);
            if e0.is_zero() && e1.is_zero() {
                continue;
            }
            lit += 1;
            all_modes.insert(m);
            let v = e0.numerator() as f64 / e0.denominator() as f64
                + (e1.numerator() as f64 / e1.denominator() as f64) * std::f64::consts::SQRT_2;
            spec[m] = v;
            top.push((v, m));
            exact_pairs.push((
                format!("{}/{}", e0.numerator(), e0.denominator()),
                format!("{}/{}", e1.numerator(), e1.denominator()),
            ));
        }
        top.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let _ = &top;
        cards.push(serde_json::json!({
            "id": ci, "m": tight, "lit": lit,
            "spec": spec.iter().map(|x| (x * 10000.0).round() / 10000.0).collect::<Vec<_>>(),
            "top": top.iter().take(4).map(|(_, m)| *m).collect::<Vec<_>>(),
            "exact": exact_pairs,
        }));
        specs_f64.push((spec.clone(), format!("c{ci}")));
    }
    let tree = upgma(&specs_f64);
    let degenerate: Vec<(usize, usize)> = (0..cards.len())
        .flat_map(|a| (a + 1..cards.len()).map(move |b| (a, b)))
        .filter(|&(a, b)| {
            let sa: Vec<bool> = cards[a]["spec"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_f64().unwrap() > 1e-9)
                .collect();
            let sb: Vec<bool> = cards[b]["spec"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_f64().unwrap() > 1e-9)
                .collect();
            sa == sb
        })
        .map(|(a, b)| {
            (
                cards[a]["id"].as_i64().unwrap() as usize,
                cards[b]["id"].as_i64().unwrap() as usize,
            )
        })
        .collect();
    out.push(format!("q{Q}"));
    serde_json::json!({
        "q": Q, "n": n, "legal": maph::search::periodic::legal_modes(Q),
        "predicted": families(Q), "classes": cards.len(),
        "litunion": all_modes.len(), "degenerate": degenerate, "tree": tree,
        "cards": cards,
    })
}

fn main() {
    let mut scenarios = Vec::new();
    scenarios.push(build_scenario::<2>(&mut Vec::new()));
    scenarios.push(build_scenario::<3>(&mut Vec::new()));
    scenarios.push(build_scenario::<4>(&mut Vec::new()));
    scenarios.push(build_scenario::<8>(&mut Vec::new()));
    let bundle = serde_json::to_string(&serde_json::json!({ "scenarios": scenarios }))
        .expect("the bundle serialises");
    let json_path = "/Users/packy/haskell-playground/visual/catalogue.json";
    std::fs::write(json_path, &bundle).expect("the bundle writes");
    // the HTML refresh: the const DATA block replaced in place
    let html_path = "/Users/packy/haskell-playground/visual/bell-class-catalogue.html";
    let html = std::fs::read_to_string(html_path).expect("the catalogue page reads");
    let marker = "const DATA = ";
    let start = html.find(marker).expect("the DATA marker") + marker.len();
    let end = html[start..].find(";\n").expect("the DATA terminator") + start + 1;
    let fresh = format!("{}{}{}", &html[..start], bundle, &html[end..]);
    std::fs::write(html_path, fresh).expect("the page writes");
    println!(
        "the catalogue rebuilt: the bundle {} bytes, the page refreshed",
        bundle.len()
    );
}
