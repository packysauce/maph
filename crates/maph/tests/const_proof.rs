//! The structural layer of the rule-110 / Q(zeta_8) apparatus as compile-time
//! assertions: every `const _` block below is evaluated when this file compiles,
//! so a false one fails the build — the proofs are the compilation.
//!
//! Stable-Rust boundary, recorded: const fns and const assertions are stable,
//! but impl specialization on const *expressions* (`where N % 8 == 1`) and array
//! lengths from const fns (`generic_const_exprs`) are not. The residue dispatch
//! (N mod 8 -> 1/2/4 lanes) therefore stays value-level — a const fn plus a
//! match — with the lane kind carried by marker traits only if a type-level
//! choice is ever needed. Array const equality is likewise unstable, hence the
//! `eq4` shim of primitive comparisons.

const fn eq4(a: [i64; 4], b: [i64; 4]) -> bool {
    let mut i = 0;
    while i < 4 {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn phase_step(a: [i64; 4]) -> [i64; 4] {
    [-a[3], a[0], a[1], a[2]]
}

const fn compose(a: [i64; 4], steps: usize) -> [i64; 4] {
    let mut x = a;
    let mut i = 0;
    while i < steps {
        x = phase_step(x);
        i += 1;
    }
    x
}

/// The phase move has order exactly 8: T^8 = identity.
const _: () = assert!(eq4(compose([3, -5, 7, 11], 8), [3, -5, 7, 11]));

const fn sigma3(a: [i64; 4]) -> [i64; 4] {
    [a[0], a[3], -a[2], a[1]]
}
const fn sigma5(a: [i64; 4]) -> [i64; 4] {
    [a[0], -a[1], a[2], -a[3]]
}
const fn sigma7(a: [i64; 4]) -> [i64; 4] {
    [a[0], -a[3], -a[2], -a[1]]
}

/// Gal(Q(zeta_8)) is the Klein four: both compositions give sigma_7, and every
/// automorphism is an involution.
const _: () = {
    let a = [2, -3, 5, -7];
    assert!(eq4(sigma3(sigma5(a)), sigma7(a)));
    assert!(eq4(sigma5(sigma3(a)), sigma7(a)));
    assert!(eq4(sigma3(sigma3(a)), a));
    assert!(eq4(sigma5(sigma5(a)), a));
    assert!(eq4(sigma7(sigma7(a)), a));
};

/// The one-sign reduction: (a*b)_k = sum_{i+j=k} a_i b_j - sum_{i+j=k+4} a_i b_j.
const fn mul_zeta8(a: [i64; 4], b: [i64; 4]) -> [i64; 4] {
    let mut out = [0i64; 4];
    let mut i = 0;
    while i < 4 {
        let mut j = 0;
        while j < 4 {
            let e = i + j;
            let sign: i64 = if e >= 4 { -1 } else { 1 };
            out[e % 4] += sign * a[i] * b[j];
            j += 1;
        }
        i += 1;
    }
    out
}

const ZETA: [i64; 4] = [0, 1, 0, 0];
const _: () = {
    assert!(eq4(mul_zeta8(ZETA, ZETA), [0, 0, 1, 0]));
    assert!(eq4(mul_zeta8([0, 0, 1, 0], [0, 0, 1, 0]), [-1, 0, 0, 0]));
    assert!(eq4(mul_zeta8([-1, 0, 0, 0], [-1, 0, 0, 0]), [1, 0, 0, 0]));
    assert!(eq4(mul_zeta8(ZETA, [1, 0, 0, 0]), ZETA));
};

/// The fork census: N mod 8 is the residue-level opcode selecting the lane
/// count — one machine for the ramified prime, two for split pairs, four for
/// the total-split residue class. Value-level dispatch on stable Rust.
pub const fn lane_count(n: u64) -> usize {
    if n % 2 == 0 {
        1
    } else if n % 8 == 1 {
        4
    } else {
        2
    }
}

const _: () = {
    assert!(lane_count(2) == 1);
    assert!(lane_count(3) == 2);
    assert!(lane_count(5) == 2);
    assert!(lane_count(7) == 2);
    assert!(lane_count(17) == 4);
    assert!(lane_count(137) == 4);
};

/// The total-split construction: 2^a + 3^(2k) with a >= 3 forces 1 mod 8 —
/// the first seven primes 1 mod 8 (17, 41, 73, 89, 97, 113, 137) are all of
/// this form; the streak breaks at 193.
const fn total_split_construction(a: u32, k: u32) -> u64 {
    let mut p: u64 = 1;
    let mut i = 0;
    while i < 2 * k {
        p *= 3;
        i += 1;
    }
    (1u64 << a) + p
}

const _: () = {
    assert!(total_split_construction(7, 1) == 137);
    assert!(total_split_construction(7, 1) % 8 == 1);
    assert!(total_split_construction(3, 1) == 17);
    assert!(total_split_construction(3, 1) % 8 == 1);
    assert!(total_split_construction(5, 2) == 113);
    assert!(total_split_construction(5, 2) % 8 == 1);
};

/// The compile-time proofs above are the receipt; this test also confirms the
/// same facts at runtime, so the file is a test in the ordinary sense.
#[test]
fn the_structural_layer_is_const_proved_and_runtime_confirmed() {
    assert_eq!(eq4(compose([3, -5, 7, 11], 8), [3, -5, 7, 11]), true);
    assert_eq!(
        (
            lane_count(2),
            lane_count(3),
            lane_count(17),
            lane_count(137)
        ),
        (1, 2, 4, 4)
    );
    assert_eq!(total_split_construction(7, 1), 137);
    assert_eq!(total_split_construction(3, 1), 17);
    assert_eq!(total_split_construction(5, 2), 113);
    for p in [17u64, 41, 73, 89, 97, 113, 137] {
        assert_eq!(p % 8, 1);
        assert!(matches!(
            (3..=7).find(|&a| (1u64 << a) + 9 == p || (1u64 << a) + 81 == p),
            Some(_)
        ));
    }
}
