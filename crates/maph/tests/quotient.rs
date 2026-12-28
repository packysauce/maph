//! Outcome quotient tests: the binary classes are pullbacks, and the census splits
//! 10 + 13 + 10 + 1 by effective outcome alphabet.

use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::quotient::{
    is_pullback, outcome_partitions, pullback_mask, quat_is_binary_pullback, quotient_of_mask,
};
use std::path::Path;

/// The ten binary-everywhere classes at `(2,4,2,4)` — c2, c5, c6, c7, c16, c17, c18, c22, c23, c33 —
/// as the checkpoint's canonical fixed-point masks (four `u64` words, bit `v` = `words[v/64] >> (v%64)`).
const BINARY_CLASSES: [[u64; 4]; 10] = [
    [
        0xf000f11111111,
        0xeeeeeeeefff0fff0,
        0xeeeeeeeefff0fff0,
        0xeeeeeeeefff0fff0,
    ],
    [
        0xff00ff33333333,
        0xff00ff33333333,
        0xccccccccff00ff00,
        0xccccccccff00ff00,
    ],
    [
        0xf000f33333333,
        0xccccccccfff0fff0,
        0xccccccccfff0fff0,
        0xccccccccfff0fff0,
    ],
    [
        0xf000f000f1111,
        0xf000f000f1111,
        0xeeeeeeeeeeeefff0,
        0xeeeeeeeeeeeefff0,
    ],
    [
        0xf000f000f1111,
        0xeeeeeeeeeeeefff0,
        0xeeeeeeeeeeeefff0,
        0xeeeeeeeeeeeefff0,
    ],
    [
        0xf000f000f3333,
        0xf000f000f3333,
        0xf000f000f3333,
        0xccccccccccccfff0,
    ],
    [
        0xf000f000f1111,
        0xf000f000f1111,
        0xf000f000f1111,
        0xeeeeeeeeeeeefff0,
    ],
    [
        0xf000f11111111,
        0xf000f11111111,
        0xeeeeeeeefff0fff0,
        0xeeeeeeeefff0fff0,
    ],
    [
        0xf000f33333333,
        0xf000f33333333,
        0xccccccccfff0fff0,
        0xccccccccfff0fff0,
    ],
    [
        0xf000f000f3333,
        0xf000f000f3333,
        0xccccccccccccfff0,
        0xccccccccccccfff0,
    ],
];

const fn all_binary_pullbacks() -> bool {
    let mut i = 0usize;
    while i < BINARY_CLASSES.len() {
        if !quat_is_binary_pullback(&BINARY_CLASSES[i]) {
            return false;
        }
        i += 1;
    }
    true
}

const BINARY_PULLBACK: bool = all_binary_pullbacks();
const _: () = assert!(
    BINARY_PULLBACK,
    "every binary class must be an outcome pullback"
);

#[test]
fn the_ten_binary_classes_are_pullbacks_of_the_same_binary_slice() {
    for m in &BINARY_CLASSES {
        let slice = quotient_of_mask(m, (2, 4, 2, 4)).expect("the quotient slice is well defined");
        assert_eq!((slice.rows, slice.cols), (4, 4));
        assert_eq!(slice.effective, vec![2, 2, 2, 2]);
        assert_eq!(slice.words, vec![0xac35]);
        assert_eq!(slice.popcount(), 8);
        assert_eq!(&pullback_mask(&slice, (2, 4, 2, 4)), &m[..]);
    }
}

#[test]
fn a_mask_that_ignores_a_setting_gets_the_one_block_quotient() {
    // A mask constant on a pair of outcomes at every setting: e.g. a single half-space
    // on 4 outcomes cannot have one block per setting unless it ignores the setting; build
    // a synthetic mask that depends only on whether a1 = b1 (blocking a0 and b0).
    let mut mask = vec![0u64; 4];
    for v in 0..256usize {
        let fa = v / 16;
        let fb = v % 16;
        let (a1, b1) = (fa / 4, fb / 4);
        if a1 == b1 {
            mask[v / 64] |= 1u64 << (v % 64);
        }
    }
    let parts = outcome_partitions(&mask, (2, 4, 2, 4));
    assert_eq!(parts[0].len(), 1, "setting a0 is ignored");
    assert_eq!(parts[1].len(), 4, "setting a1 is fully resolved");
    assert_eq!(parts[2].len(), 1, "setting b0 is ignored");
    assert_eq!(parts[3].len(), 4, "setting b1 is fully resolved");
    assert!(is_pullback(&mask, (2, 4, 2, 4)));
}

#[test]
fn the_banked_quat_census_splits_by_effective_outcomes() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    if !ckpt.exists() {
        return;
    }
    let (scenario, _rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint parses");
    assert_eq!(scenario, (2, 4, 2, 4));
    assert_eq!(masks.len(), 34);
    let mut full = Vec::new();
    let mut mixed = Vec::new();
    let mut binary = Vec::new();
    let mut positivity = Vec::new();
    let mut binary_slice = None;
    let mut i2233_slice: Option<Vec<u64>> = None;
    for (ci, m) in masks.iter().enumerate() {
        let slice = quotient_of_mask(m, scenario).expect("const on every coarse cell");
        assert_eq!(&pullback_mask(&slice, scenario), m, "c{ci} pullback");
        match slice.effective.as_slice() {
            [4, 4, 4, 4] => full.push(ci),
            [2, 2, 2, 2] => {
                binary.push(ci);
                if let Some(prev) = &binary_slice {
                    assert_eq!(prev, &slice.words, "c{ci} binary slice differs");
                } else {
                    binary_slice = Some(slice.words.clone());
                }
            }
            [1, 2, 1, 2] => positivity.push(ci),
            _ => {
                mixed.push(ci);
                if [3, 11, 19, 20, 26, 28, 32].contains(&ci) {
                    if let Some(prev) = &i2233_slice {
                        assert_eq!(prev, &slice.words, "c{ci} I2233 slice differs");
                    } else {
                        i2233_slice = Some(slice.words.clone());
                    }
                }
            }
        }
    }
    assert_eq!(full, vec![8, 10, 13, 14, 21, 25, 27, 29, 30, 31]);
    assert_eq!(binary, vec![2, 5, 6, 7, 16, 17, 18, 22, 23, 33]);
    assert_eq!(positivity, vec![15]);
    assert_eq!(mixed.len(), 13);
    assert_eq!(binary_slice, Some(vec![0xac35]));
}
