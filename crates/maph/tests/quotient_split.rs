//! The N ≡ 1 (mod 8) fork: `Phi_8 = x^4 + 1` splits into four linear factors mod 137,
//! so `Z[zeta_8]/(137) = F_137^4` and the ring-valued rule 110 factors into four
//! independent F_137 rule-110s. The residue `N mod 8` is the coprime factor count of
//! x^4 + 1: ramified one machine for N ≡ 2, two for N ≡ 3, 5, 7, four for N ≡ 1.

type Cell = [i64; 4];

fn mul(n: i64, a: Cell, b: Cell) -> Cell {
    [
        a[0] * b[0] - (a[1] * b[3] + a[2] * b[2] + a[3] * b[1]),
        a[0] * b[1] + a[1] * b[0] - (a[2] * b[3] + a[3] * b[2]),
        a[0] * b[2] + a[1] * b[1] + a[2] * b[0] - a[3] * b[3],
        a[0] * b[3] + a[1] * b[2] + a[2] * b[1] + a[3] * b[0],
    ]
    .map(|v| v.rem_euclid(n))
}

fn rule_ring(n: i64, l: Cell, c: Cell, r: Cell) -> Cell {
    let cr = mul(n, c, r);
    let lcr = mul(n, mul(n, l, c), r);
    [
        c[0] + r[0] - cr[0] - lcr[0],
        c[1] + r[1] - cr[1] - lcr[1],
        c[2] + r[2] - cr[2] - lcr[2],
        c[3] + r[3] - cr[3] - lcr[3],
    ]
    .map(|v| v.rem_euclid(n))
}

/// Evaluate `a0 + a1*z + a2*z^2 + a3*z^3` at a root `z = root` mod `n`.
fn evaluate(n: i64, a: Cell, root: i64) -> i64 {
    let r2 = root * root % n;
    let r3 = r2 * root % n;
    (a[0] + a[1] * root + a[2] * r2 + a[3] * r3).rem_euclid(n)
}

fn rule_field(n: i64, l: i64, c: i64, r: i64) -> i64 {
    (c + r - c * r - l * c * r).rem_euclid(n)
}

/// x^4 + 1 = 0 mod 137 has exactly four roots — 10, 41, 96, 127 — and the 100-generation
/// ring evolution projected through each root equals the independent F_137 evolution with
/// zero mismatches.
#[test]
fn n137_totally_splits_and_projects_to_four_rule110s() {
    let n = 137i64;
    let roots: Vec<i64> = (0..n).filter(|r| (r.pow(4) + 1) % n == 0).collect();
    assert_eq!(
        roots,
        vec![10, 41, 96, 127],
        "the four roots of x^4+1 mod 137"
    );
    assert_eq!(n % 8, 1, "137 is the N ≡ 1 (mod 8) total-split opcode");

    let width = 5usize;
    let mut ring = vec![[0i64; 4]; width];
    ring[width / 2] = [0, 1, 0, 0];
    let mut components: Vec<Vec<i64>> = roots
        .iter()
        .map(|&r| {
            let mut row = vec![0i64; width];
            row[width / 2] = r;
            row
        })
        .collect();

    for generation in 0..100 {
        let mut next_ring = vec![[0i64; 4]; width];
        for i in 0..width {
            next_ring[i] = rule_ring(
                n,
                ring[(i + width - 1) % width],
                ring[i],
                ring[(i + 1) % width],
            );
        }
        ring = next_ring;
        for (k, &root) in roots.iter().enumerate() {
            let row = &components[k];
            components[k] = (0..width)
                .map(|i| {
                    rule_field(
                        n,
                        row[(i + width - 1) % width],
                        row[i],
                        row[(i + 1) % width],
                    )
                })
                .collect();
            for i in 0..width {
                assert_eq!(
                    evaluate(n, ring[i], root),
                    components[k][i],
                    "generation {generation}, root {root}, cell {i}"
                );
            }
        }
    }
}

fn field_closure(n: i64, w: usize, seed: i64, cap: usize) -> (usize, usize) {
    let mut row = vec![0i64; w];
    row[w / 2] = seed.rem_euclid(n);
    let mut seen = std::collections::HashMap::new();
    for g in 0..cap {
        if let Some(&t) = seen.get(&row) {
            return (t, g - t);
        }
        seen.insert(row.clone(), g);
        row = (0..w)
            .map(|i| rule_field(n, row[(i + w - 1) % w], row[i], row[(i + 1) % w]))
            .collect();
    }
    panic!("F_{n}, w={w}, seed={seed}: no closure within {cap}");
}

fn ring_closure(n: i64, w: usize, cap: usize) -> (usize, usize) {
    let mut row = vec![[0i64; 4]; w];
    row[w / 2] = [0, 1, 0, 0];
    let mut seen = std::collections::HashMap::new();
    for g in 0..cap {
        if let Some(&t) = seen.get(&row) {
            return (t, g - t);
        }
        seen.insert(row.clone(), g);
        row = (0..w)
            .map(|i| rule_ring(n, row[(i + w - 1) % w], row[i], row[(i + 1) % w]))
            .collect();
    }
    panic!("Z[zeta_8]/({n}), w={w}: no closure within {cap}");
}

/// The smallest total-split modulus: N=17 with roots [2, 8, 9, 15] of x^4+1, width 4.
/// The four F_17 lanes close at (t,q) = (9,1), (138,1), (51,2), (24,1); the four-way CRT
/// law holds on the ring: t = max = 138, q = lcm = 2.
///
/// Doc sentence for the family: the primes ≡ 1 (mod 8) below 300 are 17, 41, 73, 89, 97,
/// 113, 137, 193, ...; the first seven are all 2^a + 3^(2k) (8+9, 32+9, 64+9, 8+81, 16+81,
/// 32+81, 128+9), the streak breaking at 193.
#[test]
fn n17_is_the_smallest_total_split_modulus_and_obeys_four_way_crt() {
    let n = 17i64;
    let roots: Vec<i64> = (0..n).filter(|r| (r.pow(4) + 1) % n == 0).collect();
    assert_eq!(roots, vec![2, 8, 9, 15], "roots of x^4+1 mod 17");

    let width = 4usize;
    let lanes: Vec<(usize, usize)> = roots
        .iter()
        .map(|&root| field_closure(n, width, root, 1000))
        .collect();
    assert_eq!(
        lanes,
        vec![(9, 1), (138, 1), (51, 2), (24, 1)],
        "the four F_17 lane closures"
    );
    let max_transient = lanes.iter().map(|&(t, _)| t).max().unwrap();
    let lcm = lanes
        .iter()
        .map(|&(_, q)| q)
        .fold(1usize, |acc, q| acc / gcd(acc, q) * q);
    assert_eq!((max_transient, lcm), (138, 2));

    let (t, q) = ring_closure(n, width, 1000);
    assert_eq!((t, q), (max_transient, lcm), "four-way CRT law");
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}
