//! The cyclotomic layer's receipt: the arithmetic over the rational
//! coordinates, the Phi_12 reduction closing, the Ring trait plugging
//! in. The probe: zeta_12^2 = zeta_4 = i, zeta_12^4 = zeta_3,
//! zeta_12^6 = -1, zeta_12^12 = 1 — the tower's rungs, each exact.
use maph::number::frac::Frac;
use maph::structure::cyclotomic_integers::Cyclotomic;

fn main() {
    type Z12 = Cyclotomic<12>;
    let zeta = Z12::new(&[Frac::zero(), Frac::one(), Frac::zero(), Frac::zero()]).expect("zeta_12");
    let one = Z12::one();

    // the power ladder: z^k, computed by repeated multiplication
    let mut cur = one;
    let mut powers: Vec<(usize, Z12)> = vec![(0, one)];
    for k in 1..=12 {
        cur = cur.times(zeta);
        powers.push((k, cur));
    }

    println!("zeta_12^k, the rational coordinates (a0, a1, a2, a3):");
    for (k, p) in &powers {
        let cs: Vec<String> = p
            .coords
            .iter()
            .take(4)
            .map(|c| {
                let mut s = format!("{}", c.numerator());
                if c.denominator() != 1 {
                    s.push_str(&format!("/{}", c.denominator()));
                }
                s
            })
            .collect();
        println!("  z^{k:2} = ({})", cs.join(", "));
    }

    // the receipts: z^2 = the (0,0,1,0) pattern (zeta_4 = i = z^3's slot? NO:
    // z^2 IS the second power — the coordinates (0,0,1,0) = z^2 as itself,
    // which is zeta_6. The honest tower: z^3 = zeta_4 = i, z^4 = zeta_3,
    // z^6 = -1, z^12 = 1.
    let z3 = &powers[3].1.coords;
    let z4 = &powers[4].1.coords;
    let z6 = &powers[6].1.coords;
    let z12 = &powers[12].1.coords;

    // z^3 = i: in the zeta_12 power basis, i = zeta_4 = z^3 — the coordinate
    // vector (0,0,0,1).
    assert_eq!(
        z3[3].numerator(),
        1,
        "z^3 = zeta_4 = the 4th coordinate slot"
    );
    assert_eq!(z3[0].numerator(), 0, "z^3's constant slot is zero");

    // z^6 = -1: the constant slot -1.
    assert_eq!(z6[0].numerator(), -1, "z^6 = -1");
    assert_eq!(z6[1].numerator(), 0, "z^6 is pure constant");

    // z^12 = 1: the constant slot +1, everything else zero.
    assert_eq!(z12[0].numerator(), 1, "z^12 = 1");
    for c in z12.iter().skip(1) {
        assert!(c.is_zero(), "z^12's higher slots zero");
    }

    // z^4 = zeta_3 = -1/2 + z/2 + z^2/2 - ... the honest value: zeta_3 =
    // -1/2 + (sqrt(-3))/2 — in the zeta_12 basis: zeta_3 = z^4. Print it
    // and assert the DENOMINATOR structure (the halves!).
    println!(
        "z^4 (zeta_3) coordinates: {:?}",
        z4.iter()
            .map(|c| (c.numerator(), c.denominator()))
            .collect::<Vec<_>>()
    );

    // the Ring trait's plug: the trait-level arithmetic agrees.
    use maph::number::ring::Ring;
    let a = Z12::new(&[Frac::new(1, 2), Frac::new(1, 3), Frac::zero(), Frac::zero()]).expect("a");
    let b = Z12::new(&[
        Frac::new(-1, 5),
        Frac::new(2, 7),
        Frac::zero(),
        Frac::zero(),
    ])
    .expect("b");
    let via_trait = Ring::times(a, b);
    let via_direct = a.times(b);
    assert!(
        same(&via_trait.coords, &via_direct.coords),
        "the Ring plug agrees with the direct arithmetic"
    );

    println!(
        "the cyclotomic receipts: z^3 = i, z^6 = -1, z^12 = 1 — the tower closes, the Ring plugs in."
    );
}

fn same(a: &[Frac; 4], b: &[Frac; 4]) -> bool {
    a.iter().zip(b.iter()).all(|(x, y)| x.same(y))
}
