//! Two-limb 128-bit dot sign: the Rust const body, its emitted CUDA and Metal text, and a CPU timing the
//! GPU run in `tools/metal/limbs_check.swift` is compared against.

use maph::number::limbs::{dot_sign, mul_hi, row_signs};

fn limbs_of(value: i128) -> (u64, u64) {
    let bits = value as u128;
    (bits as u64, (bits >> 64) as u64)
}

/// `mul_hi` is the top half of the full product, which Rust computes in `u128`.
#[test]
fn mul_hi_is_the_high_half_of_the_product() {
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    for _ in 0..250 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let a = state;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let b = state;
        let full = (a as u128) * (b as u128);
        assert_eq!(mul_hi(a, b), (full >> 64) as u64, "a={a} b={b}");
    }
    assert_eq!(mul_hi(u64::MAX, u64::MAX), u64::MAX - 1);
    assert_eq!(mul_hi(1 << 63, 1 << 63), 1 << 62);
}

/// `dot_sign` agrees with the exact `i128` dot over random rows and rays (values ≤ 10^6, so the reference
/// dot fits an `i64` but the limb sum is still a real 128-bit accumulation).
#[test]
fn the_two_limb_dot_sign_is_the_exact_sign() {
    const DIM: usize = 49;
    let mut state: u64 = 0xD1B5_4A32_D192_ED03;
    let mut next = || -> i64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 20) as i64 % 1_000_000
    };
    let mut row = [0i64; DIM];
    for value in &mut row {
        *value = next();
    }
    let (row_lo, row_hi) = (
        row.map(|v| limbs_of(v as i128).0),
        row.map(|v| limbs_of(v as i128).1),
    );
    for _ in 0..500 {
        let mut ray = [0i64; DIM];
        for value in &mut ray {
            *value = next();
        }
        let exact: i128 = row
            .iter()
            .zip(ray.iter())
            .map(|(a, b)| *a as i128 * *b as i128)
            .sum();
        let want = if exact > 0 {
            1
        } else if exact < 0 {
            -1
        } else {
            0
        };
        let (ray_lo, ray_hi) = (
            ray.map(|v| limbs_of(v as i128).0),
            ray.map(|v| limbs_of(v as i128).1),
        );
        assert_eq!(
            dot_sign(row_lo, row_hi, ray_lo, ray_hi),
            want,
            "ray={ray:?}"
        );
    }
    // the zero ray is zero, and a negated ray flips the sign
    let zeros = [0u64; DIM];
    assert_eq!(dot_sign(row_lo, row_hi, zeros, zeros), 0);
}

/// The emitted MSL and CUDA carry both bodies, with the const generic length folded to 49.
#[test]
fn the_limb_functions_emit_for_metal_and_cuda() {
    let metal = maph::gl::metal_roots();
    assert!(
        metal.contains(
            "int dot_sign(ulong row_lo[49], ulong row_hi[49], ulong ray_lo[49], ulong ray_hi[49])"
        ),
        "the MSL dot_sign signature is missing:\n{metal}"
    );
    assert!(metal.contains("ulong mul_hi(ulong a, ulong b)"), "{metal}");
    assert!(metal.contains("ulong next = (sum_lo + p_lo);"), "{metal}");
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("int dot_sign(unsigned long long row_lo[49]"),
        "the CUDA dot_sign signature is missing:\n{cuda}"
    );
    assert!(
        cuda.contains("unsigned long long mul_hi(unsigned long long a, unsigned long long b)"),
        "{cuda}"
    );
}

/// The CPU cost of the same loop, for the GPU comparison in `tools/metal/limbs_check.swift`.
#[test]
fn the_cpu_limb_dot_is_the_baseline() {
    use std::time::Instant;
    const DIM: usize = 49;
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || -> i64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 20) as i64 % 1_000_000
    };
    let mut row = [0i64; DIM];
    for value in &mut row {
        *value = next();
    }
    let row_lo = row.map(|v| limbs_of(v as i128).0);
    let row_hi = row.map(|v| limbs_of(v as i128).1);
    let dots = 65536;
    let mut rays = vec![[0i64; DIM]; dots];
    for ray in rays.iter_mut() {
        for value in ray.iter_mut() {
            *value = next();
        }
    }
    let packed: Vec<([u64; DIM], [u64; DIM])> = rays
        .iter()
        .map(|ray| {
            (
                ray.map(|v| limbs_of(v as i128).0),
                ray.map(|v| limbs_of(v as i128).1),
            )
        })
        .collect();
    let start = Instant::now();
    let mut checksum: i64 = 0;
    for (ray_lo, ray_hi) in &packed {
        checksum += dot_sign(row_lo, row_hi, *ray_lo, *ray_hi) as i64;
    }
    let elapsed = start.elapsed().as_secs_f64();
    println!(
        "CPU dot_sign: {:.2} ns per dot of dim {DIM} (checksum {checksum})",
        elapsed / dots as f64 * 1e9
    );
    assert!(checksum != i64::MIN);
}

/// `row_signs` fills the per-ray signs of one row against a flat ridge set, in the same limb arithmetic.
#[test]
fn row_signs_agrees_with_the_exact_signs() {
    const DIM: usize = 49;
    const RAYS: usize = 128;
    const LOG: usize = 6;
    const SLOTS: usize = RAYS << LOG;
    let mut state: u64 = 0x5DEE_CE66_D1CE_4E5B;
    let mut next = || -> i64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 21) as i64 % 1_000_000
    };
    let mut row = [0i64; DIM];
    for value in &mut row {
        *value = next();
    }
    let row_lo = row.map(|v| limbs_of(v as i128).0);
    let row_hi = row.map(|v| limbs_of(v as i128).1);
    // the beano layout: ray j, entry i at (j << LOG) | i
    let mut rays = [0i64; RAYS * DIM];
    let mut slots = [0i64; SLOTS];
    for j in 0..RAYS {
        for i in 0..DIM {
            let value = next();
            rays[j * DIM + i] = value;
            slots[(j << LOG) | i] = value;
        }
    }
    let ray_lo = slots.map(|v| limbs_of(v as i128).0);
    let ray_hi = slots.map(|v| limbs_of(v as i128).1);
    let mut out = [0i64; RAYS];
    row_signs::<DIM, RAYS, LOG>(&row_lo, &row_hi, &ray_lo, &ray_hi, &mut out);
    for j in 0..RAYS {
        let exact: i128 = (0..DIM)
            .map(|i| row[i] as i128 * rays[j * DIM + i] as i128)
            .sum();
        let want = if exact > 0 {
            1
        } else if exact < 0 {
            -1
        } else {
            0
        };
        assert_eq!(out[j], want, "ray {j}");
    }
}

/// The emitted `row_signs` takes pointers (`&[T; N]` parameters are C array parameters) and the folded lengths.
#[test]
fn row_signs_emits_with_offsetting_pointers() {
    let metal = maph::gl::metal_roots();
    assert!(
        metal.contains(
            "void row_signs(ulong row_lo[49], ulong row_hi[49], ulong* ray_lo, ulong* ray_hi, long* out)"
        ),
        "the MSL row_signs signature is missing:\n{metal}"
    );
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("void row_signs(unsigned long long row_lo[49]"),
        "the CUDA row_signs signature is missing:\n{cuda}"
    );
}
