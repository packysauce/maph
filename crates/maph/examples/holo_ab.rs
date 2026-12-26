//! The hologram's A/B: one scenario's DD with the holo On vs Off —
//! wall clock, mask counts, and the cull share. Usage:
//!   holo_ab [sa oa sb ob]   (default 2 2 2 8 — the first width where
//!   the holo can matter: m_base = 256, eight words)
use maph::number::frac::Frac;
use maph::search::gale_dd::{HoloPolicy, gale_dual_dd_with_holo};

fn run(sa: usize, oa: usize, sb: usize, ob: usize, holo: HoloPolicy) -> (f64, usize) {
    let vertices = maph::search::facets::behaviours(sa, oa, sb, ob);
    let (coords, _) = maph::search::facets::affine_coordinates(&vertices);
    let mut hom_rows: Vec<Vec<Frac>> = coords
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let eqs = maph::search::gale_dd::gale_constraints(&hom_rows);
    let m = hom_rows.len();
    hom_rows.clear();
    let r = gale_dual_dd_with_holo(m, &eqs, 2_000_000, false, holo).expect("the DD ran");
    (r.elapsed_s, r.masks.len())
}

fn main() {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let (sa, oa, sb, ob) = match args.as_slice() {
        [a, b, c, d] => (*a, *b, *c, *d),
        _ => (2, 2, 2, 8),
    };
    println!("the A/B at ({sa},{oa},{sb},{ob}):");
    let _ = run(sa, oa, sb, ob, HoloPolicy::Off); // warm the caches
    let (on_t, on_masks) = run(sa, oa, sb, ob, HoloPolicy::Auto);
    let (off_t, off_masks) = run(sa, oa, sb, ob, HoloPolicy::Off);
    println!("holo ON : {:9.2}s  masks {}", on_t, on_masks);
    println!("holo OFF: {:9.2}s  masks {}", off_t, off_masks);
    println!(
        "the hologram's wall-clock share: {:+.1}%",
        100.0 * (off_t - on_t) / off_t
    );
}
