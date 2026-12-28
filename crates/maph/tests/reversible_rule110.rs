//! The reversible (second-order) lift of the ring-valued rule 110.
//!
//! State is a pair of layers `(prev, curr)`; the step is Bennett's second-order trick
//! `T(prev, curr) = (curr, rule(curr) - prev)` and the inverse is
//! `T^-1(A, B) = (rule(A) - B, A)`. Because the step is a permutation, every closure has
//! transient `t = 0` — no preperiod — and the rotation law survives the lift.

type Cell = [i64; 4];
type Layer = Vec<Cell>;

fn mul(n: i64, a: Cell, b: Cell) -> Cell {
    [
        a[0] * b[0] - (a[1] * b[3] + a[2] * b[2] + a[3] * b[1]),
        a[0] * b[1] + a[1] * b[0] - (a[2] * b[3] + a[3] * b[2]),
        a[0] * b[2] + a[1] * b[1] + a[2] * b[0] - a[3] * b[3],
        a[0] * b[3] + a[1] * b[2] + a[2] * b[1] + a[3] * b[0],
    ]
    .map(|v| v.rem_euclid(n))
}

fn rule(n: i64, l: Cell, c: Cell, r: Cell) -> Cell {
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

fn advance(n: i64, layer: &Layer) -> Layer {
    let w = layer.len();
    (0..w)
        .map(|i| rule(n, layer[(i + w - 1) % w], layer[i], layer[(i + 1) % w]))
        .collect()
}

fn minus(n: i64, a: &Layer, b: &Layer) -> Layer {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| [0, 1, 2, 3].map(|k| (x[k] - y[k]).rem_euclid(n)))
        .collect()
}

/// `T(prev, curr) = (curr, rule(curr) - prev)`.
fn forward(n: i64, prev: &Layer, curr: &Layer) -> (Layer, Layer) {
    let next = advance(n, curr);
    (curr.clone(), minus(n, &next, prev))
}

/// `T^-1(A, B) = (rule(A) - B, A)`.
fn inverse(n: i64, a: &Layer, b: &Layer) -> (Layer, Layer) {
    let ra = advance(n, a);
    (minus(n, &ra, b), a.clone())
}

fn seed_layer(n: i64, w: usize) -> Layer {
    let mut layer = vec![[0i64; 4]; w];
    let mut seed = [0i64; 4];
    seed[1] = 1 % n;
    layer[w / 2] = seed;
    layer
}

fn reversible_cycle_option(n: i64, w: usize, cap: usize) -> Option<usize> {
    let init_prev = vec![[0i64; 4]; w];
    let init_curr = seed_layer(n, w);
    let mut state = (init_prev.clone(), init_curr.clone());
    for q in 1..=cap {
        state = forward(n, &state.0, &state.1);
        if state.0 == init_prev && state.1 == init_curr {
            return Some(q);
        }
    }
    None
}

fn reversible_cycle(n: i64, w: usize, cap: usize) -> usize {
    reversible_cycle_option(n, w, cap)
        .unwrap_or_else(|| panic!("N={n}, w={w}: no closure within {cap} generations"))
}

/// `T` then `T^-1` is the identity (and the other order too) on 200 deterministic
/// pseudo-random states at N = 2 and N = 3.
#[test]
fn the_second_order_lift_is_invertible() {
    let mut lcg = 0x243f6a8885a308d3u64;
    let mut next = || {
        lcg = lcg
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        lcg
    };
    for n in [2i64, 3] {
        for trial in 0..100 {
            let w = 2 + (trial % 4);
            let mut prev = vec![[0i64; 4]; w];
            let mut curr = vec![[0i64; 4]; w];
            for cell in 0..w {
                for k in 0..4 {
                    prev[cell][k] = (next() % n as u64) as i64;
                    curr[cell][k] = (next() % n as u64) as i64;
                }
            }
            let (a, b) = forward(n, &prev, &curr);
            assert_eq!(inverse(n, &a, &b), (prev.clone(), curr.clone()));
            let (pa, pb) = inverse(n, &prev, &curr);
            assert_eq!(forward(n, &pa, &pb), (prev.clone(), curr.clone()));
        }
    }
}

/// The reversible census: every closure has transient 0 (permutation), the four pinned
/// periods land, and at the rigid cell N=3, w=4 the rotation signature is (665, 2) with
/// `1330 = 665 * 4 / gcd(2, 4)`.
#[test]
fn the_reversible_census_has_no_transient_and_keeps_the_law() {
    for (n, w, expected) in [
        (2i64, 6usize, 1920usize),
        (2, 7, 2496),
        (2, 8, 17_136),
        (3, 4, 1330),
    ] {
        assert_eq!(
            reversible_cycle(n, w, expected + 10),
            expected,
            "N={n}, w={w}"
        );
    }

    // The rigid cell: rebuild its cycle and check the rotation (665, 2) directly.
    let (n, w, q) = (3i64, 4usize, 1330usize);
    let init_prev = vec![[0i64; 4]; w];
    let init_curr = seed_layer(n, w);
    let mut states = Vec::with_capacity(q);
    let mut state = (init_prev.clone(), init_curr.clone());
    for _ in 0..q {
        states.push(state.clone());
        state = forward(n, &state.0, &state.1);
    }
    assert_eq!(state, (init_prev, init_curr), "the cycle closes at q");

    let rotation_holds = |p: usize, d: usize| {
        (0..q).all(|g| {
            let (a1, b1) = &states[g];
            let (a2, b2) = &states[(g + p) % q];
            (0..w).all(|i| a1[i] == a2[(i + d) % w] && b1[i] == b2[(i + d) % w])
        })
    };
    assert!(
        rotation_holds(665, 2),
        "the rigid rotation (665, 2) survives"
    );
    // Minimality over 1330's proper divisors: no smaller p works at any d.
    for p in 1..665 {
        if q % p == 0 {
            assert!(
                (0..w).all(|d| !rotation_holds(p, d)),
                "N=3, w=4: unexpected rotation at p={p}"
            );
        }
    }
    assert_eq!(q, 665 * w / 2, "period = p * sigma / gcd(d, sigma)");
}

/// The reversible 2-adic tower at w=6 misses doubling at its first lift: x4 then x2 then x2
/// (1920 -> 7680 -> 15360 -> 30720), every closure still t=0. At N=3, w=5 closes flat at
/// q=28374 while w=6 stays open past 300,000 — the reversible side is mostly flat so far,
/// with only the w=4 rigid cell measured.
#[test]
fn the_reversible_tower_pays_x4_then_doubles_and_n3_is_mostly_flat() {
    assert_eq!(reversible_cycle(2, 6, 2000), 1920);
    assert_eq!(reversible_cycle(4, 6, 8000), 7680);
    assert_eq!(reversible_cycle(8, 6, 16_000), 15_360);
    assert_eq!(reversible_cycle(16, 6, 32_000), 30_720);
    assert_eq!(7680, 4 * 1920, "first 2-adic lift stretches x4");
    assert_eq!(15_360, 2 * 7680, "then x2");
    assert_eq!(30_720, 2 * 15_360, "then x2");

    assert_eq!(
        reversible_cycle_option(3, 5, 28_400),
        Some(28_374),
        "N=3, w=5 closes flat at q=28374"
    );
    assert_eq!(
        reversible_cycle_option(3, 6, 300_000),
        None,
        "N=3, w=6 is open past 300,000"
    );
}
