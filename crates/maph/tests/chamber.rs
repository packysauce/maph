use maph::pipeline::chamber::*;
use maph::pipeline::link::*;
use std::f64::consts::PI;

fn zero_links() -> Links {
    Links::zero()
}

#[test]
fn probe_pulse() {
    let mut links = zero_links();
    flip_plaquette(&mut links, 128, 128, 40);
    let mut e = Electric::zero();
    let e0 = chamber_energy(&links, &e);
    println!("pulse start energy {}", e0);
    let mut max_drift = 0i64;
    for t in 0..41 {
        if t % 5 == 0 {
            // support radius
            let mut rmax = 0usize;
            let mut active = 0usize;
            for y in 0..SIDE {
                for x in 0..SIDE {
                    if site_energy(&links, &e, x, y) != 0 {
                        active += 1;
                        let dx = (x as isize - 128).unsigned_abs();
                        let dy = (y as isize - 128).unsigned_abs();
                        rmax = rmax.max(dx.max(dy));
                    }
                }
            }
            let en = chamber_energy(&links, &e);
            max_drift = max_drift.max((en - e0).abs());
            // flux along row 128
            let mut row = String::new();
            for x in 108..148 {
                let f = signed_flux(&links, x, 128);
                row.push_str(&format!("{:4}", f));
            }
            println!(
                "t={:2} energy {:6} rmax {:3} active {:5} row128:{}",
                t, en, rmax, active, row
            );
        }
        step(&mut links, &mut e);
    }
    println!("max drift {}", max_drift);
}

#[test]
fn probe_dipole() {
    let sheet = point_charges(&[(100, 128, 4), (140, 128, -4)]);
    let e = electric_for(&sheet);
    let links = zero_links();
    let mut bad = 0;
    for y in 0..SIDE {
        for x in 0..SIDE {
            if charge(&e, x, y) != sheet[y * SIDE + x] {
                bad += 1;
            }
        }
    }
    println!("dipole charge mismatch sites {}", bad);
    let en = chamber_energy(&links, &e);
    println!("dipole energy {}", en);
    for l in census(&links, &e) {
        println!(
            "lump {:?} energy {} sites {} q {} at ({},{})",
            l.kind, l.energy, l.sites, l.net_charge, l.x, l.y
        );
    }
    // print E along the row
    let mut row = String::new();
    for x in 96..144 {
        row.push_str(&format!("{:3}", e.right(x, 128)));
    }
    println!("E_r row128: {}", row);
}

#[test]
fn probe_dipole_dynamics() {
    let sheet = point_charges(&[(100, 128, 4), (140, 128, -4)]);
    let mut e = electric_for(&sheet);
    let mut links = zero_links();
    let e0 = chamber_energy(&links, &e);
    let mut worst_charge = 0;
    let mut worst_energy = 0i64;
    for _ in 0..300 {
        step(&mut links, &mut e);
        for y in 0..SIDE {
            for x in 0..SIDE {
                worst_charge = worst_charge.max((charge(&e, x, y) - sheet[y * SIDE + x]).abs());
            }
        }
        worst_energy = worst_energy.max((chamber_energy(&links, &e) - e0).abs());
    }
    println!(
        "dipole 300 steps: worst charge err {} worst energy drift {} / {}",
        worst_charge, worst_energy, e0
    );
    let lumps = census(&links, &e);
    println!("after 300: {} lumps", lumps.len());
    for l in lumps.iter().take(5) {
        println!(
            "  {:?} energy {} sites {} q {} at ({},{})",
            l.kind, l.energy, l.sites, l.net_charge, l.x, l.y
        );
    }
}

#[test]
fn probe_coupled() {
    let sheet = point_charges(&[(100, 128, 4), (140, 128, -4)]);
    let mut e = electric_for(&sheet);
    let mut rotor = rotor_for_charges(&sheet);
    let mut links = zero_links();
    let e0 = coupled_energy(&links, &e, &rotor, 1);
    let mut worst_gauss = 0;
    let mut worst_energy = 0i64;
    let mut worst_pi = 0;
    let mut worst_er = 0;
    for _ in 0..300 {
        coupled_step(&mut links, &mut e, &mut rotor, 1);
        for y in 0..SIDE {
            for x in 0..SIDE {
                worst_gauss = worst_gauss.max(gauss(&e, &rotor, x, y).abs());
                worst_pi = worst_pi.max(rotor.at(x, y).abs());
                worst_er = worst_er.max(e.right(x, y).abs());
            }
        }
        worst_energy = worst_energy.max((coupled_energy(&links, &e, &rotor, 1) - e0).abs());
    }
    println!(
        "coupled 300 steps: energy0 {} worst drift {} gauss {} worst pi {} worst E {}",
        e0, worst_energy, worst_gauss, worst_pi, worst_er
    );
}

// ---------------------------------------------------------------------------
// The kinetic matrix and the corner mode
// ---------------------------------------------------------------------------

/// The corner mode `k = (π, π)`: the right-link phase alternates site by
/// site (`±amp`), the up-link phase is zero. The plaquette flux is
/// `±2·amp`.
fn corner_links(amp: i32) -> Links {
    let mut links = Links::zero();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let s = if (x + y) % 2 == 0 { amp } else { -amp };
            links.right[y * SIDE + x] = (s as i64).rem_euclid(65536) as u16;
        }
    }
    links
}

/// The corner mode `k = (π, π)` grows by `(3 + 2√2)²` in energy per tick
/// under the standard kinetic term; under the diagonal kinetic it is a
/// zero mode: the flux is frozen, the energy is identically zero, and
/// only the kernel momentum `E_r − E_u` winds up, four per tick.
#[test]
fn the_unit_tick_grows_at_the_corner_and_the_diagonal_tick_freezes_it() {
    // UNIT: flux energy ratio (3 + 2√2)² ≈ 33.97 per tick at the corner
    let mut links = corner_links(1);
    let mut e = Electric::zero();
    step_kinetic(&mut links, &mut e, UNIT);
    step_kinetic(&mut links, &mut e, UNIT);
    let f2 = flux_energy(&links) as f64;
    step_kinetic(&mut links, &mut e, UNIT);
    let f3 = flux_energy(&links) as f64;
    let want = (3.0 + 2.0 * std::f64::consts::SQRT_2).powi(2);
    assert!(
        (f3 / f2 - want).abs() / want < 0.01,
        "unit corner energy ratio {} vs {}",
        f3 / f2,
        want
    );
    // DIAGONAL: flux stays 262144 = 4·65536, the diagonal electric energy
    // is 0, and |E| = 4t (the kernel momentum of the rank-one kinetic)
    let mut links = corner_links(1);
    let mut e = Electric::zero();
    for t in 1..=8i64 {
        step_kinetic(&mut links, &mut e, DIAGONAL);
        assert_eq!(flux_energy(&links), 4 * 65536);
        assert_eq!(electric_energy_kinetic(&e, DIAGONAL), 0);
        let max_e = e
            .right
            .iter()
            .chain(e.up.iter())
            .map(|v| v.abs() as i64)
            .max()
            .unwrap();
        assert_eq!(max_e, 4 * t);
    }
}

/// A mode off the diagonal Nyquist line: `θ_u = cos(πx/2) ∈ {1, 0, −1, 0}`
/// — exactly the modes `(kx, ky) = (±π/2, 0)` (period 4, integer values,
/// no rounding noise). Its diagonal dispersion is `2 − 2 cos(π/2) = 2`,
/// strictly inside the band: the tick keeps the energy bounded.
#[test]
fn a_band_mode_under_the_diagonal_tick_stays_bounded() {
    let mut links = Links::zero();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let v: i64 = match x % 4 {
                0 => 1,
                2 => -1,
                _ => 0,
            };
            links.up[y * SIDE + x] = v.rem_euclid(65536) as u16;
        }
    }
    let mut e = Electric::zero();
    let e0 = chamber_energy_kinetic(&links, &e, DIAGONAL);
    let mut lo = i64::MAX;
    let mut hi = i64::MIN;
    for _ in 0..200 {
        step_kinetic(&mut links, &mut e, DIAGONAL);
        let h = chamber_energy_kinetic(&links, &e, DIAGONAL);
        lo = lo.min(h);
        hi = hi.max(h);
    }
    println!("band mode: e0 {} lo {} hi {}", e0, lo, hi);
    assert!(
        lo > 0 && hi < 4 * e0,
        "band mode energy {}..{} from {}",
        lo,
        hi,
        e0
    );
}

/// The dispersion on even and odd torus grids: the even grid contains
/// `kx − ky = π` (unit 8, diagonal 4); the odd grid does not, and the
/// diagonal kinetic's largest `ω²` drops strictly below 4.
#[test]
fn the_corner_frequency_on_even_and_odd_torus_grids() {
    let grid_max = |k: Kinetic, n: usize| -> f64 {
        (0..n)
            .flat_map(|i| (0..n).map(move |j| (i, j)))
            .map(|(i, j)| {
                dispersion(
                    k,
                    2.0 * PI * i as f64 / n as f64,
                    2.0 * PI * j as f64 / n as f64,
                )
            })
            .fold(f64::NEG_INFINITY, f64::max)
    };
    assert!((dispersion(UNIT, PI, PI) - 8.0).abs() < 1e-12);
    assert!(dispersion(DIAGONAL, PI, PI).abs() < 1e-12);
    // the diagonal dispersion is 2 − 2 cos(kx − ky) everywhere
    for i in 0..9 {
        for j in 0..9 {
            let (kx, ky) = (PI * i as f64 / 8.0, PI * j as f64 / 8.0);
            let want = 2.0 - 2.0 * (kx - ky).cos();
            assert!(
                (dispersion(DIAGONAL, kx, ky) - want).abs() < 1e-12,
                "diagonal dispersion at ({kx}, {ky})"
            );
        }
    }
    assert!((grid_max(UNIT, 16) - 8.0).abs() < 1e-12);
    assert!((grid_max(DIAGONAL, 16) - 4.0).abs() < 1e-12);
    let odd = grid_max(DIAGONAL, 15);
    let want = 2.0 + 2.0 * (PI / 15.0).cos();
    assert!(
        (odd - want).abs() < 1e-9,
        "odd grid diagonal max {} vs {}",
        odd,
        want
    );
    assert!(odd < 4.0);
    assert!(grid_max(UNIT, 15) < 8.0);
}

/// Enumerating integer kinetic matrices in `[-2, 2]³` against the
/// dispersion band `0 ≤ ω² ≤ 4`: the only ones that stay inside are the
/// zero matrix, the two single-family ones (`rr` alone, `uu` alone) and
/// the diagonal rank-one `DIAGONAL`.
#[test]
fn the_only_integral_stable_kinetic_matrices() {
    let n = 32;
    let mut ok = Vec::new();
    for rr in -2..=2 {
        for ru in -2..=2 {
            for uu in -2..=2 {
                let k = Kinetic { rr, ru, uu };
                let mut inside = true;
                'grid: for i in 0..n {
                    for j in 0..n {
                        let d = dispersion(
                            k,
                            2.0 * PI * i as f64 / n as f64,
                            2.0 * PI * j as f64 / n as f64,
                        );
                        if d < -1e-9 || d > 4.0 + 1e-9 {
                            inside = false;
                            break 'grid;
                        }
                    }
                }
                if inside {
                    ok.push((rr, ru, uu));
                }
            }
        }
    }
    ok.sort();
    assert_eq!(ok, vec![(0, 0, 0), (0, 0, 1), (1, 0, 0), (1, 1, 1)]);
}

// ---------------------------------------------------------------------------
// The modular chamber: θ and E in Z/MOD, half tick = 2⁻¹ mod MOD
// ---------------------------------------------------------------------------

/// The corner mode in the modular chamber (values mod `MOD`, so −1 is
/// `MOD − 1`, not `65535 ≡ 0`).
fn mod_corner(amp: i32) -> (Links, Electric) {
    let mut links = Links::zero();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let s = if (x + y) % 2 == 0 { amp } else { -amp };
            links.right[y * SIDE + x] = (s as i64).rem_euclid(MOD as i64) as u16;
        }
    }
    (links, Electric::zero())
}

/// The modular corner mode is a four-cycle: the fastest mode rotates by
/// 90° per tick (`ω = π/2`, trace `2 − 8/4 = 0`) instead of growing.
#[test]
fn the_modular_corner_is_a_four_cycle() {
    let (mut links, mut e) = mod_corner(1);
    let (l0, e0) = (links.clone(), e.clone());
    mod_step(&mut links, &mut e);
    assert!(links != l0 || e != e0, "the step moved nothing");
    mod_step(&mut links, &mut e);
    mod_step(&mut links, &mut e);
    mod_step(&mut links, &mut e);
    assert_eq!(links, l0, "four ticks is the identity on the corner mode");
    assert_eq!(e, e0);

    // the pure physical corner (θ_r = a, θ_u = −a) is negated by two
    // ticks and returns to E = 0 (M² = −I on the physical 2-plane)
    let mut links = Links::zero();
    for y in 0..SIDE {
        for x in 0..SIDE {
            let s = if (x + y) % 2 == 0 { 1i64 } else { -1 };
            links.right[y * SIDE + x] = s.rem_euclid(MOD as i64) as u16;
            links.up[y * SIDE + x] = (-s).rem_euclid(MOD as i64) as u16;
        }
    }
    let mut e = Electric::zero();
    let (l0, e0) = (links.clone(), e.clone());
    mod_step(&mut links, &mut e);
    mod_step(&mut links, &mut e);
    for i in 0..SIDE * SIDE {
        let neg = |v: u16| ((MOD - v as i32) % MOD) as u16;
        assert_eq!(links.right[i], neg(l0.right[i]));
        assert_eq!(links.up[i], neg(l0.up[i]));
    }
    assert_eq!(e, e0);
}

/// The modular step is a permutation of the finite state: `mod_unstep`
/// inverts `mod_step` exactly.
#[test]
fn the_modular_step_is_invertible() {
    let mut s = 0x1234_5678u64;
    let mut rnd = || {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((s >> 33) % MOD as u64) as u16
    };
    let mut l = Links::zero();
    let mut v = Electric::zero();
    for i in 0..SIDE * SIDE {
        l.right[i] = rnd();
        l.up[i] = rnd();
        v.right[i] = rnd() as i32;
        v.up[i] = rnd() as i32;
    }
    let (l0, v0) = (l.clone(), v.clone());
    mod_step(&mut l, &mut v);
    assert!(l != l0 || v != v0, "the step moved nothing");
    mod_unstep(&mut l, &mut v);
    assert_eq!(l, l0);
    assert_eq!(v, v0);
}

/// The catch, measured: `2⁻¹ mod MOD = 32768` is a permutation near
/// `MOD/2`, not a small step — the half of an odd residue jumps half-way
/// around the ring. A one-plaquette bump (balanced energy 32) does not
/// stay a wave: the balanced energy reaches ~1.4e13 after 80 ticks.
#[test]
fn the_modular_pulse_scrambles_through_the_ring() {
    let mut links = Links::zero();
    links.right[128 * SIDE + 128] = 4;
    let mut e = Electric::zero();
    let e0 = mod_energy(&links, &e);
    assert_eq!(e0, 32);
    for _ in 0..80 {
        mod_step(&mut links, &mut e);
    }
    let e80 = mod_energy(&links, &e);
    assert!(
        e80 > 1_000 * e0,
        "the sawtooth should fill the ring, got {}",
        e80
    );
}
