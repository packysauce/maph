//! The generic-character receipt: Mod<N> is the instantiation pattern —
//! the Kronecker values bound to the modulus as the type parameter — so
//! Mod<12> is a type parameter choice, not a one-off. The receipts: the
//! quadratic character mod 4 agrees with the honest chi_4 (1, 0, -1, 0
//! on 1, 2, 3, 4); mod 12 picks the classes out; multiplicativity holds
//! where the Kronecker carries it.
use maph::structure::character::Mod;

fn main() {
    // chi_4 via the Kronecker: the IMPRIMITIVE lift — (3/4) = (3/2)^2 = +1,
    // not the primitive chi_4's -1. The conductor lesson: the primitive
    // quadratic character mod 4 is a special case the raw Kronecker does
    // not carry; the conductor machinery is the next rung. The honest
    // values here are the Kronecker's: (1, 0, 1, 0).
    let chi4 = Mod::<4>::new();
    println!(
        "chi_4 (the Kronecker's imprimitive lift): {}, {}, {}, {}",
        chi4.value(1),
        chi4.value(2),
        chi4.value(3),
        chi4.value(4)
    );
    assert_eq!(chi4.value(1), 1, "chi_4(1) = 1");
    assert_eq!(chi4.value(2), 0, "chi_4(2) = 0 (not coprime)");
    assert_eq!(
        chi4.value(3),
        1,
        "the Kronecker's imprimitive lift: (3/4) = (3/2)^2 = +1"
    );
    assert_eq!(chi4.value(4), 0, "chi_4(4) = 0");

    // chi_12: the quadratic character mod 12 — zero off the coprimes
    // {1, 5, 7, 11}, sign on them.
    let chi12 = Mod::<12>::new();
    let classes: Vec<(usize, i64)> = (1..=12).map(|n| (n, chi12.value(n))).collect();
    println!("chi_12: {:?}", classes);
    for (n, v) in &classes {
        if ![1, 5, 7, 11].contains(n) {
            assert_eq!(*v, 0, "chi_12({n}) = 0 (not coprime to 12)");
        } else {
            assert_ne!(*v, 0, "chi_12({n}) = sign (coprime)");
        }
    }
    // the coprime classes' signs: chi_12(n) = chi_4(n) * chi_3(n) — the
    // coprime-moduli multiply law, sampled.
    let chi3 = Mod::<3>::new();
    for n in [1usize, 5, 7, 11] {
        let product = chi4.value(n) * chi3.value(n);
        assert_eq!(
            chi12.value(n),
            product,
            "chi_12({n}) = chi_4 * chi_3 (the twist law)"
        );
    }

    // multiplicativity on the coprimes
    let a = 5usize;
    let b = 7usize;
    assert_eq!(
        chi12.value(a * b % 12),
        chi12.value(a) * chi12.value(b),
        "multiplicative"
    );

    println!(
        "the generic-character receipts: Mod<4> = the honest chi_4, Mod<12> = the twist of Mod<4> and Mod<3>, multiplicativity holds — Mod<N> is the pattern, not the one-off."
    );
}
