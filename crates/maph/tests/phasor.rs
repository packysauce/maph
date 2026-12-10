//! The oracle: the table against `f64`.
//!
//! A bound is a claim about arithmetic, and arithmetic can be wrong in a way a bound cannot see — a
//! sign, a factor, a shift. So every row is checked against the same point computed in `f64`, and the
//! assertion is not "close": it is **inside the bound the table carries for that row**. If the true
//! error exceeds the bound, the bound is the bug.
//!
//! This is the pattern the zeta pages already use — every bake against the alternating series — moved
//! from a texel to a table row.

use maph::fix::Fix;
use maph::phasor::{FRAC, QUARTER, TABLE_64, Table, rotations};

/// `2^-FRAC`, exactly: the power of two divides exactly in `f64`.
fn unit() -> f64 {
    1.0 / (1u64 << FRAC) as f64
}

fn zero_bound() -> Fix<FRAC> {
    Fix::from_bits(0)
}

#[test]
fn every_row_is_inside_its_bound() {
    let table = TABLE_64;
    for n in 1..=64u64 {
        let at = n as usize - 1;
        let theta = -0.25 * (n as f64).ln();
        let (sin, cos) = theta.sin_cos();
        let re = table.re[at].to_f64();
        let im = table.im[at].to_f64();
        let error = ((re - cos).powi(2) + (im - sin).powi(2)).sqrt();
        let allowed = table.error[at].to_f64();
        assert!(
            error <= allowed,
            "row {n}: off by {error:e}, bound {allowed:e}, point ({re}, {im})"
        );
    }
}

#[test]
fn the_table_bound_is_the_worst_row() {
    let table = TABLE_64;
    let worst = table
        .error
        .iter()
        .map(|error| error.bits())
        .max()
        .expect("sixty-four rows");
    assert_eq!(table.bound.bits(), worst);
}

#[test]
fn the_whole_numbers_factor_the_primes() {
    // A composite row is the product of its factors, so its direction must agree with the product of
    // its factors' rows to within the two bounds. This is Euler's product, checked on the table.
    let table = TABLE_64;
    for n in 4..=64u64 {
        let factor = smallest_factor(n);
        if factor == n {
            continue;
        }
        let left = factor as usize - 1;
        let right = (n / factor) as usize - 1;
        let at = n as usize - 1;

        // the product in i128, exactly, then down to a float: a f64 product of two 2^30-scale
        // integers is 1e18 and has already lost the bits this assertion is about
        let (al, bl) = (table.re[left].bits() as i128, table.im[left].bits() as i128);
        let (ar, br) = (
            table.re[right].bits() as i128,
            table.im[right].bits() as i128,
        );
        let product_re = ((al * ar - bl * br) >> FRAC) as f64 * unit();
        let product_im = ((al * br + bl * ar) >> FRAC) as f64 * unit();
        let error = ((product_re - table.re[at].to_f64()).powi(2)
            + (product_im - table.im[at].to_f64()).powi(2))
        .sqrt();
        let allowed = table.error[left].to_f64() + table.error[right].to_f64();
        assert!(
            error <= allowed,
            "row {n}: the product and the row disagree"
        );
    }
}

#[test]
fn the_rows_are_on_the_circle() {
    let table = TABLE_64;
    for n in 1..=64u64 {
        let at = n as usize - 1;
        let re = table.re[at].to_f64();
        let im = table.im[at].to_f64();
        let modulus = (re * re + im * im).sqrt();
        assert!(
            (modulus - 1.0).abs() <= 2.0 * table.error[at].to_f64(),
            "row {n}: modulus {modulus}"
        );
    }
}

#[test]
fn a_table_is_a_value_not_a_program() {
    // Two constructions of the same table agree bit for bit: nothing here reads a clock or a float.
    let one: Table<64> = rotations::<64>(QUARTER, zero_bound());
    let two: Table<64> = rotations::<64>(QUARTER, zero_bound());
    for at in 0..64 {
        assert_eq!(one.re[at].bits(), two.re[at].bits());
        assert_eq!(one.im[at].bits(), two.im[at].bits());
        assert_eq!(one.error[at].bits(), two.error[at].bits());
    }
    assert_eq!(one.bound.bits(), two.bound.bits());
}

fn smallest_factor(n: u64) -> u64 {
    let mut p = 2u64;
    while p * p <= n {
        if n.is_multiple_of(p) {
            return p;
        }
        p += 1;
    }
    n
}
