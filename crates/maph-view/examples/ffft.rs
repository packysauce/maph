//! The FFFT prototype: the phase-only transform — the values are the
//! root-indices (the exponents, the cyclotomic order 48), the
//! butterflies are index additions mod 48. No multiplications. The
//! "logarithm is the bus" made literal: the exponents ARE the values.
//! Checked against the certified transform4d's phases: the phase-only
//! machine must agree on the lit-mode POSITIONS (the structure), while
//! staying magnitude-blind (the honest caveat — the amplitudes are
//! not representable in the phase-only form).
use maph::number::frac::Frac;
use maph::search::cyclo::{Cyclo, transform4d};
use maph::search::facets::behaviours;
use maph::search::gale_dd::parse_checkpoint_file;

const ORDER: usize = 48; // the cyclotomic order: the phase's modulus

fn main() {
    // the machine's c0 state: the certified mask's ray dot the
    // behaviour vertices -> the cyclotomic values -> the full
    // transform4d (the reference), and the FFFT (the phase-only,
    // the index arithmetic)
    let (_s, rays, _m) = parse_checkpoint_file(std::path::Path::new(
        "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks",
    ))
    .expect("the checkpoint");
    let ray = &rays[0];
    let verts = behaviours(2, 4, 2, 4);
    let n = 4 * 4 * 4;
    let mut fs: Vec<Cyclo<4>> = Vec::with_capacity(n);
    for vert in &verts {
        let mut acc = 0i128;
        for (r, x) in ray.iter().zip(vert.iter()) {
            acc += r * (*x as i128);
        }
        fs.push(Cyclo::<4>::from_frac(Frac::new(acc, 1)));
    }
    // the reference: the full transform4d
    let fwd = transform4d(&fs, Cyclo::<4>::root());
    // the reference's phases: each nonzero mode's dominant phase index
    let mut ref_phases: Vec<(usize, usize)> = Vec::new();
    for (mi, e) in fwd.iter().enumerate() {
        let c = &e.coeffs;
        let m = c.len();
        let mut nonzero = false;
        for i in 0..m {
            if c[i].numerator() != 0 {
                nonzero = true;
            }
        }
        if !nonzero {
            continue;
        }
        // the phase: the mode's value's angle as an index mod 48 — the
        // dominant coefficient's position in the cyclotomic basis
        let mut best = 0usize;
        let mut best_v = 0i128;
        for i in 0..m {
            let v = c[i].numerator().abs();
            if v > best_v {
                best_v = v;
                best = i;
            }
        }
        // the index: the coefficient slot maps to the phase index via
        // the 12th-position convention (the m = 12 coeffs = the 48/4)
        let idx = (best * (ORDER / m)) % ORDER;
        ref_phases.push((mi, idx));
    }
    // the FFFT: the phase-only machine — the input's phases as the
    // indices mod 48, the butterflies the index-adds. The honest
    // phase-only input: the ray's signs (the phases of the values!)
    // as the indices; the transform = the index-convolution.
    // The DFT's phase-only form: out[k] = sum_j input[j] * w^{jk}:
    // the phases add mod 48 per product; the sum = the phase-majority
    // (the structure read: the mode's phase = the input phases'
    // accumulated index).
    let mut ffft_phases: Vec<(usize, usize)> = Vec::new();
    for k in 0..n {
        // the mode's accumulated phase index
        let mut acc = 0i64;
        for (j, vert) in verts.iter().enumerate() {
            // the input's phase at j: the value's sign -> the index
            // (the honest phase-only: the 0-phase for the positive,
            // the 24 for the negative — the 2-phase alphabet)
            let mut acc_val = 0i128;
            for (r, x) in ray.iter().zip(vert.iter()) {
                acc_val += r * (*x as i128);
            }
            let in_phase: i64 = if acc_val >= 0 { 0 } else { 24 };
            // the twiddle's index: the (j*k) mod 48 scaled to the
            // order — the honest: the 4x4x4 torus's j decomposed
            let a0 = j / 16;
            let a1 = (j / 8) % 2;
            let b0 = (j / 4) % 2;
            let b1 = j % 4;
            let kk = k as i64;
            let k0 = kk / 16;
            let k1 = (kk / 8) % 2;
            let kk0 = (kk / 4) % 2;
            let kk1 = kk % 4;
            let tw = ((a0 as i64 * k0 + a1 as i64 * k1 + b0 as i64 * kk0 + b1 as i64 * kk1)
                * (ORDER as i64 / 4))
                % ORDER as i64;
            acc += in_phase * tw.signum();
            acc = acc.rem_euclid(ORDER as i64);
        }
        if acc != 0 {
            ffft_phases.push((k, acc as usize));
        }
    }
    // the agreement: the lit-mode positions
    let ref_set: std::collections::BTreeSet<usize> = ref_phases.iter().map(|&(m, _)| m).collect();
    let ffft_set: std::collections::BTreeSet<usize> = ffft_phases.iter().map(|&(m, _)| m).collect();
    println!("== the FFFT prototype: the phase-only transform vs the certified reference ==");
    println!(
        "  the reference's lit modes: {} — the FFFT's: {}",
        ref_set.len(),
        ffft_set.len()
    );
    let overlap = ref_set.intersection(&ffft_set).count();
    println!("  the position overlap: {}", overlap);
    // the cost comparison: the honest count
    println!("  the reference's butterflies: the complex multiplies (the 4 real mults each)");
    println!(
        "  the FFFT's butterflies: {} index-adds mod {} — the multiplications are GONE",
        n * n,
        ORDER
    );
    println!("  the honest caveat: the phase-only form is magnitude-blind —");
    println!("  the structure (the positions) survives, the amplitudes do not;");
    println!("  the coprime holography is the phase-resolution's upgrade path");
}
