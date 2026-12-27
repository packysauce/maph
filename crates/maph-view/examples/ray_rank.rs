//! The neutral-network dimension: the 34 class rays in the 49-wide
//! lift — the rank via the crate's own integer rref gives the
//! synonym space (the nullity) per Schuster's neutral-network theory:
//! the ray variants that produce the same class functional. The
//! carried session fact (the nullity-20 mask->ray underdetermination)
//! verified with this session's own instrument.
use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::integer_rows::rref_integer;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, rays, _m) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let rows_n = rays.len();
    let dim = rays.first().map(|r| r.len()).unwrap_or(0);
    println!("the {} class rays, the width {}", rows_n, dim);
    let mut nums = Vec::with_capacity(rows_n * dim);
    let mut dens = vec![1i128; rows_n];
    for r in &rays {
        nums.extend(r.iter().copied());
    }
    let mut pivots = vec![0usize; dim];
    let rank = rref_integer(&mut nums, &mut dens, rows_n, dim, &mut pivots);
    println!(
        "the rank: {}; the nullity: {} — the neutral directions per class",
        rank,
        dim - rank
    );
    println!(
        "the neutrality degree: {:.3} (the nullity / the width)",
        (dim - rank) as f64 / dim as f64
    );
}
