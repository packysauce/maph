//! The carrier test: does the 7-spoiler idea have anything behind it?
//!
//! Pre-registration (printed before any measurement):
//!   A. the carrier algebra — in the crate's own cyclotomic arithmetic:
//!      the demodulation group of the 7-carrier, (Z/7)^x = Z/6 = Z/2 x Z/3,
//!      IS the machine's Sylow shape; its QR subgroup <2> = {1,2,4} is the
//!      3-part, conjugation is the 2-part; the +- classes {0},{+-1},{+-2},
//!      {+-3} of the 7 phases number 4 = f(7) = (7+1)/2 — the family count
//!      that the (2,2,2,8) court measured tonight as four new classes.
//!   B. the live claim: the four NEW families of the (2,2,2,8) walk are
//!      exactly the classes invariant under the carrier's +- map (Bob's
//!      outcome reversal, anchor fixed) — the closure of the +- classes
//!      made visible in the facet lattice.
//!   Anything else is a refutation and gets logged as one.
//!
//! Run: cargo run -p maph --example carrier --release

use maph::gauss::{Elem, Root};
use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::pivot::canonical_mask_hybrid;

fn main() {
    println!("=== the carrier test — pre-registration above, receipts below ===\n");

    // ---------- Part A: the carrier algebra, in Elem::<Root<7>> ----------

    // zeta_7 and the six units
    let z = Elem::<Root<7>>::root(1);
    println!("A1. the units of F_7 as Gal(Q(zeta_7)/Q): sigma_a for a=1..6");
    // sigma_2 generates the QR subgroup {1, 2, 4}: closure check by galois
    // orbits on exponents — sigma_a(z^k) = z^(a k), so the orbit of k=1
    // under <sigma_2> is the QR set itself
    let mut qr = vec![1usize];
    let mut a = 2usize;
    while a != 1 {
        qr.push(a);
        a = a * 2 % 7;
    }
    println!("    <sigma_2> orbit of the exponent 1: {qr:?}  (order 3 = the 3-part)");
    assert_eq!(
        qr,
        vec![1, 2, 4],
        "the QR subgroup is {{1,2,4}}, the 3-part"
    );

    // conjugation = sigma_{-1} = sigma_6: the 2-part
    let conj = z.conjugate();
    let s6 = z.galois(6);
    assert!(conj.same(&s6), "conjugation is sigma_(-1), the 2-part");
    println!(
        "    conjugation = sigma_6: the sign, the 2-part. Together: Z/2 x Z/3 = Z/6 = the machine's Sylow shape"
    );

    // the +- classes: the anchor (the rational line) + the conjugation
    // pairs z^k + z^{-k}, k = 1, 2, 3 — the real subfield's generators
    println!("\nA2. the +- classes of the 7 phases");
    let anchor = Elem::<Root<7>>::root(0); // zeta^0 = 1: the rational anchor
    assert!(anchor.as_rational() == Some(1));
    println!("    anchor: zeta^0 = 1 (the rational line)");
    let mut pairs = Vec::new();
    for k in 1..=3 {
        let p = Elem::<Root<7>>::root(k).add(&Elem::<Root<7>>::root(7 - k));
        assert!(
            p.conjugate().same(&p),
            "zeta^{k} + zeta^-{k} is conjugation-fixed"
        );
        // sigma_2 turns the pair zeta+zeta^-1 into zeta^2+zeta^-2: the
        // Z/3 (the trit wheel) permutes the three pairs cyclically
        let image = Elem::<Root<7>>::root(k)
            .galois(2)
            .add(&Elem::<Root<7>>::root(7 - k).galois(2));
        let target = Elem::<Root<7>>::root(2 * k % 7).add(&Elem::<Root<7>>::root(7 - 2 * k % 7));
        assert!(
            image.same(&target),
            "sigma_2 moves pair {k} onto pair {}",
            (2 * k) % 7
        );
        pairs.push(p);
        println!(
            "    pair {k}: zeta^{k} + zeta^-{k}   (2 cos(2 pi {k}/7)) — sigma_2 sends it to pair {}",
            (2 * k) % 7
        );
    }
    println!(
        "    count: 1 + 3 = {} classes = f(7) = (7+1)/2 — the family count",
        1 + pairs.len()
    );

    // the Gauss sum: g = sum_QR z^k - sum_nonQR z^k, then g^2 = -7 exactly
    let mut g = Elem::<Root<7>>::zero();
    for k in 1..=6 {
        let term = Elem::<Root<7>>::root(k);
        if qr.contains(&k) {
            g = g.add(&term);
        } else {
            g = g.add(&term.neg());
        }
    }
    let g2 = g.multiply(&g);
    assert_eq!(
        g2.as_rational(),
        Some(-7),
        "the Gauss sum squares to -7 (p = 3 mod 4)"
    );
    println!(
        "    Gauss sum squared: -7 (exact, Elem arithmetic) — p = 7 is 3 mod 4, the QR-type mirrors the 3-part"
    );

    // p = 5: (Z/5)^x = Z/4 = <2>; QR = {1,4} = <-1>; pairs 2; g^2 = +5
    println!("\nA3. the same reading at p=5 and p=17 (the dead-cube carrier)");
    let z5 = Elem::<Root<5>>::root(1);
    let mut g5 = Elem::<Root<5>>::zero();
    for k in 1..=4 {
        let term = Elem::<Root<5>>::root(k);
        // QR(5) = {1, 4}
        if k == 1 || k == 4 {
            g5 = g5.add(&term);
        } else {
            g5 = g5.add(&term.neg());
        }
    }
    assert_eq!(
        g5.multiply(&g5).as_rational(),
        Some(5),
        "the p=5 Gauss sum squares to +5"
    );
    let mut pair_count_5 = 0;
    for k in 1..=2 {
        let p = Elem::<Root<5>>::root(k).add(&Elem::<Root<5>>::root(5 - k));
        assert!(p.conjugate().same(&p));
        pair_count_5 += 1;
    }
    println!(
        "    p=5 : 1 + {pair_count_5} pairs = {} = f(5); g^2 = +5 (p = 1 mod 4: the QR-type mirrors the 2-part)",
        1 + pair_count_5
    );

    // p = 17: the units are Z/16 = the dead cube (2^4, the four trits'
    // spare bits); the real subfield has degree 8, so 1 + 8 = 9 classes
    let z17 = Elem::<Root<17>>::root(1);
    // verify the unit group order: the orbit of exponent 1 under sigma_3
    // (3 is a primitive root mod 17) has length 16
    let mut order17 = 1usize;
    let mut a17 = 3usize;
    while a17 != 1 {
        order17 += 1;
        a17 = a17 * 3 % 17;
    }
    assert_eq!(order17, 16, "(Z/17)^x is the 16-element dead cube");
    let mut pairs17 = 0;
    for k in 1..=8 {
        let p = Elem::<Root<17>>::root(k).add(&Elem::<Root<17>>::root(17 - k));
        assert!(p.conjugate().same(&p), "pair {k} fixed by conjugation");
        pairs17 += 1;
    }
    println!(
        "    p=17: |(Z/17)^x| = 16 = the dead cube; 1 + {pairs17} pairs = {} classes; the demodulator lives in the encoding's spare bits",
        1 + pairs17
    );
    let _ = z17;

    // the measured ladder against the +- formula
    println!("\nA4. f(p) = (p+1)/2 against the walked ladder");
    let measured = [(3usize, 2usize), (5, 3), (7, 4)]; // f-values: +2 at q=4, +3 at q=6, +4 at q=8 (tonight's court)
    for (p, f) in measured {
        assert_eq!((p + 1) / 2, f, "f({p}) must match the walked increment");
    }
    println!(
        "    f(3)=2, f(5)=3, f(7)=4 all match (p+1)/2 — the mechanism is the +- pairing on the carrier's phases"
    );
    println!("    prediction: f(11)=6 at q=12, f(13)=7 at q=14, f(17)=9 at q=18");

    // ---------- Part B: the live mask test on the (2,2,2,8) classes ----------

    println!("\n=== Part B: the pre-registered live claim ===");
    println!("the four NEW families of (2,2,2,8) are the classes invariant under");
    println!("the carrier's +- map (Bob's outcome reversal, anchor fixed)\n");

    let path = "/Users/packy/haskell-playground/cert/bell_2228_classes.masks";
    let ((sa, oa, sb, ob), _rays, masks) = match parse_checkpoint_file(std::path::Path::new(path)) {
        Ok(x) => x,
        Err(e) => {
            println!("skipped Part B: {e}");
            return;
        }
    };
    assert_eq!((sa, oa, sb, ob), (2, 2, 2, 8));
    let n = 256usize;
    let words = 4usize;

    // Bob's outcome reversal on the 8-outcome wheel: 0 -> 0 (anchor),
    // 7 -> 7 (the cycle's residue-0 label), 1<->6, 2<->5, 3<->4
    let rev = |o: usize| -> usize { if o == 0 || o == 7 { o } else { 7 - o } };
    // the vertex permutation: v = fa * 64 + fb, fb = o0 + 8*o1 (Alice
    // untouched — the carrier is Bob's wheel)
    let mut perm = vec![0usize; n];
    for v in 0..n {
        let fa = v / 64;
        let fb = v % 64;
        let o0 = fb % 8;
        let o1 = fb / 8;
        let fb2 = rev(o0) + 8 * rev(o1);
        perm[v] = fa * 64 + fb2;
    }

    // the canonical of each rep, once
    let canonicals: Vec<Vec<u64>> = masks
        .iter()
        .map(|mk| canonical_mask_hybrid(2, 2, 2, 8, mk))
        .collect();

    // the reversal image of each rep, canonicalised, matched to a class
    println!("class |    m | m|sub | survivor/new | reversal lands in");
    println!("------+-----+-----+--------------+------------------");
    let mut new_count = 0;
    let mut invariant_new = 0;
    let mut invariant_old = 0;
    for (i, mk) in masks.iter().enumerate() {
        let m: usize = mk.iter().map(|w| w.count_ones() as usize).sum();
        // the restriction to the q=7 subgrid: Bob's digits both <= 6,
        // rebased into base 7
        let mut m_sub = 0usize;
        for v in 0..n {
            if (mk[v / 64] >> (v % 64)) & 1 == 1 {
                let fb = v % 64;
                let o0 = fb % 8;
                let o1 = fb / 8;
                if o0 <= 6 && o1 <= 6 {
                    m_sub += 1;
                }
            }
        }
        // survivor test: the template classes restrict to the q=7 template
        // (m = 98 over the 196-subgrid), positivity to 182; both computed
        // as: template m=128 drops the outcome-7 rows/cols; a crude but
        // honest discriminator is m_sub against the two known targets
        let is_survivor_shape = m_sub == 98 || m_sub == 182;
        // the reversal image
        let mut img = vec![0u64; words];
        for v in 0..n {
            if (mk[v / 64] >> (v % 64)) & 1 == 1 {
                let u = perm[v];
                img[u / 64] |= 1u64 << (u % 64);
            }
        }
        let img_canon = canonical_mask_hybrid(2, 2, 2, 8, &img);
        let lands_in = canonicals
            .iter()
            .position(|c| *c == img_canon)
            .map(|j| j + 1)
            .unwrap_or(0);
        let tag = if is_survivor_shape {
            if lands_in == i + 1 {
                invariant_old += 1;
                "survivor"
            } else {
                "survivor"
            }
        } else if lands_in == i + 1 {
            invariant_new += 1;
            new_count += 1;
            "NEW (+- closed)"
        } else {
            new_count += 1;
            "NEW (not closed)"
        };
        println!(
            "  #{:<3} | {:>3} | {:>3} | {:>12} | class #{lands_in}",
            i + 1,
            m,
            m_sub,
            tag
        );
    }
    println!();
    println!("new families: {new_count} (prediction: 4)");
    println!("new and +--closed: {invariant_new} (prediction: 4)");
    println!("old and +--closed: {invariant_old}");
    if new_count == 4 && invariant_new == 4 {
        println!("\nVERDICT: the carrier's +- closure is visible in the facet lattice — CONFIRMED");
    } else {
        println!(
            "\nVERDICT: the pre-registration did NOT land exactly — record it as a refutation or a partial, and read the table"
        );
    }
}
