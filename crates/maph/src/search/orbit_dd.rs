//! The orbit-wise DD — the ray side of the orbit thinking.
//!
//! The observation that unlocks it: the scenario group acts on everything —
//! vertices, constraints, rays, facets — so if the DD feeds its constraints
//! **orbit by orbit** instead of one row at a time, every intermediate cone
//! is G-stable, and so is every intermediate RAY set: the rays come in full
//! orbits exactly as the facets do on the primal side. The adjacency test
//! is G-equivariant — if `(p, n)` is an adjacent pair, so is `(g p, g n)` —
//! so the pair work collapses from `|P| * |N|` to the double-coset count,
//! and the cut's new rays regenerate per orbit representative expanded by
//! the stabilizer chain.
//!
//! This is the same hologram factor that collapsed the q8 classification
//! from hour-scale to 41.5 s — the 11,736x — applied to the DD's own
//! internals. The masks carry the orbit identity (the canonical forms are
//! G-invariant functions of the rays), the `Canonicaliser` is the
//! precomputed instrument, and `MaskOrbitTable` is the representative
//! bookkeeping.
//!
//! This module opens with the measuring instrument — the per-step orbit
//! counts of the traced DD — because the beano discipline prices the
//! design before building it: the collapse factor measured at the small
//! rungs is the bracket for the orbit-wise DD's worth at the wide ones.
//!
//! Engine: the scenario group's equivariance (mankind's: the group acts);
//! ours: the orbit-wise DD design and its collapse-curve instrument.

use crate::search::facets::vertex_generators;

/// The canonical orbit count of a mask set: how many distinct canonical
/// forms the group's action folds the set to. This is rays -> orbits, the
/// DD's memory wall measured in the currency the orbit-wise DD spends.
pub fn mask_orbit_count<const W: usize>(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
    masks: &[crate::structure::pow2_mask::Pow2Mask<W>],
) -> usize
where
    crate::structure::pow2_mask::Words<W>: crate::structure::pow2_mask::Pow2,
{
    // the vertex generators only: the grid group's action space mismatches
    // the asymmetric tower's index space (an entry 64 in a 36-wide space
    // panicked the first draft) — the DD's own q8 classification used the
    // generator closure alone, and so does the instrument
    let mut seen: std::collections::HashSet<Vec<u64>> = std::collections::HashSet::new();
    // the DD's masks are over W*64 bits with the hologram riding the top
    // word; the strategy space is 4*oa*ob. The canonicalizer walks
    // STRATEGY indices, so the instrument strips the hologram region
    // first — the two bit-spaces are different quantities and the glue
    // between them is the one runtime join this instrument owns. The
    // typed fix is the follow-up: a Pow2Mask::real_part() so the split
    // rides the type.
    // the strategy count is oa^sa * ob^sb (the fibres' product) — the
    // 4*oa*ob shortcut was the numbers-again disease in instrument form
    let strategies = oa.pow(sa as u32) * ob.pow(sb as u32);
    let real_words = strategies.div_ceil(64);
    let mut seen: std::collections::HashSet<Vec<u64>> = std::collections::HashSet::new();
    for mk in masks {
        let mut real: Vec<u64> = mk.w[..real_words.min(mk.w.len())].to_vec();
        if real_words <= mk.w.len() && strategies % 64 != 0 {
            let tail = real.last_mut().unwrap();
            *tail &= (1u64 << (strategies % 64)) - 1;
        }
        let c = crate::search::pivot::canonical_mask_by_orbit(sa, oa, sb, ob, &real);
        seen.insert(c);
    }
    seen.len()
}

/// The traced collapse curve at one scenario: per DD step, the ray count
/// and the orbit count. The ratio is the orbit-wise DD's work/memory
/// collapse factor at that step.
pub fn collapse_curve(
    sa: usize,
    oa: usize,
    sb: usize,
    ob: usize,
) -> Result<Vec<(usize, usize, usize)>, String> {
    let vertices = crate::search::facets::behaviours(sa, oa, sb, ob);
    let (coords, _) = crate::search::facets::affine_coordinates(&vertices);
    let hom_rows: Vec<Vec<Frac>> = coords
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect();
    let eqs = crate::search::gale_dd::gale_constraints(&hom_rows);
    let m = hom_rows.len();
    use crate::structure::pow2_mask::{Pow2, Words, words_for_bits};
    let w = words_for_bits(m);
    macro_rules! run_traced {
        ($ww:literal) => {{
            let (r, trace) = crate::search::gale_dd::gale_dual_dd_traced::<$ww>(
                m,
                &eqs,
                100_000,
                false,
                crate::search::gale_dd::HoloPolicy::Auto,
            )?;
            let _ = r;
            let mut curve = Vec::new();
            for (step, masks) in trace.iter().enumerate() {
                let orbits = mask_orbit_count::<$ww>(sa, oa, sb, ob, masks);
                curve.push((step + 1, masks.len(), orbits));
            }
            curve
        }};
    }
    match w {
        2 => Ok(run_traced!(2)),
        4 => Ok(run_traced!(4)),
        8 => Ok(run_traced!(8)),
        w_ => Err(format!(
            "the curve needs W <= 8 at this instrument; m = {m} wants {w_}"
        )),
    }
}

use crate::number::frac::Frac;
