use maph::pow2_mask::{
    Pow2, Pow2Mask, TheCoprimeHologramIsAnOrHomomorphism, TheCoprimeHologramNeverDropsAWitness,
    Words, words_for_bits,
};

const OR_HOMOMORPHISM: TheCoprimeHologramIsAnOrHomomorphism =
    TheCoprimeHologramIsAnOrHomomorphism::witness();
const NO_FALSE_NEGATIVES: TheCoprimeHologramNeverDropsAWitness =
    TheCoprimeHologramNeverDropsAWitness::witness();

#[test]
fn every_pow2_mask_claim_evaluates_at_compile_time() {
    let _ = (OR_HOMOMORPHISM, NO_FALSE_NEGATIVES);
    assert_eq!(<Words<2> as Pow2>::BITS, 128);
    assert_eq!(<Words<4> as Pow2>::BITS, 256);
    assert_eq!(<Words<8> as Pow2>::BITS, 512);
    assert_eq!(<Words<16> as Pow2>::BITS, 1024);
    assert_eq!(<Words<32> as Pow2>::BITS, 2048);
    assert_eq!(<Words<64> as Pow2>::BITS, 4096);
    assert_eq!(Pow2Mask::<4>::HOLO_CAP, 192);
    assert_eq!(Pow2Mask::<8>::HOLO_CAP, 448);
    assert_eq!(Pow2Mask::<16>::HOLO_CAP, 960);
    assert_eq!(Pow2Mask::<32>::HOLO_CAP, 1984);
}

#[test]
fn hologram_is_exact_or_homomorphism_across_widths() {
    for m_base in [64usize, 144, 192] {
        for a in (0..m_base).step_by(7) {
            let p = Pow2Mask::<4>::bit(a);
            let ph = p.with_coprime_holo(m_base);
            for b in (0..m_base).step_by(11) {
                let n = Pow2Mask::<4>::bit(b);
                let nh = n.with_coprime_holo(m_base);
                let u = p.union(&n);
                let uh = ph.union(&nh);
                assert_eq!(uh.w[3], u.coprime_holo(m_base));
                assert_eq!(uh.popcount_real(true), u.popcount());
                assert_eq!(ph.union_popcount(&nh, true), u.popcount());
            }
        }
    }

    // Mask512 (2,2,4,5) and Mask1024 (2,2,5,5)
    let p8 = Pow2Mask::<8>::bit(0)
        .union(&Pow2Mask::<8>::bit(129))
        .union(&Pow2Mask::<8>::bit(259));
    let n8 = Pow2Mask::<8>::bit(63)
        .union(&Pow2Mask::<8>::bit(200))
        .union(&Pow2Mask::<8>::bit(259));
    let u8 = p8.union(&n8);
    assert_eq!(
        p8.with_coprime_holo(260)
            .union(&n8.with_coprime_holo(260))
            .w[7],
        u8.coprime_holo(260)
    );
    assert_eq!(
        p8.with_coprime_holo(260)
            .union_popcount(&n8.with_coprime_holo(260), true),
        5
    );

    let p16 = Pow2Mask::<16>::bit(11)
        .union(&Pow2Mask::<16>::bit(333))
        .union(&Pow2Mask::<16>::bit(624));
    let n16 = Pow2Mask::<16>::bit(99)
        .union(&Pow2Mask::<16>::bit(512))
        .union(&Pow2Mask::<16>::bit(624));
    let u16 = p16.union(&n16);
    assert_eq!(
        p16.with_coprime_holo(625)
            .union(&n16.with_coprime_holo(625))
            .w[15],
        u16.coprime_holo(625)
    );
}

#[test]
fn permute_preserves_popcount_and_word_sizing() {
    let mut perm = [0usize; 256];
    for (i, slot) in perm.iter_mut().enumerate() {
        *slot = (i * 13 + 7) % 256;
    }
    let m = Pow2Mask::<4>::bit(0)
        .union(&Pow2Mask::<4>::bit(42))
        .union(&Pow2Mask::<4>::bit(191));
    let moved = m.apply(&perm);
    assert_eq!(moved.popcount(), 3);
    assert!(moved.test(7));
    assert!(moved.test((42 * 13 + 7) % 256));
    assert!(moved.test((191 * 13 + 7) % 256));

    assert_eq!(words_for_bits(1), 2);
    assert_eq!(words_for_bits(128), 2);
    assert_eq!(words_for_bits(129), 4);
    assert_eq!(words_for_bits(256), 4);
    assert_eq!(words_for_bits(257), 8);
    assert_eq!(words_for_bits(512), 8);
    assert_eq!(words_for_bits(625), 16);
    assert_eq!(words_for_bits(1080), 32);
}
