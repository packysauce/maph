//! The residue chase: c16 vs c6's difference mask — the XOR support,
//! its localization, and its own ANF. The differing ANF monomials all
//! carry fb-bit-0 (the Bob answer function's first bit); if the XOR
//! support lives on a clean sublattice of that bit, the operation
//! mapping c6 to c16 is named: a Bob-LSB strip toggle, not a rebirth.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    // the XOR support: where c6 and c16 disagree
    let mut delta = vec![0u8; 256];
    let mut ham = 0usize;
    for v in 0..256usize {
        let a = masks[6]
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false);
        let b = masks[16]
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false);
        if a != b {
            delta[v] = 1;
            ham += 1;
        }
    }
    println!("the Hamming distance c6 vs c16: {}", ham);
    // the localization: the delta's distribution over the fa x fb halves
    let mut by_fa = [0usize; 16];
    let mut by_fb = [0usize; 16];
    let mut by_fb0 = [0usize; 2]; // the fb bit 0
    let mut by_fa0 = [0usize; 2]; // the fa bit 0
    for v in 0..256usize {
        if delta[v] == 1 {
            by_fa[v / 16] += 1;
            by_fb[v % 16] += 1;
            by_fb0[v % 2] += 1;
            by_fa0[(v / 16) % 2] += 1;
        }
    }
    println!("the delta by fa (the Alice answer function): {:?}", by_fa);
    println!("the delta by fb (the Bob answer function): {:?}", by_fb);
    println!(
        "the delta by fb-bit-0: off = {}, on = {}",
        by_fb0[0], by_fb0[1]
    );
    println!(
        "the delta by fa-bit-0: off = {}, on = {}",
        by_fa0[0], by_fa0[1]
    );
    // the delta's own ANF: the toggle algebra of the difference
    let mut f = delta.clone();
    let mut len = 1usize;
    while len < 256 {
        for i in 0..256 {
            if i & len != 0 {
                f[i] ^= f[i & !len];
            }
        }
        len <<= 1;
    }
    let terms: Vec<usize> = (0..256).filter(|&e| f[e] == 1).collect();
    println!("the delta's ANF: {} terms: {:02x?}", terms.len(), terms);
    // the sublattice check: is the delta = the (fb bit 0) strip XORed
    // with something? the strip's cells: v with fb bit 0 = 1 (128 cells)
    let strip: usize = (0..256).filter(|v| v % 2 == 1).count();
    println!("(the full fb-0 strip would be {} cells)", strip);
}
