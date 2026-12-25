//! The trit's Gauss sum — the Eisenstein discriminant check.
//!
//! g = Σ_k χ(k) ζ₃^k = ζ₃ − ζ₃² over the QR character of (Z/3)×, and
//! g² = −3: the Eisenstein discriminant. The trit's phase arithmetic
//! is complex (the Eisenstein integers); the binary's ±1 is real.
//!
//! Every operation below is a `const fn` — the check itself can run
//! at compile time.

use maph::gauss::{Elem, Root};

fn main() {
    let mut g = Elem::<Root<3>>::zero();
    for k in 1..3usize {
        // chi: 1 is a QR in (Z/3)×, 2 is not
        let chi: i64 = if k == 1 { 1 } else { -1 };
        let term = Elem::<Root<3>>::root(k).scale(chi);
        g = g.add(&term);
    }
    let g2 = g.multiply(&g);
    // g^2 = -3 exactly, as a rational — the Eisenstein discriminant
    let exact = g2.as_rational();
    println!("g^2 (exact, rational part) = {:?}", exact);
    println!("|g|^2 (the modulus) = {:?}", g.squared_modulus());
    assert_eq!(
        exact,
        Some(-3),
        "the trit's Gauss sum must square to the Eisenstein discriminant"
    );
    // and the compile-time version of the same fact
    const G2_IS_NEG3: Option<i64> = {
        let mut g = Elem::<Root<3>>::zero();
        let mut k = 1usize;
        while k < 3 {
            let chi: i64 = if k == 1 { 1 } else { -1 };
            g = g.add(&Elem::<Root<3>>::root(k).scale(chi));
            k += 1;
        }
        g.multiply(&g).as_rational()
    };
    const _: () = assert!(
        matches!(G2_IS_NEG3, Some(-3)),
        "the compile-time trit verdict"
    );
    println!(
        "verdict (also proven at compile time): the trit's Gauss sum \
         squares to -3 — the Eisenstein discriminant D = -3. The trit \
         is the complex level of the tower; the binary's ±1 phase group \
         is the real level."
    );
}
