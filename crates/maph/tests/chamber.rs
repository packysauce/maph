use maph::pipeline::chamber::*;
use maph::pipeline::link::*;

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
            println!("t={:2} energy {:6} rmax {:3} active {:5} row128:{}", t, en, rmax, active, row);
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
        println!("lump {:?} energy {} sites {} q {} at ({},{})", l.kind, l.energy, l.sites, l.net_charge, l.x, l.y);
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
    println!("dipole 300 steps: worst charge err {} worst energy drift {} / {}", worst_charge, worst_energy, e0);
    let lumps = census(&links, &e);
    println!("after 300: {} lumps", lumps.len());
    for l in lumps.iter().take(5) {
        println!("  {:?} energy {} sites {} q {} at ({},{})", l.kind, l.energy, l.sites, l.net_charge, l.x, l.y);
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
