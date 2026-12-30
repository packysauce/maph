use maph::structure::color_lattice::{self, ColorLinks};
use maph::structure::lattice_loop::{loop_walk, winding_walk};
use maph::structure::su2_lattice::*;
use maph::structure::thermal::{Boltzmann, LinkLattice, Rng, metropolis};

fn lcg(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed >> 33
}

fn disordered<const N: usize>(seed0: u64) -> Su2Links<N> {
    let mut s = seed0;
    let n = N * N;
    Su2Links {
        one: (0..n).map(|_| UNITS[(lcg(&mut s) % 24) as usize]).collect(),
        two: (0..n).map(|_| UNITS[(lcg(&mut s) % 24) as usize]).collect(),
    }
}

fn gauge<const N: usize>(seed0: u64) -> Vec<Hurwitz> {
    let mut s = seed0;
    (0..N * N)
        .map(|_| UNITS[(lcg(&mut s) % 24) as usize])
        .collect()
}

#[test]
fn the_units_are_the_binary_tetrahedral_group() {
    // 24 distinct units, all of norm one, closed under multiplication
    let mut uniq: Vec<[i8; 4]> = UNITS.iter().map(|h| h.v).collect();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), 24, "the 24 units are not distinct");
    for h in UNITS.iter() {
        let n: i32 = h.v.iter().map(|&a| (a as i32) * (a as i32)).sum();
        assert_eq!(n, 4, "unit {h:?} is not norm 1");
        assert_eq!(mul(h, &conj(h)), IDENTITY, "{h:?} times its conjugate");
    }
    for a in UNITS.iter() {
        for b in UNITS.iter() {
            let p = mul(a, b);
            assert!(UNITS.contains(&p), "{a:?} * {b:?} left the group: {p:?}");
        }
    }
    // the 8 axis units are the quaternion group Q8: closed and normal
    let q8: Vec<Hurwitz> = UNITS
        .iter()
        .copied()
        .filter(|h| h.v.iter().filter(|&&a| a != 0).count() == 1)
        .collect();
    assert_eq!(q8.len(), 8, "the axis units are not the Q8 of order 2^3");
    for a in q8.iter() {
        for b in q8.iter() {
            assert!(q8.contains(&mul(a, b)), "Q8 is not a subgroup");
        }
    }
    for h in UNITS.iter() {
        for q in q8.iter() {
            let c = mul(&mul(h, q), &conj(h));
            assert!(q8.contains(&c), "Q8 is not normal in 2T");
        }
    }
    // the action: identity 0, the centre -1 the maximum 4
    assert_eq!(action_of(&IDENTITY), 0);
    let minus_one = UNITS
        .iter()
        .copied()
        .find(|h| h.v == [-2, 0, 0, 0])
        .expect("-1 is in 2T");
    assert_eq!(action_of(&minus_one), 4);
    for h in UNITS.iter() {
        assert!((0..=4).contains(&action_of(h)));
    }
}

#[test]
fn the_vacuum_and_every_pure_gauge_configuration_are_zero_action() {
    let l = Su2Links::<12>::vacuum();
    assert_eq!(action(&l), 0, "the vacuum was not zero action");
    assert_eq!(plaquette(&l, 3, 4), IDENTITY);
    assert_eq!(winding_walk(&l, 0), IDENTITY);
    assert_eq!(winding_walk(&l, 1), IDENTITY);
    // the vacuum dressed by any site gauge is pure gauge: every plaquette
    // holonomy is a conjugate of the identity, so the action stays zero
    let mut dressed = Su2Links::<12>::vacuum();
    let g = gauge::<12>(0x1234_5678_9abc_def1);
    gauge_transform(&mut dressed, &g);
    assert_eq!(
        action(&dressed),
        0,
        "a pure gauge configuration was not flat"
    );
}

#[test]
fn the_action_is_gauge_invariant_and_the_winding_loop_conjugates() {
    let mut l = disordered::<12>(0xdead_beef_0bad_f00d);
    let a0 = action(&l);
    println!("disordered 12x12 SU(2) action {a0} (max {})", 4 * 12 * 12);
    assert!(a0 > 0);
    let q8 = UNITS.iter().copied().find(|h| h.v == [0, 2, 0, 0]).unwrap();
    let w0 = winding_walk(&l, 0);
    let g = gauge::<12>(0xfeed_face_1234_5678);
    gauge_transform(&mut l, &g);
    assert_eq!(action(&l), a0, "the gauge transform changed the action");
    let expect = mul(&mul(&g[0], &w0), &conj(&g[0]));
    let got = winding_walk(&l, 0);
    assert_eq!(got, expect, "the winding loop was not conjugated");
    let _ = q8;
}

#[test]
fn a_greedy_sweep_lowers_the_action_to_a_local_minimum() {
    let mut l = disordered::<12>(0x1111_2222_3333_4445);
    let a0 = action(&l);
    let mut a = a0;
    let mut sweeps = 0usize;
    loop {
        let moved = relax_sweep(&mut l);
        let next = action(&l);
        sweeps += 1;
        assert!(next <= a, "a greedy sweep raised the action: {a} -> {next}");
        println!("greedy sweep {sweeps}: moved {moved} action {a} -> {next}");
        if moved == 0 {
            break;
        }
        a = next;
        assert!(sweeps < 50, "the greedy sweeps did not freeze in 50 rounds");
    }
    assert!(sweeps > 1, "the first sweep already froze");
    assert!(a < a0, "the greedy sweeps never lowered the action");
}

#[test]
fn metropolis_fluctuates_with_beta_and_replays_from_the_seed() {
    let mut l = Su2Links::<12>::vacuum();
    let mut rng = Rng::new(0x5eed_1234_5678_9abc);
    let mut means = Vec::new();
    for beta in [0.0, 0.5, 1.0, 2.0, 4.0] {
        let table = Boltzmann::new(beta);
        let mut l = l.clone();
        let mut sum = 0i64;
        let n = 20;
        for _ in 0..n {
            metropolis(&mut l, &table, &mut rng);
            sum += action(&l);
        }
        let mean = sum as f64 / n as f64;
        println!("beta {beta}: mean action {mean:.2}");
        means.push(mean);
    }
    // hotter means more action: means[0] >= means[1] >= ... >= means[4]
    for w in means.windows(2) {
        assert!(
            w[0] >= w[1],
            "the mean action was not monotone in beta: {means:?}"
        );
    }
    assert!(means[0] > means[4], "temperature made no difference");
    // a run replays exactly from (start, seed, table)
    let table = Boltzmann::new(1.0);
    let mut a = Su2Links::<12>::vacuum();
    let mut b = Su2Links::<12>::vacuum();
    let mut ra = Rng::new(77);
    let mut rb = Rng::new(77);
    for _ in 0..5 {
        metropolis(&mut a, &table, &mut ra);
        metropolis(&mut b, &table, &mut rb);
    }
    assert_eq!(a, b, "the thermal run did not replay from its seed");
    assert!(action(&a) > 0, "the thermal run never left the vacuum");
    let _ = &mut l;
}

#[test]
fn the_colour_lattice_also_fluctuates_under_metropolis() {
    // the 27-group's move costs either 0 or 18 (MAX_DELTA): a non-identity
    // triangle holonomy is the whole action unit
    let mut l = ColorLinks::<8>::vacuum();
    let mut rng = Rng::new(0xc0ffee);
    let hot = Boltzmann::hot();
    let mut s = 0i64;
    for _ in 0..10 {
        metropolis(&mut l, &hot, &mut rng);
        s += color_lattice::action(&l);
    }
    println!("hot colour 8x8 mean action {:.2}", s as f64 / 10.0);
    assert!(
        s > 0,
        "the colour lattice stayed frozen at infinite temperature"
    );
    // a cold move only lowers the action
    let cold = Boltzmann::cold();
    let mut before = color_lattice::action(&l);
    for _ in 0..10 {
        metropolis(&mut l, &cold, &mut rng);
        let after = color_lattice::action(&l);
        assert!(
            after <= before,
            "the cold move raised the action: {after} > {before}"
        );
        before = after;
    }
    // and a full hot run is reproducible
    let mut a = ColorLinks::<8>::vacuum();
    let mut b = ColorLinks::<8>::vacuum();
    let mut ra = Rng::new(99);
    let mut rb = Rng::new(99);
    let t = Boltzmann::new(0.25);
    for _ in 0..4 {
        metropolis(&mut a, &t, &mut ra);
        metropolis(&mut b, &t, &mut rb);
    }
    assert_eq!(a, b);
    assert_eq!(LinkLattice::len(&a), 3 * 8 * 8);
}

#[test]
fn the_group_is_q8_extended_by_the_z3_omega_and_the_bits_are_a_bijection() {
    // 2T = Q8 ⋊ <omega>: every unit is omega^k * q with q in Q8, k in 0..3
    assert_eq!(mul(&OMEGA, &mul(&OMEGA, &OMEGA)), IDENTITY);
    assert_ne!(OMEGA, IDENTITY);
    let mut counts = [0usize; 3];
    let mut codes = std::collections::BTreeSet::new();
    for u in UNITS.iter() {
        let k = coset(u) as usize;
        let q = q8_part(u);
        assert!(is_q8(&q), "the q8 part of {u:?} is not in Q8: {q:?}");
        counts[k] += 1;
        let mut lhs = IDENTITY;
        for _ in 0..k {
            lhs = mul(&lhs, &OMEGA);
        }
        assert_eq!(mul(&lhs, &q), *u, "the decomposition failed for {u:?}");
        let bits = q8_bits(u);
        assert!(bits.iter().all(|&b| b <= 1));
        if k == 0 {
            let code = bits[0] as usize | (bits[1] as usize) << 1 | (bits[2] as usize) << 2;
            assert!(codes.insert(code), "two Q8 units share the code {code}");
        }
    }
    assert_eq!(counts, [8, 8, 8], "the Q8 cosets are not 8/8/8");
    assert_eq!(
        codes.len(),
        8,
        "the three bitplanes are not a bijection on Q8"
    );
    // the coding: 1 = (0, 0, 0), -1 = sign, i/j/k = the axis bits
    assert_eq!(q8_bits(&IDENTITY), [0, 0, 0]);
    let minus_one = UNITS
        .iter()
        .copied()
        .find(|h| h.v == [-2, 0, 0, 0])
        .unwrap();
    assert_eq!(q8_bits(&minus_one), [1, 0, 0]);
    let iu = UNITS.iter().copied().find(|h| h.v == [0, 2, 0, 0]).unwrap();
    assert_eq!(q8_bits(&iu), [0, 1, 0]);
    let ju = UNITS.iter().copied().find(|h| h.v == [0, 0, 2, 0]).unwrap();
    assert_eq!(q8_bits(&ju), [0, 0, 1]);
    let ku = UNITS.iter().copied().find(|h| h.v == [0, 0, 0, 2]).unwrap();
    assert_eq!(q8_bits(&ku), [0, 1, 1]);
}

#[test]
fn wilson_loops_show_the_area_law_and_match_the_exact_plaquette() {
    const M: usize = 12;
    let beta = 1.0f64;
    let mut l = Su2Links::<M>::vacuum();
    let table = Boltzmann::new(beta);
    let mut rng = Rng::new(0xabc1_2345_6789_0def);
    for _ in 0..100 {
        metropolis(&mut l, &table, &mut rng);
    }
    let samples = 100usize;
    let mut w = [[0f64; 4]; 4];
    for _ in 0..samples {
        for _ in 0..5 {
            metropolis(&mut l, &table, &mut rng);
        }
        for h in 0..4 {
            for wd in 0..4 {
                let mut sum = 0f64;
                for y in 0..M {
                    for x in 0..M {
                        sum += trace(&loop_walk(&l, x, y, wd, h)) as f64;
                    }
                }
                w[h][wd] += sum / (2.0 * (M * M) as f64);
            }
        }
    }
    for h in 0..4 {
        for wd in 0..4 {
            w[h][wd] /= samples as f64;
        }
    }
    for h in 0..4 {
        println!(
            "h={h}: {}",
            (0..4)
                .map(|wd| format!("{:+.4}", w[h][wd]))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    // trivial loops: W(0, h) = W(w, 0) = 1
    for h in 0..4 {
        assert!((w[h][0] - 1.0).abs() < 1e-9, "W(0,{h}) = {}", w[h][0]);
        assert!((w[0][h] - 1.0).abs() < 1e-9, "W({h},0) = {}", w[0][h]);
    }
    // the 1x1 loop is one plaquette: its exact expectation is the
    // one-plaquette Boltzmann sum over the 24 units
    let mut counts = [0f64; 5];
    for u in UNITS.iter() {
        counts[(trace(u) + 2) as usize] += 1.0;
    }
    let mut z = 0f64;
    let mut num = 0f64;
    for a in -2i32..=2 {
        let weight = counts[(a + 2) as usize] * (-beta * (2 - a) as f64).exp();
        z += weight;
        num += weight * a as f64 / 2.0;
    }
    let exact = num / z;
    println!("exact 1x1: {exact:.4}, measured: {:.4}", w[1][1]);
    assert!(
        (w[1][1] - exact).abs() < 0.01,
        "the 1x1 Wilson loop {:.4} does not match the exact plaquette sum {exact:.4}",
        w[1][1]
    );
    // the area law: -ln W is proportional to the area L*T, with the string
    // tension sigma = -ln W(1,1): the loops that are well above the noise
    let sigma = -w[1][1].ln();
    println!("sigma = {sigma:.4} per plaquette");
    for h in 1..4 {
        for wd in 1..4 {
            let expect = (-sigma * (h * wd) as f64).exp();
            if expect > 0.02 {
                let got = w[h][wd];
                assert!(
                    (got - expect).abs() < 0.35 * expect,
                    "W({wd},{h}) = {got:.4} is off the area law {expect:.4}"
                );
            }
        }
    }
}
