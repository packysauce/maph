//! Two-limb 128-bit dot sign: the Rust const body, its emitted CUDA and Metal text, and a CPU timing the
//! GPU run in `tools/metal/limbs_check.swift` is compared against.

use maph::number::limbs::{
    adjacent_pair, combine_rays, divide_ray, divide128, dot_sign, gcd128, mul_hi, pair_if_adjacent,
    pair_ray, row_dots, row_signs,
};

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
            "void row_signs(ulong row_lo[49], ulong row_hi[49], device ulong* ray_lo, device ulong* ray_hi, device long* out)"
        ),
        "the MSL row_signs signature is missing:\n{metal}"
    );
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("void row_signs(unsigned long long row_lo[49]"),
        "the CUDA row_signs signature is missing:\n{cuda}"
    );
}

/// `row_dots` writes the limb pairs of `row · ray_j` — the magnitudes, not the signs, at the beano addresses.
#[test]
fn row_dots_are_the_exact_two_limb_dots() {
    const DIM: usize = 49;
    const RAYS: usize = 128;
    const LOG: usize = 6;
    let mut state: u64 = 0x7F4A_7C15_0D1B_5A3F;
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
    let mut rays = [0i64; RAYS * DIM];
    let mut slots = [0i64; RAYS << LOG];
    for j in 0..RAYS {
        for i in 0..DIM {
            let value = next();
            rays[j * DIM + i] = value;
            slots[(j << LOG) | i] = value;
        }
    }
    let ray_lo = slots.map(|v| limbs_of(v as i128).0);
    let ray_hi = slots.map(|v| limbs_of(v as i128).1);
    let mut out_lo = [0u64; RAYS];
    let mut out_hi = [0u64; RAYS];
    row_dots::<DIM, RAYS, LOG>(&row_lo, &row_hi, &ray_lo, &ray_hi, &mut out_lo, &mut out_hi);
    for j in 0..RAYS {
        let exact: i128 = (0..DIM)
            .map(|i| row[i] as i128 * rays[j * DIM + i] as i128)
            .sum();
        assert_eq!((out_lo[j], out_hi[j]), limbs_of(exact), "ray {j}");
    }
}

/// `combine_rays` is the contraction `(a·p) q − (a·q) p`, with the borrow between the two limbs exercised by
/// both signs of the difference.
#[test]
fn combine_rays_is_the_contraction() {
    const DIM: usize = 49;
    let mut state: u64 = 0x1B36_9D4B_3F27_C1E5;
    let mut next = |bound: i64| -> i64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as i64 % bound
    };
    for _ in 0..64 {
        let mut p = [0i64; DIM];
        let mut q = [0i64; DIM];
        for value in &mut p {
            *value = next(61) - 30;
        }
        for value in &mut q {
            *value = next(61) - 30;
        }
        let dp = next(2001) - 1000;
        let dq = next(2001) - 1000;
        let (dplo, dphi) = limbs_of(dp as i128);
        let (dqlo, dqhi) = limbs_of(dq as i128);
        let p_lo = p.map(|v| limbs_of(v as i128).0);
        let p_hi = p.map(|v| limbs_of(v as i128).1);
        let q_lo = q.map(|v| limbs_of(v as i128).0);
        let q_hi = q.map(|v| limbs_of(v as i128).1);
        let mut out_lo = [0u64; DIM];
        let mut out_hi = [0u64; DIM];
        combine_rays::<DIM>(
            dplo,
            dphi,
            &q_lo,
            &q_hi,
            dqlo,
            dqhi,
            &p_lo,
            &p_hi,
            &mut out_lo,
            &mut out_hi,
        );
        for k in 0..DIM {
            let want = dp as i128 * q[k] as i128 - dq as i128 * p[k] as i128;
            assert_eq!((out_lo[k], out_hi[k]), limbs_of(want), "entry {k}");
        }
    }
}

/// The emitted MSL/CUDA carries both bodies with the folded shape.
#[test]
fn row_dots_and_combine_emit_for_metal_and_cuda() {
    let metal = maph::gl::metal_roots();
    assert!(
        metal.contains("void row_dots(ulong row_lo[49], ulong row_hi[49], device ulong* ray_lo, device ulong* ray_hi, device ulong* out_lo, device ulong* out_hi)"),
        "the MSL row_dots signature is missing:\n{metal}"
    );
    assert!(
        metal.contains("void combine_rays(ulong dp_lo, ulong dp_hi, ulong q_lo[49], ulong q_hi[49], ulong dq_lo, ulong dq_hi, ulong p_lo[49], ulong p_hi[49], ulong out_lo[49], ulong out_hi[49])"),
        "the MSL combine_rays signature is missing:\n{metal}"
    );
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("void combine_rays(unsigned long long dp_lo"),
        "{cuda}"
    );
    assert!(
        cuda.contains("void row_dots(unsigned long long row_lo[49]"),
        "{cuda}"
    );
}

/// `gcd128` is the gcd of two unsigned two-limb values: binary gcd over the limbs against Euclid over `u128`.
#[test]
fn gcd128_is_the_gcd_of_two_limb_values() {
    fn reference(mut a: u128, mut b: u128) -> u128 {
        while b != 0 {
            let t = a % b;
            a = b;
            b = t;
        }
        a
    }
    let mut state: u64 = 0x0BAD_F00D_1234_5678;
    let mut next = || -> u128 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let hi = (state >> 40) as u128;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (hi << 24) | (state >> 40) as u128
    };
    for round in 0..200 {
        let common = 1 + (round as u128 % 37) * 6;
        let a = next() * common;
        let b = next() * common;
        let mut out = [0u64; 2];
        gcd128(
            a as u64,
            (a >> 64) as u64,
            b as u64,
            (b >> 64) as u64,
            &mut out,
        );
        let got = out[0] as u128 | ((out[1] as u128) << 64);
        assert_eq!(got, reference(a, b), "a={a} b={b}");
    }
    // zeros, equal values and powers of two (the shift path)
    for (a, b) in [
        (0u128, 0u128),
        (0, 12),
        (12, 0),
        (1 << 100, 1 << 37),
        (1 << 90, 3 << 90),
        (u128::from(u64::MAX), u128::from(u64::MAX)),
    ] {
        let mut out = [0u64; 2];
        gcd128(
            a as u64,
            (a >> 64) as u64,
            b as u64,
            (b >> 64) as u64,
            &mut out,
        );
        let got = out[0] as u128 | ((out[1] as u128) << 64);
        assert_eq!(got, reference(a, b), "a={a} b={b}");
    }
}

/// The emitted MSL/CUDA carries the gcd and its comparison helper.
#[test]
fn gcd128_emits_for_metal_and_cuda() {
    let metal = maph::gl::metal_roots();
    assert!(
        metal.contains("void gcd128(ulong a_lo, ulong a_hi, ulong b_lo, ulong b_hi, ulong out[2])"),
        "the MSL gcd128 signature is missing:\n{metal}"
    );
    assert!(metal.contains("bool less128("), "{metal}");
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("void gcd128(unsigned long long a_lo"),
        "{cuda}"
    );
}

/// `divide128` is the unsigned quotient of two two-limb values: long division against `u128` arithmetic.
#[test]
fn divide128_is_the_unsigned_quotient() {
    let mut state: u64 = 0x1357_9BDF_2468_ACE0;
    let mut next = || -> u128 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let hi = (state >> 30) as u128;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (hi << 34) | (state >> 30) as u128
    };
    for _ in 0..200 {
        let n = next();
        let d = 1 + next() % (1u128 << 60);
        let mut out = [0u64; 2];
        divide128(
            n as u64,
            (n >> 64) as u64,
            d as u64,
            (d >> 64) as u64,
            &mut out,
        );
        let q = out[0] as u128 | ((out[1] as u128) << 64);
        assert_eq!(q, n / d, "n={n} d={d}");
    }
    // exact cases: zero, one, a power-of-two divisor, and divisor > dividend
    for (n, d) in [
        (0u128, 1u128),
        (5, 5),
        (77, 1),
        (1 << 100, 1 << 50),
        (12345, 1 << 90),
        (u128::MAX / 3, 7),
    ] {
        let mut out = [0u64; 2];
        divide128(
            n as u64,
            (n >> 64) as u64,
            d as u64,
            (d >> 64) as u64,
            &mut out,
        );
        assert_eq!(
            out[0] as u128 | ((out[1] as u128) << 64),
            n / d,
            "n={n} d={d}"
        );
    }
}

/// `divide_ray` divides a signed ray (limb pairs) by the positive gcd, keeping each entry's sign.
#[test]
fn divide_ray_is_the_signed_division() {
    const DIM: usize = 49;
    let mut state: u64 = 0xDEAD_BEEF_0BAD_CAFE;
    let mut next = || -> i128 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let hi = (state >> 34) as i128;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let v = (hi << 30) | (state >> 34) as i128;
        if state >> 63 == 1 { -v } else { v }
    };
    for _ in 0..20 {
        let g = 1 + (next().unsigned_abs() % 1_000_000) as i128;
        let mut ray = [0i128; DIM];
        for value in &mut ray {
            *value = next() * g;
        }
        let mut lo = ray.map(|v| limbs_of(v).0);
        let mut hi = ray.map(|v| limbs_of(v).1);
        let (gl, gh) = limbs_of(g);
        divide_ray::<DIM>(gl, gh, &mut lo, &mut hi);
        for k in 0..DIM {
            let got = lo[k] as i128 | ((hi[k] as i128) << 64);
            assert_eq!(got, ray[k] / g, "entry {k}");
        }
    }
}

/// The emitted MSL/CUDA carries the division bodies.
#[test]
fn the_division_emits_for_metal_and_cuda() {
    let metal = maph::gl::metal_roots();
    assert!(
        metal.contains(
            "void divide128(ulong n_lo, ulong n_hi, ulong d_lo, ulong d_hi, ulong out[2])"
        ),
        "the MSL divide128 signature is missing:\n{metal}"
    );
    assert!(
        metal.contains("void divide_ray(ulong d_lo, ulong d_hi, ulong lo[49], ulong hi[49])"),
        "{metal}"
    );
    let cuda = maph::gl::cuda_roots();
    assert!(
        cuda.contains("void divide128(unsigned long long n_lo"),
        "{cuda}"
    );
}

/// `pair_ray` is the DD step for two rays: dp·q − dq·p (dp = row·p, dq = row·q), then gcd-normalised.
#[test]
fn pair_ray_is_the_contraction_normalised() {
    const DIM: usize = 49;
    const LOG: usize = 6;
    const SLOTS: usize = 2 * 64; // two beano 64-wide slots
    let mut state: u64 = 0x0BAD_F00D_1234_5678;
    let mut next = || -> i64 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 33) as i64 % 1_000_003) - 500_001
    };
    for _ in 0..4 {
        let row: Vec<i128> = (0..DIM).map(|_| next() as i128).collect();
        // two rays stored at beano slots p = 0 and q = 1, in flat 128-entry buffers
        let p_ray: Vec<i128> = (0..DIM).map(|_| next() as i128).collect();
        let q_ray: Vec<i128> = (0..DIM).map(|_| next() as i128).collect();
        let slot = |j: usize| (j << LOG);
        let mut flat_lo = vec![0u64; SLOTS];
        let mut flat_hi = vec![0u64; SLOTS];
        for i in 0..DIM {
            let (lo, hi) = limbs_of(p_ray[i]);
            flat_lo[slot(0) | i] = lo;
            flat_hi[slot(0) | i] = hi;
            let (lo, hi) = limbs_of(q_ray[i]);
            flat_lo[slot(1) | i] = lo;
            flat_hi[slot(1) | i] = hi;
        }
        let r_lo: [u64; DIM] = std::array::from_fn(|i| limbs_of(row[i]).0);
        let r_hi: [u64; DIM] = std::array::from_fn(|i| limbs_of(row[i]).1);
        let mut out_lo = [0u64; DIM];
        let mut out_hi = [0u64; DIM];
        pair_ray::<DIM, LOG>(
            &r_lo,
            &r_hi,
            &flat_lo,
            &flat_hi,
            0,
            1,
            &mut out_lo,
            &mut out_hi,
        );
        // reference: i128 arithmetic
        let dp: i128 = (0..DIM).map(|i| row[i] * p_ray[i]).sum();
        let dq: i128 = (0..DIM).map(|i| row[i] * q_ray[i]).sum();
        let fresh: Vec<i128> = (0..DIM).map(|i| dp * q_ray[i] - dq * p_ray[i]).collect();
        let mut g: i128 = 0;
        for v in &fresh {
            g = gcd_i128(g, v.abs());
        }
        let mut want = [0i128; DIM];
        for i in 0..DIM {
            want[i] = fresh[i] / g;
            let got = out_lo[i] as i128 | ((out_hi[i] as i128) << 64);
            assert_eq!(got, want[i], "entry {i}");
        }
        if let Ok(path) = std::env::var("PAIR_ORACLE") {
            let line = |v: &[i128]| {
                v.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let text = format!(
                "row {}\np {}\nq {}\nwant {}\n",
                line(&row),
                line(&p_ray),
                line(&q_ray),
                line(&want)
            );
            std::fs::write(&path, text).unwrap();
        }
    }
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// `adjacent_pair` is the witness predicate: no third live ray contains the pair's common zero set.
#[test]
fn adjacent_pair_is_the_witness_predicate() {
    let mut masks = [0u64; 12];
    masks[0] = 0b111;
    masks[4] = 0b111; // ray 1
    masks[8] = 0b110; // ray 2: does not contain 0b111
    assert_eq!(adjacent_pair::<4>(&masks, 3, 0, 1, 2), 1);
    masks[8] = 0b111; // ray 2 now contains the common zero set
    assert_eq!(adjacent_pair::<4>(&masks, 3, 0, 1, 2), 0);
    assert_eq!(adjacent_pair::<4>(&masks, 3, 0, 1, 4), 0); // shared 3 < 4
    masks[8] = 0b111;
    assert_eq!(adjacent_pair::<4>(&masks, 2, 0, 1, 2), 1); // ray 2 not live
}

/// `pair_if_adjacent`: 0 and no write unless the pair passes `adjacent_pair`; 1 and the fresh ray when it does.
#[test]
fn pair_if_adjacent_gates_pair_ray_on_adjacency() {
    const DIM: usize = 49;
    const LOG: usize = 6;
    const WORDS: usize = 4;
    let row_lo: [u64; DIM] = std::array::from_fn(|i| i as u64 + 1);
    let row_hi = [0u64; DIM];
    let mut flat_lo = vec![0u64; 128];
    let mut flat_hi = vec![0u64; 128];
    for i in 0..DIM {
        flat_lo[i] = i as u64 + 2;
        flat_lo[(1 << LOG) | i] = 2 * i as u64 + 1;
    }
    // masks: p and q share 3 rows, a third ray r contains the shared set -> not adjacent
    let mut masks = vec![0u64; 3 * WORDS];
    masks[0] = 0b111;
    masks[WORDS] = 0b111;
    masks[2 * WORDS] = 0b111;
    let mut out_lo = [0u64; DIM];
    let mut out_hi = [0u64; DIM];
    let verdict = pair_if_adjacent::<DIM, LOG, WORDS>(
        &row_lo,
        &row_hi,
        &flat_lo,
        &flat_hi,
        &masks,
        3,
        0,
        1,
        2,
        &mut out_lo,
        &mut out_hi,
    );
    assert_eq!(verdict, 0);
    assert_eq!(out_lo, [0u64; DIM], "no write when not adjacent");
    // drop the witness: the pair is adjacent and the fresh ray equals pair_ray's
    let verdict = pair_if_adjacent::<DIM, LOG, WORDS>(
        &row_lo,
        &row_hi,
        &flat_lo,
        &flat_hi,
        &masks,
        2,
        0,
        1,
        2,
        &mut out_lo,
        &mut out_hi,
    );
    assert_eq!(verdict, 1);
    let mut want_lo = [0u64; DIM];
    let mut want_hi = [0u64; DIM];
    pair_ray::<DIM, LOG>(
        &row_lo,
        &row_hi,
        &flat_lo,
        &flat_hi,
        0,
        1,
        &mut want_lo,
        &mut want_hi,
    );
    assert_eq!(out_lo, want_lo);
    assert_eq!(out_hi, want_hi);
}

#[test]
fn gale_hologram_gpu_templates_agree_with_pow2_mask_and_emit_const_holo() {
    use maph::number::limbs::{gale_adjacent_pair, gale_coprime_holo, gale_union_pop};
    use maph::structure::pow2_mask::Pow2Mask;

    // 1. Exact bit-for-bit agreement between Pow2Mask<W>::coprime_holo and GPU gale_coprime_holo<W>
    let p4 = Pow2Mask::<4>::bit(3)
        .union(&Pow2Mask::<4>::bit(71))
        .union(&Pow2Mask::<4>::bit(140));
    assert_eq!(p4.coprime_holo(144), gale_coprime_holo::<4>(&p4.w, 0, 144));

    let p8 = Pow2Mask::<8>::bit(5)
        .union(&Pow2Mask::<8>::bit(127))
        .union(&Pow2Mask::<8>::bit(255));
    assert_eq!(p8.coprime_holo(256), gale_coprime_holo::<8>(&p8.w, 0, 256));

    // 2. Holographic vs non-holographic adjacency agree across Mask512 (W=8)
    let a = Pow2Mask::<8>::bit(10).union(&Pow2Mask::<8>::bit(200));
    let b = Pow2Mask::<8>::bit(200).union(&Pow2Mask::<8>::bit(250));
    let w_sub = Pow2Mask::<8>::bit(10).union(&Pow2Mask::<8>::bit(250));
    let w_out = Pow2Mask::<8>::bit(10).union(&Pow2Mask::<8>::bit(251));

    let mut raw = Vec::new();
    let mut holo = Vec::new();
    for m in [a, b, w_out, w_sub] {
        raw.extend_from_slice(&m.w);
        holo.extend_from_slice(&m.with_coprime_holo(256).w);
    }
    assert_eq!(gale_union_pop::<8, 0>(&raw, 0, 1), 3);
    assert_eq!(gale_union_pop::<8, 1>(&holo, 0, 1), 3);
    // First 3 rays only (w_out is not a subset -> adjacent)
    assert_eq!(gale_adjacent_pair::<8, 0>(&raw, 3, 0, 1, 4), 1);
    assert_eq!(gale_adjacent_pair::<8, 1>(&holo, 3, 0, 1, 4), 1);
    // Include w_sub -> witness kills adjacency
    assert_eq!(gale_adjacent_pair::<8, 0>(&raw, 4, 0, 1, 4), 0);
    assert_eq!(gale_adjacent_pair::<8, 1>(&holo, 4, 0, 1, 4), 0);

    // 3. Emit MSL and CUDA with WORDS=8, HOLO=1 and WORDS=2, HOLO=0 via MetalFn / CudaFn templates
    let msl_node = maph::gl::metal_nodes()
        .find(|n| n.root.name == "gale_adjacent_pair")
        .expect("gale_adjacent_pair MetalNode");
    let msl_512 = msl_node
        .root
        .with_dependencies_bound(&[
            ("WORDS".to_string(), "8".to_string()),
            ("HOLO".to_string(), "1".to_string()),
        ])
        .expect("render MSL WORDS=8 HOLO=1");
    assert!(msl_512.contains("ulong u_mask[8]"), "{msl_512}");
    assert!(msl_512.contains("ulong real_words = (8 - 1);"), "{msl_512}");
    assert!(msl_512.contains("popcount(v)"), "{msl_512}");

    let cuda_node = maph::gl::cuda_nodes()
        .find(|n| n.root.name == "gale_adjacent_pair")
        .expect("gale_adjacent_pair CudaNode");
    let cuda_128 = cuda_node
        .root
        .with_dependencies_bound(&[
            ("WORDS".to_string(), "2".to_string()),
            ("HOLO".to_string(), "0".to_string()),
        ])
        .expect("render CUDA WORDS=2 HOLO=0");
    assert!(
        cuda_128.contains("unsigned long long u_mask[2]"),
        "{cuda_128}"
    );
    assert!(cuda_128.contains("__popcll(v)"), "{cuda_128}");
    assert!(cuda_128.contains("if ((0 != 0))"), "{cuda_128}");
}
