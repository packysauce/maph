//! Cyclic cord trait, adapters, and 16x16 scan expansion/contraction.

use maph::structure::cord::{
    ColumnMajor, Contraction, Cord, Expansion, GridCord, GridRows, RowMajor, Scan,
};
use maph::structure::pow2_mask::Pow2Mask;

#[test]
fn iterators_wrap_forward_backward_and_shift() {
    let cord = [10i32, 20, 30];
    let forward: Vec<i32> = cord.iter().collect();
    assert_eq!(forward, vec![10, 20, 30]);
    let backward: Vec<i32> = cord.iter().rev().collect();
    assert_eq!(backward, vec![30, 20, 10]);
    assert_eq!(cord.iter().len(), 3);
    assert_eq!(cord.at(-1), 30);
    assert_eq!(cord.at(3), 10);
    assert_eq!(cord.shift(1).symbol(0), 20);
    assert_eq!(cord.shift(-1).symbol(0), 30);
    assert_eq!(cord.shift(1).iter().collect::<Vec<_>>(), vec![20, 30, 10]);
}

#[test]
fn zipper_pairs_at_a_shift_and_overlap_counts_matches() {
    let left = [0i32, 1, 2, 3];
    let right = [10i32, 11, 12, 13];
    let paired: Vec<(i32, i32)> = left.zip_with(&right, 1).iter().collect();
    assert_eq!(paired, vec![(0, 11), (1, 12), (2, 13), (3, 10)]);
    assert_eq!(left.zip_with(&right, 1).iter().len(), 4);
    assert_eq!(left.overlap(&left, 0), 4);
    let noisy = [0i32, 2, 2, 3];
    assert_eq!(left.overlap(&noisy, 0), 3);
    assert_eq!(left.overlap(&noisy, 1), 0);
}

#[test]
fn a_pow2_mask_is_a_cyclic_cord() {
    let mask = Pow2Mask::<4>::from_words(&[1u64 << 5]);
    assert_eq!(Cord::len(&mask), 256);
    assert!(mask.symbol(5));
    assert!(mask.symbol(261));
    assert!(!mask.symbol(0));
    assert!(mask.at(-251));
}

fn round_trips<S>(scan: &S, grid: &S::Source) -> bool
where
    S: Scan,
    S::Source: PartialEq + core::fmt::Debug,
{
    let cord = scan.expand(grid);
    scan.contract(&cord) == *grid
}

fn sample_grid() -> GridRows {
    let mut rows = [0u16; 16];
    for (row, word) in rows.iter_mut().enumerate() {
        let mut bits = 0u16;
        for column in 0..16 {
            if (row * 5 + column * 3 + 1) % 7 < 3 {
                bits |= 1u16 << column;
            }
        }
        *word = bits;
    }
    rows
}

#[test]
fn row_and_column_scans_round_trip_and_are_different_cords() {
    let grid = sample_grid();
    assert!(round_trips(&RowMajor, &grid));
    assert!(round_trips(&ColumnMajor, &grid));
    let row: GridCord = RowMajor.expand(&grid);
    let column: GridCord = ColumnMajor.expand(&grid);
    assert_ne!(row, column);
    assert_eq!(ColumnMajor.contract(&row), {
        let mut transposed = [0u16; 16];
        for (row, word) in grid.iter().enumerate() {
            for column in 0..16 {
                if (word >> column) & 1 == 1 {
                    transposed[column] |= 1u16 << row;
                }
            }
        }
        transposed
    });
}
