//! The FFFT's honest role, measured: the 2-phase sign-machine as the
//! cheap pre-filter in front of the exact transform4d. The inputs are
//! real integers (the phase alphabet is a coin-flip by construction —
//! the 23-for-23 was never reachable); the output's phase needs the
//! magnitudes. So the phase-only machine's value = how well its
//! candidate positions recall the certified lit modes, at the
//! index-add cost. The pipeline: the FFFT screens, the exact
//! transform refines.
use maph::number::frac::Frac;
use maph::search::cyclo::{Cyclo, transform4d};
use maph::search::facets::behaviours;
use maph::search::gale_dd::parse_checkpoint_file;

const ORDER: i64 = 48;

fn main() {
    let (_s, rays, _m) = parse_checkpoint_file(std::path::Path::new(
        "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks",
    ))
    .expect("the checkpoint");
    let verts = behaviours(2, 4, 2, 4);
    let n = 4 * 4 * 4;
    println!("== the FFFT as the pre-filter: the precision/recall over the 34 states ==");
    let mut total_recall_hits = 0usize;
    let mut total_exact = 0usize;
    let mut total_candidates = 0usize;
    for (ci, ray) in rays.iter().enumerate() {
        // the exact reference: the certified lit modes
        let mut fs: Vec<Cyclo<4>> = Vec::with_capacity(n);
        for vert in &verts {
            let mut acc = 0i128;
            for (r, x) in ray.iter().zip(vert.iter()) {
                acc += r * (*x as i128);
            }
            fs.push(Cyclo::<4>::from_frac(Frac::new(acc, 1)));
        }
        let fwd = transform4d(&fs, Cyclo::<4>::root());
        let mut exact: std::collections::BTreeSet<usize> = Default::default();
        for (mi, e) in fwd.iter().enumerate() {
            let c = &e.coeffs;
            if c.iter().any(|x| x.numerator() != 0) {
                exact.insert(mi);
            }
        }
        // the sign-machine: the phase accumulation, the candidates =
        // the modes whose accumulated index is nonzero
        let mut candidates: std::collections::BTreeSet<usize> = Default::default();
        for k in 0..n {
            let kk = k as i64;
            let k0 = kk / 16;
            let k1 = (kk / 8) % 2;
            let kk0 = (kk / 4) % 2;
            let kk1 = kk % 4;
            let mut acc = 0i64;
            for (j, vert) in verts.iter().enumerate() {
                let mut val = 0i128;
                for (r, x) in ray.iter().zip(vert.iter()) {
                    val += r * (*x as i128);
                }
                let sign: i64 = if val >= 0 { 1 } else { -1 };
                let a0 = j / 16;
                let a1 = (j / 8) % 2;
                let b0 = (j / 4) % 2;
                let b1 = j % 4;
                let tw = ((a0 as i64 * k0 + a1 as i64 * k1 + b0 as i64 * kk0 + b1 as i64 * kk1)
                    * (ORDER / 4))
                    % ORDER;
                acc = (acc + sign * tw).rem_euclid(ORDER);
            }
            if acc != 0 {
                candidates.insert(k);
            }
        }
        let hits = exact.intersection(&candidates).count();
        total_recall_hits += hits;
        total_exact += exact.len();
        total_candidates += candidates.len();
        if ci < 6 {
            println!(
                "  c{}: exact {} / the FFFT's candidates {} / hits {} (the recall {:.0}%)",
                ci,
                exact.len(),
                candidates.len(),
                hits,
                100.0 * hits as f64 / exact.len().max(1) as f64
            );
        }
    }
    println!(
        "  === over the 34 states: the recall {:.1}% ({} of {}), the precision {:.1}% ({} of {} candidates)",
        100.0 * total_recall_hits as f64 / total_exact as f64,
        total_recall_hits,
        total_exact,
        100.0 * total_recall_hits as f64 / total_candidates as f64,
        total_recall_hits,
        total_candidates
    );
    println!("  the pipeline's honest verdict: the sign-machine screens at the");
    println!("  index-add cost; the exact transform refines the survivors.");
}
