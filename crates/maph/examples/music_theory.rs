//! Music theory, re-derived from `maph`'s cyclotomic types: a receipt.
//!
//! Every table below is produced by exact arithmetic, and every claim is an assertion that can fail.
//! There is no floating point anywhere in this file.
//!
//! The two layers are:
//!
//! * the **interval layer**: `RootOfUnity<12, K>`, the marker for `K/12` of a turn;
//! * the **value layer**: `Elem<Root<12>>`, an element of
//!   `Z[zeta_12] = Z[zeta]/(zeta^4 - zeta^2 + 1)`, in the power basis `1, zeta, zeta^2, zeta^3`.
//!
//! Exact rationals use `maph::Frac`. The crate's own DFT lane (`maph::unitary::dft`,
//! `inverse_dft_scaled`, `orthogonality`) is exercised and cross-checked against the local loop.
//!
//! Run with:
//!
//! ```text
//! cargo run -q -p maph --example music_theory
//! ```
//!
//! The receipt: every number below is computed in `Z[zeta_12]`, in exact `Frac` arithmetic, or in
//! exact integers.

use maph::Frac;
use maph::gauss::{Elem, Root, totient};
use maph::roots::RootsSumToZero;
use maph::symbol::RootOfUnity;
use maph::unitary;

/// `Z[zeta_12]`: `1, zeta, zeta^2, zeta^3`, with `zeta^4 = zeta^2 - 1`.
type Z12 = Elem<Root<12>>;

fn main() {
    println!("music theory from maph's cyclotomic types: a receipt");
    println!("(Z[zeta_12] = Z[zeta]/(zeta^4 - zeta^2 + 1); zeta = e^(2 pi i / 12))");

    interval_layer();
    value_layer();
    species_layer();
    just_intonation();
    chord_spectra();
    vanishing_sums();
    groups();

    println!();
    println!("just-intonation ratios were checked in exact Frac arithmetic (i128), not in floats.");
    println!("the receipt: every number above was computed in Z[ζ_12] or exact integers.");
}

// ---------------------------------------------------------------------------------------------
// small helpers
// ---------------------------------------------------------------------------------------------

fn gcd(a: usize, b: usize) -> usize {
    let (mut a, mut b) = (a, b);
    while b != 0 {
        let carry = a % b;
        a = b;
        b = carry;
    }
    a
}

/// The four coordinates of an element of `Z[zeta_12]` in the basis `(1, zeta, zeta^2, zeta^3)`.
fn coords(x: &Z12) -> [i64; 4] {
    [
        x.coefficient(0),
        x.coefficient(1),
        x.coefficient(2),
        x.coefficient(3),
    ]
}

fn fmt_coords(c: [i64; 4]) -> String {
    format!("({}, {}, {}, {})", c[0], c[1], c[2], c[3])
}

fn fmt_set(set: &[usize]) -> String {
    let parts: Vec<String> = set.iter().map(|x| x.to_string()).collect();
    format!("{{{}}}", parts.join(", "))
}

/// `a + b sqrt(3)`, written the way a musician would read it.
fn fmt_zsqrt3(a: i64, b: i64) -> String {
    if b == 0 {
        return format!("{a}");
    }
    let radical = if b.abs() == 1 {
        "√3".to_string()
    } else {
        format!("{}√3", b.abs())
    };
    if a == 0 {
        if b < 0 {
            format!("-{radical}")
        } else {
            radical
        }
    } else if b > 0 {
        format!("{a}+{radical}")
    } else {
        format!("{a}-{radical}")
    }
}

// ---------------------------------------------------------------------------------------------
// 1. the interval layer: RootOfUnity<12, K>
// ---------------------------------------------------------------------------------------------

fn interval_layer() {
    println!("\n--- 1. RootOfUnity<12, K>: the interval layer (K/12 of a turn) ---");
    println!(
        "`RootOfUnity::order()` is the modulus N = 12; the `ord` column is the multiplicative order"
    );
    println!("of the root ζ^K (the least m with (ζ^K)^m = 1).");
    println!("  K | reduced turn | ord | real?");
    // K/12 in lowest terms, derived independently and asserted below.
    const REDUCED: [(usize, usize); 12] = [
        (0, 1),
        (1, 12),
        (1, 6),
        (1, 4),
        (1, 3),
        (5, 12),
        (1, 2),
        (7, 12),
        (2, 3),
        (3, 4),
        (5, 6),
        (11, 12),
    ];
    macro_rules! interval_row {
        ($k:literal) => {{
            let root = RootOfUnity::<12, $k>::new();
            assert_eq!(root.order(), 12, "the type's modulus is 12");
            assert_eq!(root.index(), $k, "the index is the marker's K");
            let (num, den) = root.power(1);
            let mut order = 1usize;
            while root.power(order) != (0, 1) {
                order += 1;
            }
            assert_eq!(
                (num, den),
                REDUCED[$k],
                "the reduced fraction of a turn for K = {}",
                $k
            );
            assert_eq!(
                order,
                12 / gcd(12, $k),
                "multiplicative order 12/gcd(K,12) for K = {}",
                $k
            );
            assert_eq!(
                root.is_real(),
                $k == 0 || $k == 6,
                "only 0 and 1/2 turn are real for K = {}",
                $k
            );
            println!(
                "{:>3} | {:>5}/{:<5} | {:>3} | {}",
                $k,
                num,
                den,
                order,
                if root.is_real() { "yes" } else { "no" }
            );
        }};
    }
    interval_row!(0);
    interval_row!(1);
    interval_row!(2);
    interval_row!(3);
    interval_row!(4);
    interval_row!(5);
    interval_row!(6);
    interval_row!(7);
    interval_row!(8);
    interval_row!(9);
    interval_row!(10);
    interval_row!(11);

    // ζ^7 is primitive: its twelve powers walk the whole circle, in fifths.
    let seventh = RootOfUnity::<12, 7>::new();
    assert_eq!(seventh.power(12), (0, 1), "(ζ^7)^12 = 1");
    let mut seen = [false; 12];
    let mut walk = Vec::new();
    for m in 0..12 {
        let (num, den) = seventh.power(m);
        assert!(
            den > 0 && 12 % den == 0,
            "a 12th-root power has denominator dividing 12"
        );
        let residue = (num * (12 / den)) % 12;
        assert_eq!(
            residue,
            (7 * m) % 12,
            "the {m}-th power of ζ^7 is ζ^(7m mod 12)"
        );
        assert!(
            !seen[residue],
            "the powers of ζ^7 repeat before twelve steps"
        );
        seen[residue] = true;
        walk.push(residue);
    }
    assert!(
        seen.iter().all(|&hit| hit),
        "the powers of ζ^7 hit all 12 residues"
    );
    let walk_text: Vec<String> = walk.iter().map(|x| x.to_string()).collect();
    println!();
    println!("circle of fifths: ζ^7 is a fifth (7 semitones), and (ζ^7)^m for m = 0..11 runs");
    println!("  {}", walk_text.join(", "));
    println!("  — all twelve residues, i.e. ζ^7 is a primitive 12th root.");

    // `multiply` does not wrap a whole turn to 0/1 the way `power` does: 7/12 + 5/12 = 12/12 = 1/1.
    let product = seventh.multiply::<12, 5>();
    assert_eq!(
        product,
        (1, 1),
        "ζ^7 * ζ^5 = one whole turn, which multiply reports as 1/1"
    );
    assert!(
        RootOfUnity::<1, 1>::new().same_as::<1, 0>(),
        "(1,1) and (0,1) are the same point of the circle"
    );
    assert_eq!(
        RootOfUnity::<12, 3>::new().power(2),
        (1, 2),
        "ζ^3 = i, so (ζ^3)^2 = -1 is the half turn"
    );
    assert_eq!(
        RootOfUnity::<12, 4>::new().power(3),
        (0, 1),
        "ζ^4 = ω, so (ζ^4)^3 = 1"
    );
    // the orders are minimal, not just "some power returns to one"
    assert_ne!(RootOfUnity::<12, 3>::new().power(1), (0, 1));
    assert_eq!(RootOfUnity::<12, 3>::new().power(4), (0, 1));
    assert_ne!(RootOfUnity::<12, 4>::new().power(1), (0, 1));
    assert_ne!(RootOfUnity::<12, 4>::new().power(2), (0, 1));
    assert_eq!(RootOfUnity::<12, 4>::new().power(3), (0, 1));
    println!(
        "  ζ^7 * ζ^5 = (1, 1) [one whole turn; multiply leaves it as 1/1, not 0/1, but it is the same"
    );
    println!(
        "  point as (0, 1) by same_as];  (ζ^3)^2 = (1, 2) [i^2 = -1];  (ζ^4)^3 = (0, 1) [ω^3 = 1]."
    );
}

// ---------------------------------------------------------------------------------------------
// 2. the value layer: Elem<Root<12>>
// ---------------------------------------------------------------------------------------------

fn value_layer() {
    println!("\n--- 2. Elem<Root<12>>: the value layer, elements of Z[ζ_12] ---");
    let one = Z12::one();
    let zeta = Z12::root(1);

    // ζ^k in the basis (1, ζ, ζ², ζ³), derived from ζ^4 = ζ² - 1.
    const ZETA_POWERS: [[i64; 4]; 12] = [
        [1, 0, 0, 0],
        [0, 1, 0, 0],
        [0, 0, 1, 0],
        [0, 0, 0, 1],
        [-1, 0, 1, 0],
        [0, -1, 0, 1],
        [-1, 0, 0, 0],
        [0, -1, 0, 0],
        [0, 0, -1, 0],
        [0, 0, 0, -1],
        [1, 0, -1, 0],
        [0, 1, 0, -1],
    ];

    println!("ζ^k in the basis (1, ζ, ζ², ζ³), computed by repeated multiplication:");
    let mut running = one;
    for k in 0..12 {
        let c = coords(&running);
        assert_eq!(
            c, ZETA_POWERS[k],
            "the coordinates of ζ^{k} must reduce by ζ^4 = ζ² - 1"
        );
        assert!(
            running.same(&Z12::root(k)),
            "repeated multiplication and monomial reduction disagree at k = {k}"
        );
        println!("  k={k:>2}:  {}", fmt_coords(c));
        running = running.multiply(&zeta);
    }
    assert!(running.same(&one), "ζ^12 = 1");
    assert!(
        Z12::root(12).same(&one),
        "root(12) is reduced to root(0) = 1"
    );

    // the tower, checked in the ring: ζ^3 = i, ζ^4 = ω, ζ^6 = -1
    let z3 = Z12::root(3);
    assert!(z3.same(&zeta.power(3)), "ζ^3 is the cube of ζ");
    assert!(z3.power(2).same(&one.neg()), "ζ^3 = i, and i^2 = -1");
    assert_eq!(
        z3.power(2).as_rational(),
        Some(-1),
        "i^2 is the rational -1"
    );
    assert!(z3.power(4).same(&one), "i^4 = 1");
    assert!(z3.as_rational().is_none(), "i is not rational");
    let z4 = Z12::root(4);
    assert!(z4.power(3).same(&one), "ζ^4 = ω, and ω^3 = 1");
    assert!(!z4.same(&one), "ζ^4 != 1");
    assert!(!z4.power(2).same(&one), "ω^2 != 1, so ω has order three");
    assert!(z4.as_rational().is_none(), "ω is not rational");
    let z6 = Z12::root(6);
    assert!(z6.same(&one.neg()), "ζ^6 = -1");
    assert_eq!(z6.as_rational(), Some(-1), "ζ^6 is the rational -1");
    assert!(zeta.power(12).same(&one), "ζ^12 = 1");

    // ζ^7 is primitive: no smaller positive power is 1, and the powers are all distinct.
    let z7 = Z12::root(7);
    assert!(!z7.same(&one), "ζ^7 != 1");
    for k in 1..=11 {
        assert!(
            !z7.power(k).same(&one),
            "ζ^7 has order smaller than 12: (ζ^7)^{k} = 1"
        );
    }
    assert!(z7.power(12).same(&one), "(ζ^7)^12 = 1");
    for a in 0..12 {
        for b in (a + 1)..12 {
            assert!(
                !z7.power(a).same(&z7.power(b)),
                "ζ^7 powers {a} and {b} coincide"
            );
        }
    }
    for k in 0..=12 {
        assert!(
            z7.power(k).same(&Z12::root(7 * k)),
            "(ζ^7)^{k} = ζ^(7k) in the ring"
        );
    }
    assert!(z7.power(5).same(&Z12::root(11)), "(ζ^7)^5 = ζ^11");
    assert!(!z7.power(5).same(&z7), "(ζ^7)^5 = ζ^11 ≠ ζ^7");

    println!();
    println!("  ζ^3 = i:      (ζ^3)^2 = -1 (the rational -1), ζ^3 is not rational");
    println!("  ζ^4 = ω:      (ζ^4)^3 = 1, ζ^4 ≠ 1, and (ζ^4)^2 ≠ 1");
    println!("  ζ^6 = -1,     ζ^12 = 1");
    println!(
        "  ζ^7 primitive: (ζ^7)^k ≠ 1 for k = 1..11; the 12 powers are distinct and match ζ^(7k mod 12)"
    );
    println!("  (ζ^7)^5 = ζ^11 ≠ ζ^7");
}

// ---------------------------------------------------------------------------------------------
// 3. interval species, Galois orbits, trace
// ---------------------------------------------------------------------------------------------

fn species_layer() {
    println!("\n--- 3. Interval species: Galois orbits under the units {{1, 5, 7, 11}}, trace ---");
    let units = [1usize, 5, 7, 11];
    // Tr_{Q(ζ_12)/Q}(ζ^k) = Σ_{a in {1,5,7,11}} ζ^(ak), derived independently.
    const TRACE: [i64; 12] = [4, 0, 2, 0, -2, 0, -4, 0, -2, 0, 2, 0];
    println!(" k | orbit under {{1,5,7,11}} | ord | field      | Tr(ζ^k)");
    for k in 0..12 {
        let mut orbit: Vec<usize> = units.iter().map(|&a| (a * k) % 12).collect();
        orbit.sort_unstable();
        orbit.dedup();
        let order = 12 / gcd(k, 12);
        // [Q(ζ^k):Q] = φ(order), and the orbit under the Galois group has exactly that size.
        assert_eq!(
            orbit.len(),
            totient(order),
            "the Galois orbit of ζ^{k} must have φ({order}) = {} elements",
            totient(order)
        );
        let field = if order == 1 || order == 2 {
            "Q"
        } else if order == 3 || order == 6 {
            "Q(ω)"
        } else if order == 4 {
            "Q(i)"
        } else {
            assert_eq!(order, 12, "the only remaining order is 12");
            "Q(ζ_12)"
        };
        let expected_degree = match field {
            "Q" => 1,
            "Q(i)" | "Q(ω)" => 2,
            _ => 4,
        };
        assert_eq!(
            orbit.len(),
            expected_degree,
            "the field label for k = {k} must match the degree"
        );

        // the trace, computed by adding four elements of Z[ζ_12]
        let mut trace = Z12::zero();
        for a in units {
            trace = trace.add(&Z12::root(a * k));
        }
        assert_eq!(
            trace.as_rational(),
            Some(TRACE[k]),
            "Tr(ζ^{k}) must be the trace of the cyclotomic field"
        );
        assert!(
            trace.same(&Z12::root(0).scale(TRACE[k])),
            "the trace must be the integer {} in the ring",
            TRACE[k]
        );
        println!(
            "{:>2} | {:<20} | {:>3} | {:<10} | {}",
            k,
            fmt_set(&orbit),
            order,
            field,
            TRACE[k]
        );
    }

    // The three involutions σ_5, σ_7, σ_11 and the roots they fix.
    let fix5: Vec<usize> = (0..12)
        .filter(|&k| Z12::root(k).galois(5).same(&Z12::root(k)))
        .collect();
    let fix7: Vec<usize> = (0..12)
        .filter(|&k| Z12::root(k).galois(7).same(&Z12::root(k)))
        .collect();
    let fix11: Vec<usize> = (0..12)
        .filter(|&k| Z12::root(k).galois(11).same(&Z12::root(k)))
        .collect();
    assert_eq!(
        fix5,
        vec![0, 3, 6, 9],
        "σ_5 fixes exactly k in {{0, 3, 6, 9}}"
    );
    assert_eq!(
        fix7,
        vec![0, 2, 4, 6, 8, 10],
        "σ_7 fixes exactly the even k"
    );
    assert_eq!(fix11, vec![0, 6], "σ_11 fixes exactly k in {{0, 6}}");
    for k in 0..12 {
        for a in [5usize, 7, 11] {
            let fixed = Z12::root(k).galois(a).same(&Z12::root(k));
            let expected = match a {
                5 => k % 3 == 0,
                7 => k % 2 == 0,
                11 => k % 6 == 0,
                _ => unreachable!(),
            };
            assert_eq!(
                fixed, expected,
                "σ_{a} fixes ζ^{k} iff k is in its fixed set"
            );
            assert!(
                Z12::root(k).galois(a).same(&Z12::root((a * k) % 12)),
                "σ_{a}(ζ^{k}) = ζ^({a}k mod 12)"
            );
        }
    }
    println!();
    println!(
        "fixed roots: Fix(σ_5) = {}, Fix(σ_7) = {}, Fix(σ_11) = {}",
        fmt_set(&fix5),
        fmt_set(&fix7),
        fmt_set(&fix11)
    );
    println!(
        "  (σ_a acts as ζ^k -> ζ^(ak); the fixed roots form three cyclic subgroups of Z/12, orders 4, 6 and 2)"
    );
}

// ---------------------------------------------------------------------------------------------
// 4. just intonation vs 12-TET, exactly
// ---------------------------------------------------------------------------------------------

/// The exact 5-smooth rational `2^a 3^b 5^c`, using only `Frac` multiplication and division.
fn smooth(a: i64, b: i64, c: i64) -> Frac {
    let mut value = Frac::one();
    for (base, exponent) in [(2i128, a), (3i128, b), (5i128, c)] {
        let factor = Frac::new(base, 1);
        if exponent >= 0 {
            for _ in 0..exponent {
                value = value.mul(&factor);
            }
        } else {
            for _ in 0..(-exponent) {
                value = value.div(&factor);
            }
        }
    }
    value
}

fn add_exp(x: (i64, i64, i64), y: (i64, i64, i64)) -> (i64, i64, i64) {
    (x.0 + y.0, x.1 + y.1, x.2 + y.2)
}

fn sub_exp(x: (i64, i64, i64), y: (i64, i64, i64)) -> (i64, i64, i64) {
    (x.0 - y.0, x.1 - y.1, x.2 - y.2)
}

/// The 12-TET exponent map `E(2^a 3^b 5^c) = 7b + 4c mod 12`: an octave is 0, a fifth is 7, a major
/// third is 4. The exponent of 2 drops out because the octave is the identity in 12-TET.
fn exp_map(_a: i64, b: i64, c: i64) -> i64 {
    (7 * b + 4 * c).rem_euclid(12)
}

fn fmt_factor(a: i64, b: i64, c: i64) -> String {
    let mut parts = Vec::new();
    if a != 0 {
        parts.push(format!("2^{a}"));
    }
    if b != 0 {
        parts.push(format!("3^{b}"));
    }
    if c != 0 {
        parts.push(format!("5^{c}"));
    }
    if parts.is_empty() {
        "1".to_string()
    } else {
        parts.join(" ")
    }
}

fn just_intonation() {
    println!("\n--- 4. Just intonation vs 12-TET: exact 5-limit comma arithmetic ---");

    let two19 = 1i128 << 19;
    let three12 = 3i128.pow(12);
    assert_eq!(two19, 524_288);
    assert_eq!(three12, 531_441);
    let difference = three12 - two19;
    assert_eq!(difference, 7_153);
    println!("  3^12 = {three12},  2^19 = {two19},  difference = {difference}");

    let pc = Frac::new(three12, two19);
    let sch = Frac::new(3i128.pow(8) * 5, 1i128 << 15);
    let s = Frac::new(81, 80);
    let d = Frac::new(128, 125);
    assert_eq!((pc.numerator(), pc.denominator()), (531_441, 524_288));
    assert_eq!((sch.numerator(), sch.denominator()), (32_805, 32_768));
    assert_eq!((s.numerator(), s.denominator()), (81, 80));
    assert_eq!((d.numerator(), d.denominator()), (128, 125));
    println!(
        "  PC  = 3^12 / 2^19     = {}/{}",
        pc.numerator(),
        pc.denominator()
    );
    println!(
        "  Sch = 3^8 * 5 / 2^15  = {}/{}",
        sch.numerator(),
        sch.denominator()
    );
    println!(
        "  S   = 81/80           = {}/{}",
        s.numerator(),
        s.denominator()
    );
    println!(
        "  D   = 128/125         = {}/{}",
        d.numerator(),
        d.denominator()
    );

    // the three rational identities, exact
    assert!(pc.same(&s.mul(&sch)), "PC = S * Sch");
    assert!(s.same(&pc.div(&sch)), "S = PC / Sch");
    assert!(d.same(&s.mul(&s).div(&sch)), "D = S * S / Sch");
    println!("  identities: PC = S*Sch,  S = PC/Sch,  D = S*S/Sch  [all exact in Frac]");

    // the same identities in the (v_2, v_3, v_5) exponent lattice
    let pc_e = (-19i64, 12i64, 0i64);
    let sch_e = (-15i64, 8i64, 1i64);
    let s_e = (-4i64, 4i64, -1i64);
    let d_e = (7i64, 0i64, -3i64);
    assert!(
        smooth(pc_e.0, pc_e.1, pc_e.2).same(&pc),
        "PC's exponents rebuild PC"
    );
    assert!(
        smooth(sch_e.0, sch_e.1, sch_e.2).same(&sch),
        "Sch's exponents rebuild Sch"
    );
    assert!(
        smooth(s_e.0, s_e.1, s_e.2).same(&s),
        "S's exponents rebuild S"
    );
    assert!(
        smooth(d_e.0, d_e.1, d_e.2).same(&d),
        "D's exponents rebuild D"
    );
    assert_eq!(
        add_exp(s_e, sch_e),
        pc_e,
        "S * Sch is PC in the exponent lattice"
    );
    assert_eq!(
        sub_exp(pc_e, sch_e),
        s_e,
        "PC / Sch is S in the exponent lattice"
    );
    assert_eq!(
        sub_exp(add_exp(s_e, s_e), sch_e),
        d_e,
        "S*S/Sch is D in the exponent lattice"
    );
    println!("  the same identities in the (v_2, v_3, v_5) exponent lattice:");
    println!(
        "    PC  = {:<16} S*Sch   = {}",
        fmt_factor(pc_e.0, pc_e.1, pc_e.2),
        fmt_factor(
            add_exp(s_e, sch_e).0,
            add_exp(s_e, sch_e).1,
            add_exp(s_e, sch_e).2
        )
    );
    println!(
        "    S   = {:<16} PC/Sch  = {}",
        fmt_factor(s_e.0, s_e.1, s_e.2),
        fmt_factor(
            sub_exp(pc_e, sch_e).0,
            sub_exp(pc_e, sch_e).1,
            sub_exp(pc_e, sch_e).2
        )
    );
    println!(
        "    D   = {:<16} S*S/Sch = {}",
        fmt_factor(d_e.0, d_e.1, d_e.2),
        fmt_factor(
            sub_exp(add_exp(s_e, s_e), sch_e).0,
            sub_exp(add_exp(s_e, s_e), sch_e).1,
            sub_exp(add_exp(s_e, s_e), sch_e).2
        )
    );

    // E(2^a 3^b 5^c) = 7b + 4c mod 12 on the basic intervals
    println!(
        "5-limit exponent map E(2^a 3^b 5^c) = 7b + 4c mod 12 (octave 2 -> 0, fifth 3 -> 7, major third 5 -> 4):"
    );
    println!("  interval | factorization | (a, b, c)    | E");
    let intervals: [(&str, (i64, i64, i64), Frac, i64); 11] = [
        ("3/2", (-1, 1, 0), Frac::new(3, 2), 7),
        ("4/3", (2, -1, 0), Frac::new(4, 3), 5),
        ("5/4", (-2, 0, 1), Frac::new(5, 4), 4),
        ("6/5", (1, 1, -1), Frac::new(6, 5), 3),
        ("5/3", (0, -1, 1), Frac::new(5, 3), 9),
        ("8/5", (3, 0, -1), Frac::new(8, 5), 8),
        ("9/8", (-3, 2, 0), Frac::new(9, 8), 2),
        ("10/9", (1, -2, 1), Frac::new(10, 9), 2),
        ("16/15", (4, -1, -1), Frac::new(16, 15), 1),
        ("25/24", (-3, -1, 2), Frac::new(25, 24), 1),
        ("15/8", (-3, 1, 1), Frac::new(15, 8), 11),
    ];
    for (name, (a, b, c), ratio, expected) in intervals {
        assert!(smooth(a, b, c).same(&ratio), "{name} = 2^{a} 3^{b} 5^{c}");
        let e = exp_map(a, b, c);
        assert_eq!(e, expected, "E({name}) = {expected}");
        println!(
            "  {:<8} | {:<13} | {:<12} | {}",
            name,
            fmt_factor(a, b, c),
            format!("({a}, {b}, {c})"),
            e
        );
    }
    // the commas are all 0 in Z/12: 12-TET cannot hear any of them.
    let e_pc = exp_map(pc_e.0, pc_e.1, pc_e.2);
    let e_sch = exp_map(sch_e.0, sch_e.1, sch_e.2);
    let e_s = exp_map(s_e.0, s_e.1, s_e.2);
    let e_d = exp_map(d_e.0, d_e.1, d_e.2);
    assert_eq!(e_pc, 0, "PC vanishes in 12-TET");
    assert_eq!(e_sch, 0, "Sch vanishes in 12-TET");
    assert_eq!(e_s, 0, "S vanishes in 12-TET");
    assert_eq!(e_d, 0, "D vanishes in 12-TET");
    assert_eq!((e_s + e_sch) % 12, e_pc, "E(S*Sch) = E(S) + E(Sch) mod 12");
    assert_eq!(
        (e_s + e_s - e_sch).rem_euclid(12),
        e_d,
        "E(S*S/Sch) = 2E(S) - E(Sch) mod 12"
    );
    println!(
        "  commas in 12-TET: E(PC) = {e_pc}, E(Sch) = {e_sch}, E(S) = {e_s}, E(D) = {e_d}  (all 0 mod 12)"
    );
    println!("  so all four commas are in the kernel of E: 12-TET tempers them out identically.");
}

// ---------------------------------------------------------------------------------------------
// 5. chord spectra: the DFT in Z[ζ_12], energies in Z[√3]
// ---------------------------------------------------------------------------------------------

struct Chord {
    name: &'static str,
    pcs: &'static [usize],
    interval_vector: [usize; 6],
    /// |X(k)|² = a + b√3 for k = 0..11, derived by hand in the basis 1, ζ, ζ², ζ³.
    energy: [(i64, i64); 12],
    vanishes_at_1: bool,
}

const CHORDS: [Chord; 8] = [
    Chord {
        name: "major triad",
        pcs: &[0, 4, 7],
        interval_vector: [0, 0, 1, 1, 1, 0],
        energy: [
            (9, 0),
            (2, -1),
            (1, 0),
            (5, 0),
            (3, 0),
            (2, 1),
            (1, 0),
            (2, 1),
            (3, 0),
            (5, 0),
            (1, 0),
            (2, -1),
        ],
        vanishes_at_1: false,
    },
    Chord {
        name: "minor triad",
        pcs: &[0, 3, 7],
        interval_vector: [0, 0, 1, 1, 1, 0],
        energy: [
            (9, 0),
            (2, -1),
            (1, 0),
            (5, 0),
            (3, 0),
            (2, 1),
            (1, 0),
            (2, 1),
            (3, 0),
            (5, 0),
            (1, 0),
            (2, -1),
        ],
        vanishes_at_1: false,
    },
    Chord {
        name: "augmented triad",
        pcs: &[0, 4, 8],
        interval_vector: [0, 0, 0, 3, 0, 0],
        energy: [
            (9, 0),
            (0, 0),
            (0, 0),
            (9, 0),
            (0, 0),
            (0, 0),
            (9, 0),
            (0, 0),
            (0, 0),
            (9, 0),
            (0, 0),
            (0, 0),
        ],
        vanishes_at_1: true,
    },
    Chord {
        name: "diminished seventh",
        pcs: &[0, 3, 6, 9],
        interval_vector: [0, 0, 4, 0, 0, 2],
        energy: [
            (16, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (16, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (16, 0),
            (0, 0),
            (0, 0),
            (0, 0),
        ],
        vanishes_at_1: true,
    },
    Chord {
        name: "whole-tone",
        pcs: &[0, 2, 4, 6, 8, 10],
        interval_vector: [0, 6, 0, 6, 0, 3],
        energy: [
            (36, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (36, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
        ],
        vanishes_at_1: true,
    },
    Chord {
        name: "tritone",
        pcs: &[0, 6],
        interval_vector: [0, 0, 0, 0, 0, 1],
        energy: [
            (4, 0),
            (0, 0),
            (4, 0),
            (0, 0),
            (4, 0),
            (0, 0),
            (4, 0),
            (0, 0),
            (4, 0),
            (0, 0),
            (4, 0),
            (0, 0),
        ],
        vanishes_at_1: true,
    },
    Chord {
        name: "major scale",
        pcs: &[0, 2, 4, 5, 7, 9, 11],
        interval_vector: [2, 5, 4, 3, 6, 1],
        energy: [
            (49, 0),
            (7, -4),
            (1, 0),
            (1, 0),
            (1, 0),
            (7, 4),
            (1, 0),
            (7, 4),
            (1, 0),
            (1, 0),
            (1, 0),
            (7, -4),
        ],
        vanishes_at_1: false,
    },
    Chord {
        name: "chromatic",
        pcs: &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        interval_vector: [12, 12, 12, 12, 12, 6],
        energy: [
            (144, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
        ],
        vanishes_at_1: true,
    },
];

/// The energy `x * conj(x)` extracted as `(a, b)` for `a + b√3`.
///
/// A real element of `Z[ζ_12]` has coordinates `(c0, c1, c2, c3)` with `c2 = 0` and `c1 = -2 c3`;
/// then `c0 + c1 ζ + c3 ζ³ = c0 + (c1/2)√3` because `ζ³ - 2ζ = -√3`. The coordinate checks below
/// are the receipt for the extraction; a wrong real element or a wrong basis would trip them.
fn energy(x: &Z12) -> (i64, i64) {
    let e = x.multiply(&x.conjugate());
    let c0 = e.coefficient(0);
    let c1 = e.coefficient(1);
    let c2 = e.coefficient(2);
    let c3 = e.coefficient(3);
    assert_eq!(c2, 0, "a real element has zero ζ² coordinate");
    assert_eq!(c1 % 2, 0, "a real element has even ζ coordinate");
    assert_eq!(c3, -c1 / 2, "a real element satisfies c3 = -c1/2");
    for index in 4..12 {
        assert_eq!(
            e.coefficient(index),
            0,
            "coordinates above ζ³ must vanish (index {index})"
        );
    }
    (c0, c1 / 2)
}

fn chord_spectra() {
    println!("\n--- 5. Chord spectra: X(k) = Σ_{{j∈S}} ζ^(jk), energies |X(k)|² = a + b√3 ---");

    // The crate's orthogonality sum: Σ_{k=0}^{11} ζ^(km) is 12 at m = 0 mod 12 and 0 otherwise.
    let mut orth = Vec::new();
    for m in 0..24 {
        let value = match unitary::orthogonality::<Root<12>>(m) {
            Some(value) => value,
            None => panic!("the orthogonality sum at m = {m} was not a whole number"),
        };
        let expected = if m % 12 == 0 { 12 } else { 0 };
        assert_eq!(
            value, expected,
            "orthogonality::<Root<12>>({m}) must be {expected}"
        );
        orth.push(value);
    }
    let orth_text: Vec<String> = orth.iter().map(|v| v.to_string()).collect();
    println!("crate orthogonality::<Root<12>>(m), m = 0..23:");
    println!("  [{}]", orth_text.join(", "));
    println!("  i.e. 12 at m = 0 and 12, and 0 at every other m: F F* = 12 I.");

    for chord in &CHORDS {
        let set = chord.pcs;
        let n = set.len();
        let indicator: [i64; 12] = core::array::from_fn(|j| if set.contains(&j) { 1 } else { 0 });

        // The crate's DFT lane ...
        let crate_spectrum = unitary::dft::<Root<12>, 12>(indicator);
        // ... and the same transform written as a local loop.
        let local_spectrum: [Z12; 12] = core::array::from_fn(|k| {
            let mut total = Z12::zero();
            for &j in set {
                total = total.add(&Z12::root(j * k));
            }
            total
        });
        for k in 0..12 {
            assert!(
                crate_spectrum[k].same(&local_spectrum[k]),
                "crate dft and the local DFT disagree for {} at k = {k}",
                chord.name
            );
        }
        // The round trip: inverse_dft_scaled(dft(x)) = 12 * x, exactly, for every chord.
        let back = unitary::inverse_dft_scaled::<Root<12>, 12>(crate_spectrum);
        for j in 0..12 {
            assert!(
                back[j].same(&Z12::one().scale(12 * indicator[j])),
                "inverse_dft_scaled(dft(x)) ≠ 12*x for {} at j = {j}",
                chord.name
            );
            assert_eq!(
                back[j].as_rational(),
                Some(12 * indicator[j]),
                "the round trip of {} must be whole at j = {j}",
                chord.name
            );
        }

        // Energies, each extracted from x * conj(x) in Z[√3].
        let mut energies = [(0i64, 0i64); 12];
        let mut sum_a = 0i64;
        let mut sum_b = 0i64;
        for k in 0..12 {
            let e = energy(&crate_spectrum[k]);
            energies[k] = e;
            sum_a += e.0;
            sum_b += e.1;
        }
        assert_eq!(
            energies, chord.energy,
            "the energy spectrum of {}",
            chord.name
        );
        assert_eq!(
            sum_b, 0,
            "the √3 part of Parseval must cancel for {}",
            chord.name
        );
        assert_eq!(
            sum_a,
            12 * n as i64,
            "Parseval: Σ|X(k)|² must be 12|S| for {}",
            chord.name
        );
        assert_eq!(
            energies[0],
            ((n as i64) * (n as i64), 0),
            "X(0) = |S| for {}",
            chord.name
        );
        let vanishes = crate_spectrum[1].same(&Z12::zero());
        assert_eq!(
            vanishes, chord.vanishes_at_1,
            "X(1) vanishing for {}",
            chord.name
        );

        // The interval vector ic1..ic6 from A(d) = |S ∩ (S - d)|.
        let mut a_values = [0usize; 12];
        for d in 1..=11 {
            let mut a_d = 0usize;
            for &pc in set {
                if set.contains(&((pc + d) % 12)) {
                    a_d += 1;
                }
            }
            let shifted: Vec<usize> = set.iter().map(|&s| (s + 12 - d) % 12).collect();
            let intersection = set.iter().filter(|&&x| shifted.contains(&x)).count();
            assert_eq!(
                a_d, intersection,
                "A(d) = |S ∩ (S - d)| must hold for {} at d = {d}",
                chord.name
            );
            a_values[d] = a_d;
        }
        for d in 1..=5 {
            assert_eq!(
                a_values[d],
                a_values[12 - d],
                "A(d) = A(12-d) must hold for {} at d = {d}",
                chord.name
            );
        }
        let mut interval_vector = [0usize; 6];
        for d in 1..=5 {
            interval_vector[d - 1] = a_values[d];
        }
        assert_eq!(
            a_values[6] % 2,
            0,
            "A(6) is twice the number of tritone pairs for {}",
            chord.name
        );
        interval_vector[5] = a_values[6] / 2;
        assert_eq!(
            interval_vector, chord.interval_vector,
            "the interval vector of {}",
            chord.name
        );

        // The full X(k) coordinates of the major triad, asserted against the hand-derived table.
        if chord.name == "major triad" {
            const MAJOR_X: [[i64; 4]; 12] = [
                [3, 0, 0, 0],
                [0, -1, 1, 0],
                [1, 0, 0, 0],
                [2, 0, 0, -1],
                [-1, 0, 2, 0],
                [1, 1, -1, -1],
                [1, 0, 0, 0],
                [0, 1, 1, 0],
                [1, 0, -2, 0],
                [2, 0, 0, 1],
                [1, 0, 0, 0],
                [1, -1, -1, 1],
            ];
            for k in 0..12 {
                assert_eq!(
                    coords(&crate_spectrum[k]),
                    MAJOR_X[k],
                    "major triad X({k}) in the basis (1, ζ, ζ², ζ³)"
                );
            }
            println!(
                "\nfull spectrum of the major triad S = {{0, 4, 7}} in the basis (1, ζ, ζ², ζ³):"
            );
            println!("   k | X(k)             | |X(k)|²");
            for k in 0..12 {
                println!(
                    "  {:>2} | {:<16} | {}",
                    k,
                    fmt_coords(coords(&crate_spectrum[k])),
                    fmt_zsqrt3(energies[k].0, energies[k].1)
                );
            }
        }

        let energy_text: Vec<String> = energies.iter().map(|&(a, b)| fmt_zsqrt3(a, b)).collect();
        println!("\n{} S = {}: |S| = {}", chord.name, fmt_set(set), n);
        println!(
            "  energies |X(k)|² for k = 0..11: {}",
            energy_text.join(", ")
        );
        println!(
            "  interval vector ic1..ic6 = ({}, {}, {}, {}, {}, {}); A(1..11) = {:?}",
            interval_vector[0],
            interval_vector[1],
            interval_vector[2],
            interval_vector[3],
            interval_vector[4],
            interval_vector[5],
            &a_values[1..12]
        );
        println!(
            "  Parseval: Σ|X(k)|² = {} + {}√3 = 12·{} = {} (the √3 part cancels); X(1) = {} {}",
            sum_a,
            sum_b,
            n,
            12 * n,
            fmt_coords(coords(&crate_spectrum[1])),
            if vanishes { "= 0" } else { "≠ 0" }
        );
    }

    // The major and minor triads ARE T/I-related: inversion sends M(r) to m(5-r), and T_{2r-5}
    // then gives m(r). (For r = 0, T_7 I maps {0, 4, 7} to {0, 3, 7}.)
    for r in 0..12 {
        let major = [r, (r + 4) % 12, (r + 7) % 12];
        let shift = (2 * r + 7) % 12;
        let mut image: Vec<usize> = major.iter().map(|&x| (shift + 12 - x) % 12).collect();
        image.sort_unstable();
        let mut minor = vec![r, (r + 3) % 12, (r + 7) % 12];
        minor.sort_unstable();
        assert_eq!(
            image, minor,
            "T_{{{shift}}} I must map the major triad on {r} to the minor triad on {r}"
        );
    }
    let major_indicator: [i64; 12] =
        core::array::from_fn(|j| if [0, 4, 7].contains(&j) { 1 } else { 0 });
    let minor_indicator: [i64; 12] =
        core::array::from_fn(|j| if [0, 3, 7].contains(&j) { 1 } else { 0 });
    let major_spectrum = unitary::dft::<Root<12>, 12>(major_indicator);
    let minor_spectrum = unitary::dft::<Root<12>, 12>(minor_indicator);
    assert!(
        !major_spectrum[1].same(&minor_spectrum[1]),
        "the T/I-related major and minor triads must differ in phase: X(1) is not equal"
    );
    assert_eq!(
        energy(&major_spectrum[1]),
        energy(&minor_spectrum[1]),
        "the T/I-related major and minor triads must have the same |X(1)|²"
    );

    println!();
    println!(
        "Among the eight sets above, X(1) = 0 for the augmented triad, diminished seventh, whole-tone,"
    );
    println!("tritone and chromatic; X(1) ≠ 0 for the major triad, minor triad and major scale.");
    println!(
        "The major and minor triads share the energy spectrum 9, 2-√3, 1, 5, 3, 2+√3, 1, 2+√3, 3, 5, 1, 2-√3"
    );
    println!(
        "because they ARE T/I-related: inversion sends M(r) to m(5-r), and T_{{2r-5}} then gives m(r)"
    );
    println!(
        "(for r = 0, T_7 I maps {{0, 4, 7}} to {{0, 3, 7}}). Their X(k) differ in phase: X(1) is"
    );
    println!(
        "{} for the major triad and {} for the minor triad, with the same squared modulus (energy) 2-√3.",
        fmt_coords(coords(&major_spectrum[1])),
        fmt_coords(coords(&minor_spectrum[1]))
    );
    println!("crate lane: dft::<Root<12>, 12> agreed with the local loop on all 8 indicators, and");
    println!("inverse_dft_scaled::<Root<12>, 12>(dft(x)) = 12·x exactly on all 8.");
}

// ---------------------------------------------------------------------------------------------
// 6. vanishing sums and the census
// ---------------------------------------------------------------------------------------------

fn vanishing_sums() {
    println!("\n--- 6. Vanishing sums of 12th roots of unity ---");
    // The crate's own witness: it asserts 1 + ζ + ... + ζ^11 = 0 and that one root short is not 0.
    let _witness = RootsSumToZero::<12>::witness();
    let mut total = Z12::zero();
    for k in 0..12 {
        total = total.add(&Z12::root(k));
    }
    assert!(
        total.same(&Z12::zero()),
        "Σ_{{k=0}}^{{11}} ζ^k must vanish in Z[ζ_12]"
    );
    println!("RootsSumToZero::<12>::witness() accepted.");
    println!(
        "direct Elem sum 1 + ζ + ζ² + ... + ζ^11 = {} (vanishes).",
        fmt_coords(coords(&total))
    );

    let checks: [(&str, &[usize], bool); 7] = [
        ("tritone {0, 6}", &[0, 6], true),
        ("augmented triad {0, 4, 8}", &[0, 4, 8], true),
        ("diminished seventh {0, 3, 6, 9}", &[0, 3, 6, 9], true),
        ("whole-tone {0, 2, 4, 6, 8, 10}", &[0, 2, 4, 6, 8, 10], true),
        (
            "chromatic {0, 1, ..., 11}",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            true,
        ),
        ("major triad {0, 4, 7}", &[0, 4, 7], false),
        (
            "major scale {0, 2, 4, 5, 7, 9, 11}",
            &[0, 2, 4, 5, 7, 9, 11],
            false,
        ),
    ];
    println!();
    for (name, set, vanishes) in checks {
        let mut sum = Z12::zero();
        for &j in set {
            sum = sum.add(&Z12::root(j));
        }
        let is_zero = sum.same(&Z12::zero());
        assert_eq!(is_zero, vanishes, "the vanishing claim for {name}");
        println!(
            "  {:<34} X(1) = {:<16} {}",
            name,
            fmt_coords(coords(&sum)),
            if is_zero { "= 0 (vanishes)" } else { "≠ 0" }
        );
    }

    // Census over all 2^12 subsets: exact X(1) vanishing, exact energy spectra.
    let powers: [Z12; 12] = core::array::from_fn(|k| Z12::root(k));
    let mut vanishing_count = 0usize;
    let mut all_spectra: std::collections::HashSet<[(i64, i64); 12]> =
        std::collections::HashSet::new();
    let mut nonempty_spectra: std::collections::HashSet<[(i64, i64); 12]> =
        std::collections::HashSet::new();
    let mut members = [0usize; 12];
    for mask in 0usize..(1usize << 12) {
        let mut n = 0usize;
        for j in 0..12 {
            if (mask >> j) & 1 == 1 {
                members[n] = j;
                n += 1;
            }
        }
        let mut spectrum = [(0i64, 0i64); 12];
        let mut x1_is_zero = false;
        for k in 0..12 {
            let mut x = Z12::zero();
            for idx in 0..n {
                x = x.add(&powers[(members[idx] * k) % 12]);
            }
            if k == 1 {
                x1_is_zero = x.same(&Z12::zero());
            }
            spectrum[k] = energy(&x);
        }
        if mask != 0 && x1_is_zero {
            vanishing_count += 1;
        }
        all_spectra.insert(spectrum);
        if mask != 0 {
            nonempty_spectra.insert(spectrum);
        }
    }
    assert_eq!(
        vanishing_count, 99,
        "the number of nonempty vanishing 0/1 sums of 12th roots"
    );
    assert_eq!(
        all_spectra.len(),
        201,
        "distinct energy spectra over all 4096 subsets (including the empty set)"
    );
    assert_eq!(
        nonempty_spectra.len(),
        200,
        "distinct energy spectra over the 4095 nonempty subsets"
    );
    println!();
    println!("census over all 2^12 = 4096 subsets of the 12 pitch classes:");
    println!("  nonempty subsets with X(1) = 0 (vanishing sums): {vanishing_count}  [expected 99]");
    println!(
        "  distinct energy spectra over all 4096 subsets: {}  [expected 201]",
        all_spectra.len()
    );
    println!(
        "  distinct energy spectra over the 4095 nonempty subsets: {}  (the 201st is the empty set's all-zero spectrum)",
        nonempty_spectra.len()
    );
    println!(
        "  (a subset's energy spectrum is the ordered 12-tuple (a_k, b_k) with |X(k)|² = a_k + b_k√3)"
    );
}

// ---------------------------------------------------------------------------------------------
// 7. groups: PLR, T/I, AGL(1, Z/12), serial row forms
// ---------------------------------------------------------------------------------------------

fn compose<const N: usize>(f: &[usize; N], g: &[usize; N]) -> [usize; N] {
    core::array::from_fn(|i| f[g[i]])
}

fn identity<const N: usize>() -> [usize; N] {
    core::array::from_fn(|i| i)
}

fn generated_group<const N: usize>(generators: &[[usize; N]]) -> Vec<[usize; N]> {
    let id = identity::<N>();
    let mut group = vec![id];
    let mut frontier = vec![id];
    while let Some(f) = frontier.pop() {
        for g in generators {
            let h = compose(g, &f);
            if !group.contains(&h) {
                group.push(h);
                frontier.push(h);
            }
        }
    }
    group
}

fn order_of<const N: usize>(f: &[usize; N]) -> usize {
    let id = identity::<N>();
    let mut power = *f;
    let mut n = 1usize;
    while power != id {
        power = compose(f, &power);
        n += 1;
    }
    n
}

/// `(non-identity involutions, all elements with g² = 1 including the identity)`.
fn involution_counts<const N: usize>(group: &[[usize; N]]) -> (usize, usize) {
    let id = identity::<N>();
    let mut all = 0usize;
    let mut non_identity = 0usize;
    for g in group {
        if compose(g, g) == id {
            all += 1;
            if *g != id {
                non_identity += 1;
            }
        }
    }
    (non_identity, all)
}

fn orbit_states<const N: usize>(generators: &[[usize; N]], start: usize) -> Vec<usize> {
    let mut seen = vec![false; N];
    let mut stack = vec![start];
    seen[start] = true;
    while let Some(s) = stack.pop() {
        for g in generators {
            let t = g[s];
            if !seen[t] {
                seen[t] = true;
                stack.push(t);
            }
        }
    }
    (0..N).filter(|&i| seen[i]).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct RowForm {
    /// T^t, t in Z/12
    t: usize,
    /// I^s, s in {0, 1}
    s: usize,
    /// R^o, o in {0, 1}
    o: usize,
}

/// `(T^t1 I^s1 R^o1) (T^t2 I^s2 R^o2)`, with `I T = T^-1 I` and `R` commuting with `T` and `I`.
fn row_compose(g: RowForm, h: RowForm) -> RowForm {
    let t2 = if g.s == 0 { h.t } else { (12 - h.t) % 12 };
    RowForm {
        t: (g.t + t2) % 12,
        s: g.s ^ h.s,
        o: g.o ^ h.o,
    }
}

/// The row form `T^t I^s R^o` applied to a row: reverse if `o`, invert if `s`, transpose by `t`.
fn row_apply(g: RowForm, row: &[usize; 12]) -> [usize; 12] {
    core::array::from_fn(|i| {
        let j = if g.o == 1 { 11 - i } else { i };
        let value = row[j] as i64;
        let signed = if g.s == 1 { -value } else { value };
        (signed + g.t as i64).rem_euclid(12) as usize
    })
}

fn print_group_row(name: &str, order: usize, non_identity: usize, including_identity: usize) {
    println!(
        "  {:<28} {:>6}   {:>22}   {:>24}",
        name, order, non_identity, including_identity
    );
}

fn groups() {
    println!("\n--- 7. Groups: PLR, T/I, AGL(1, Z/12), serial row forms ---");
    println!(
        "  {:<28} {:>6}   {:>22}   {:>24}",
        "group", "order", "non-identity involutions", "(incl. identity)"
    );

    // --- PLR on the 24 major/minor triads ---
    // state = 2 * root + quality, quality 0 = major, 1 = minor.
    let p: [usize; 24] = core::array::from_fn(|s| s ^ 1);
    let l: [usize; 24] = core::array::from_fn(|s| {
        let root = s / 2;
        if s % 2 == 0 {
            2 * ((root + 4) % 12) + 1 // C major -> E minor
        } else {
            2 * ((root + 8) % 12) // e minor -> C major
        }
    });
    let r: [usize; 24] = core::array::from_fn(|s| {
        let root = s / 2;
        if s % 2 == 0 {
            2 * ((root + 9) % 12) + 1 // C major -> a minor
        } else {
            2 * ((root + 3) % 12) // a minor -> C major
        }
    });
    assert_eq!(order_of(&p), 2, "P is an involution");
    assert_eq!(order_of(&l), 2, "L is an involution");
    assert_eq!(order_of(&r), 2, "R is an involution");
    let plr = generated_group(&[p, l, r]);
    assert_eq!(plr.len(), 24, "the PLR group on the 24 triads has order 24");
    let lr = compose(&l, &r);
    assert_eq!(order_of(&lr), 12, "LR has order 12");
    for root in 0..12 {
        assert_eq!(
            lr[2 * root],
            2 * ((root + 5) % 12),
            "LR shifts a major triad's root by +5"
        );
        assert_eq!(
            lr[2 * root + 1],
            2 * ((root + 7) % 12) + 1,
            "LR shifts a minor triad's root by +7"
        );
    }
    let lr_group = generated_group(&[l, r]);
    assert_eq!(lr_group.len(), 24, "<L, R> has order 24");
    assert!(lr_group.contains(&p), "P lies in <L, R>");
    assert_eq!(
        orbit_states(&[l, r], 0).len(),
        24,
        "L and R reach all 24 triads from C major"
    );
    assert_eq!(
        orbit_states(&[p, l, r], 0).len(),
        24,
        "P, L and R reach all 24 triads from C major"
    );
    let (plr_non_id, plr_incl_id) = involution_counts(&plr);
    assert_eq!(
        plr_non_id, 13,
        "the PLR group has 13 non-identity involutions"
    );
    assert_eq!(
        plr_incl_id, 14,
        "the PLR group has 14 elements with g² = 1 including the identity"
    );
    print_group_row("PLR on 24 triads", plr.len(), plr_non_id, plr_incl_id);
    println!(
        "    P, L, R have orders ({}, {}, {}); LR has order 12 and shifts a major root by +5; <L,R> = PLR and is transitive on all 24 triads",
        order_of(&p),
        order_of(&l),
        order_of(&r)
    );

    // --- T/I on pitch classes ---
    let t: [usize; 12] = core::array::from_fn(|x| (x + 1) % 12);
    let inversion: [usize; 12] = core::array::from_fn(|x| (12 - x) % 12);
    let ti = generated_group(&[t, inversion]);
    assert_eq!(ti.len(), 24, "the T/I group on pitch classes has order 24");
    assert_eq!(order_of(&t), 12, "T has order 12");
    assert_eq!(order_of(&inversion), 2, "I is an involution");
    let mut transpositions = 0usize;
    let mut inversions = 0usize;
    for g in &ti {
        // x -> slope * x + b, with slope ±1 (1 = transposition, 11 = inversion)
        let slope = (g[1] + 12 - g[0]) % 12;
        assert!(
            slope == 1 || slope == 11,
            "every T/I element is affine with slope ±1"
        );
        for x in 0..12 {
            assert_eq!(g[x], (slope * x + g[0]) % 12, "T/I element is x -> ±x + b");
        }
        if slope == 1 {
            transpositions += 1;
        } else {
            inversions += 1;
        }
    }
    assert_eq!(transpositions, 12, "T/I has 12 transpositions");
    assert_eq!(inversions, 12, "T/I has 12 inversions");
    let (ti_non_id, ti_incl_id) = involution_counts(&ti);
    assert_eq!(ti_non_id, 13, "T/I has 13 non-identity involutions");
    assert_eq!(
        ti_incl_id, 14,
        "T/I has 14 elements with g² = 1 including the identity"
    );
    assert_eq!(
        orbit_states(&[t, inversion], 0).len(),
        12,
        "T and I are transitive on the 12 pitch classes"
    );
    print_group_row("T/I on Z/12", ti.len(), ti_non_id, ti_incl_id);
    println!(
        "    T has order 12, I has order 2; 12 transpositions T_a and 12 inversions I_a; the only non-identity involutive transposition is T_6"
    );

    // --- AGL(1, Z/12) = {(a, b): a in {1,5,7,11}, b in Z/12}, x -> a x + b ---
    let units = [1usize, 5, 7, 11];
    let mut agl: Vec<(usize, usize)> = Vec::new();
    for a in units {
        for b in 0..12 {
            agl.push((a, b));
        }
    }
    assert_eq!(agl.len(), 48, "AGL(1, Z/12) has order 48");
    let agl_compose = |g: (usize, usize), h: (usize, usize)| -> (usize, usize) {
        ((g.0 * h.0) % 12, (g.0 * h.1 + g.1) % 12)
    };
    for g in &agl {
        for h in &agl {
            assert!(
                agl.contains(&agl_compose(*g, *h)),
                "AGL must be closed under composition"
            );
        }
    }
    let agl_id = (1usize, 0usize);
    assert!(agl.contains(&agl_id), "AGL contains the identity");
    let agl_non_id = agl
        .iter()
        .filter(|&&g| g != agl_id && agl_compose(g, g) == agl_id)
        .count();
    let agl_incl_id = agl.iter().filter(|&&g| agl_compose(g, g) == agl_id).count();
    assert_eq!(
        agl_non_id, 23,
        "AGL(1, Z/12) has 23 non-identity involutions"
    );
    assert_eq!(
        agl_incl_id, 24,
        "AGL(1, Z/12) has 24 elements with g² = 1 including the identity"
    );
    // distinct affine maps, and T/I as the slope-±1 part
    let mut agl_maps: Vec<[usize; 12]> = Vec::new();
    for g in &agl {
        let map: [usize; 12] = core::array::from_fn(|x| (g.0 * x + g.1) % 12);
        assert!(
            !agl_maps.contains(&map),
            "different (a, b) must give different affine maps"
        );
        agl_maps.push(map);
    }
    assert_eq!(agl_maps.len(), 48, "AGL acts faithfully on Z/12");
    let slope_pm1_maps: Vec<[usize; 12]> = agl
        .iter()
        .filter(|g| g.0 == 1 || g.0 == 11)
        .map(|g| core::array::from_fn(|x| (g.0 * x + g.1) % 12))
        .collect();
    assert_eq!(slope_pm1_maps.len(), 24);
    for map in &slope_pm1_maps {
        assert!(ti.contains(map), "T/I is the a = ±1 part of AGL(1, Z/12)");
    }
    for map in &ti {
        assert!(
            slope_pm1_maps.contains(map),
            "every T/I element is affine with slope ±1"
        );
    }
    print_group_row("AGL(1, Z/12)", agl.len(), agl_non_id, agl_incl_id);
    println!(
        "    x -> a x + b, a in {{1, 5, 7, 11}}, b in Z/12; the a = ±1 part (24 elements) is exactly T/I"
    );

    // --- serial row forms: T^t I^s R^o, t in Z/12, s, o in {0,1} ---
    let mut forms: Vec<RowForm> = Vec::new();
    for t in 0..12 {
        for s in 0..2 {
            for o in 0..2 {
                forms.push(RowForm { t, s, o });
            }
        }
    }
    assert_eq!(forms.len(), 48, "there are 48 serial row forms T^t I^s R^o");
    for g in &forms {
        for h in &forms {
            assert!(
                forms.contains(&row_compose(*g, *h)),
                "the row forms must be closed under composition"
            );
        }
    }
    let form_id = RowForm { t: 0, s: 0, o: 0 };
    let row_non_id = forms
        .iter()
        .filter(|&&g| g != form_id && row_compose(g, g) == form_id)
        .count();
    let row_incl_id = forms
        .iter()
        .filter(|&&g| row_compose(g, g) == form_id)
        .count();
    assert_eq!(
        row_non_id, 27,
        "the row-form group has 27 non-identity involutions"
    );
    assert_eq!(
        row_incl_id, 28,
        "the row-form group has 28 elements with g² = 1 including the identity"
    );
    let tn = RowForm { t: 1, s: 0, o: 0 };
    let invf = RowForm { t: 0, s: 1, o: 0 };
    let rev = RowForm { t: 0, s: 0, o: 1 };
    assert_eq!(
        row_compose(row_compose(invf, tn), invf),
        RowForm { t: 11, s: 0, o: 0 },
        "I T I = T^-1"
    );
    assert_eq!(row_compose(row_compose(rev, tn), rev), tn, "R T R = T");
    assert_eq!(row_compose(row_compose(rev, invf), rev), invf, "R I R = I");
    let _ = (tn, invf, rev);
    // On a generic (asymmetric) row the 48 forms give 48 distinct rows, and the action composes.
    const ROW: [usize; 12] = [0, 1, 4, 2, 9, 3, 8, 5, 7, 6, 10, 11];
    for g in &forms {
        for h in &forms {
            assert_eq!(
                row_apply(row_compose(*g, *h), &ROW),
                row_apply(*g, &row_apply(*h, &ROW)),
                "the row action must compose the same way as the forms"
            );
        }
    }
    let mut rows: Vec<[usize; 12]> = Vec::new();
    for g in &forms {
        let image = row_apply(*g, &ROW);
        assert!(
            !rows.contains(&image),
            "a generic row must have 48 distinct row forms"
        );
        rows.push(image);
    }
    assert_eq!(rows.len(), 48, "48 distinct row forms on a generic row");
    print_group_row("serial row forms", forms.len(), row_non_id, row_incl_id);
    println!(
        "    T^t I^s R^o, t in Z/12, s, o in {{0,1}}: I T I = T^-1, R commutes with T and I; 48 forms act as 48 distinct rows on a generic row"
    );

    println!();
    println!(
        "  PLR and T/I both have order 24 and 13 non-identity involutions (both are dihedral of order 24)."
    );
    println!(
        "  AGL(1, Z/12) and the row forms both have order 48, but 23 vs 27 non-identity involutions, so they are not isomorphic."
    );
    assert_eq!(plr.len(), 24);
    assert_eq!(ti.len(), 24);
    assert_eq!(agl.len(), 48);
    assert_eq!(forms.len(), 48);
    assert_ne!(
        agl_non_id, row_non_id,
        "order alone does not determine the group: the involution counts differ"
    );
}
