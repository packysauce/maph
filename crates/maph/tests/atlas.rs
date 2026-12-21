//! The mask atlas: a 4096x4096 live render of the (2,3,2,4) seed-facet mask family, one 16x16 tile per mask.
//!
//! Const generics: TILE = 16 (a mask is 256 bits at the target, 144 at (2,3,2,4)), COLS = 256 tiles per side
//! (4096 / 16), so the atlas holds COLS^2 = 65,536 tiles. The order is (mask rank over F2, popcount, words):
//! rank is the block structure, popcount the density, words the tie-break. The binary file is the same
//! batch protocol the GPU runner uses (u32 count + count x 4 u64 little-endian), read by `atlas_view.swift`.

use maph::Frac;
use maph::search::facets::{affine_coordinates, behaviours};
use maph::search::kernel::encode_masks;
use maph::search::pivot::{facet_mask_family, gift_wrap_classes};

const TILE: usize = 16;
const COLS: usize = 256;

fn rows_of(sa: usize, oa: usize, sb: usize, ob: usize) -> Vec<Vec<Frac>> {
    let vertices = behaviours(sa, oa, sb, ob);
    let (coordinates, _) = affine_coordinates(&vertices);
    coordinates
        .iter()
        .map(|x| {
            let mut r = x.clone();
            r.push(Frac::one());
            r
        })
        .collect()
}

fn tight_masks(rays: &[Vec<i128>], rows: &[Vec<Frac>]) -> Vec<Vec<u64>> {
    let words = rows.len().div_ceil(64);
    rays.iter()
        .map(|ray| {
            let y: Vec<Frac> = ray.iter().map(|x| Frac::new(*x, 1)).collect();
            let mut mask = vec![0u64; words];
            for (i, row) in rows.iter().enumerate() {
                let mut total = Frac::zero();
                for (a, b) in row.iter().zip(y.iter()) {
                    total = total.add(&a.mul(b));
                }
                if total.is_zero() {
                    mask[i / 64] |= 1u64 << (i % 64);
                }
            }
            mask
        })
        .collect()
}

/// Rank over F2 of the 16x16-bit tile read as a matrix of 16-vectors (rows are tile rows, padded with zero
/// rows when the rung has fewer than 16 columns of behaviours).
fn tile_rank(words: &[u64]) -> usize {
    let mut basis: [u32; 16] = [0; 16];
    let mut rank = 0;
    for r in 0..TILE {
        let mut row = 0u32;
        for c in 0..TILE {
            let bit = r * TILE + c;
            let w = words.get(bit / 64).copied().unwrap_or(0);
            if (w >> (bit % 64)) & 1 == 1 {
                row |= 1 << c;
            }
        }
        let mut x = row;
        while x != 0 {
            let b = 31 - x.leading_zeros() as usize;
            if basis[b] != 0 {
                x ^= basis[b];
            } else {
                basis[b] = x;
                rank += 1;
                break;
            }
        }
    }
    rank
}

fn popcount(words: &[u64]) -> u32 {
    words.iter().map(|w| w.count_ones()).sum()
}

/// The (2,3,2,4) seed-facet mask family sorted by (rank, popcount, words) into the atlas file.
#[test]
#[ignore = "writes /tmp/atlas_2324.bin; run explicitly"]
fn write_the_second_rung_atlas() {
    let rays = gift_wrap_classes(2, 3, 2, 4);
    assert_eq!(rays.len(), 9);
    let rows = rows_of(2, 3, 2, 4);
    let class_masks = tight_masks(&rays, &rows);
    let mut family = facet_mask_family(2, 3, 2, 4, &class_masks);
    println!("family masks {}", family.len());
    family.sort_by_key(|m| {
        let padded = {
            let mut v = m.clone();
            v.resize(4, 0);
            v
        };
        (
            tile_rank(&padded),
            popcount(&padded),
            [padded[0], padded[1], padded[2], padded[3]],
        )
    });
    let cap = COLS * COLS;
    let take = family.len().min(cap);
    let masks: Vec<[u64; 4]> = family[..take]
        .iter()
        .map(|m| {
            let mut v = [0u64; 4];
            for (i, w) in m.iter().enumerate().take(4) {
                v[i] = *w;
            }
            v
        })
        .collect();
    let bytes = encode_masks(&masks);
    std::fs::write("/tmp/atlas_2324.bin", &bytes).unwrap();
    println!(
        "wrote /tmp/atlas_2324.bin: {take} masks, {} bytes",
        bytes.len()
    );
}
/// The same family in its own (walk) order, unsorted, for the layout comparisons.
#[test]
#[ignore = "writes /tmp/atlas_2324_walk.bin; run explicitly"]
fn write_the_second_rung_atlas_in_family_order() {
    let rays = gift_wrap_classes(2, 3, 2, 4);
    let rows = rows_of(2, 3, 2, 4);
    let class_masks = tight_masks(&rays, &rows);
    let family = facet_mask_family(2, 3, 2, 4, &class_masks);
    let masks: Vec<[u64; 4]> = family
        .iter()
        .map(|m| {
            let mut v = [0u64; 4];
            for (i, w) in m.iter().enumerate().take(4) {
                v[i] = *w;
            }
            v
        })
        .collect();
    let bytes = encode_masks(&masks);
    std::fs::write("/tmp/atlas_2324_walk.bin", &bytes).unwrap();
    println!("wrote /tmp/atlas_2324_walk.bin: {} masks", masks.len());
}
