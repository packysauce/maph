//! The weave rank: each class's ANF coefficients arrange as the 16x16
//! matrix (the fa monomials x the fb monomials); the GF(2) rank of that
//! matrix is the number of overlaid thread-pairs — the loom reading.
//! Rank 1 = the pure weave (Alice's pattern ⊗ Bob's pattern); rank r =
//! r thread-pairs overlaid. The classes' ranks are the census; c27's
//! "two things overlaid" predicts rank 2.
use maph::search::gale_dd::parse_checkpoint_file;

/// The GF(2) rank of a 16x16 bit matrix (16 u64 words, bit i = the row).
fn rank16(rows: &[u64; 16]) -> usize {
    let mut basis: Vec<u64> = Vec::new();
    for &r in rows {
        let mut w = r;
        for &b in &basis {
            w = min_w(w, b);
        }
        if w != 0 {
            // insert keeping the basis reduced
            let mut to_add = w;
            let mut i = 0;
            while i < basis.len() {
                to_add = min_w(to_add, basis[i]);
                i += 1;
            }
            if to_add != 0 {
                basis.push(to_add);
            }
        }
    }
    basis.len()
}

// the XOR-reduction step: w ^= b if it lowers the hamming weight order
fn min_w(w: u64, b: u64) -> u64 {
    // the greedy: if w's leading (highest set bit index among the low
    // nibble ordering) matches b's, cancel
    if w == 0 || b == 0 {
        return w;
    }
    let lw = 15 - (w.leading_zeros() as usize).min(15);
    let lb = 15 - (b.leading_zeros() as usize).min(15);
    if lw == lb { w ^ b } else { w }
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    println!("== the weave rank census ==");
    for (ci, mask) in masks.iter().enumerate() {
        // the ANF
        let mut f = [0u64; 4];
        for v in 0..256usize {
            let lit = mask
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false);
            if lit {
                f[v / 64] |= 1u64 << (v % 64);
            }
        }
        let mut len = 1usize;
        while len < 256 {
            for i in 0..256usize {
                if i & len != 0 {
                    let lo = (f[(i & !len) / 64] >> ((i & !len) % 64)) & 1;
                    f[i / 64] ^= lo << (i % 64);
                }
            }
            len <<= 1;
        }
        // the 16x16 matrix: the row i = the fa monomial i, the col j =
        // the fb monomial j; the exponent = i * 16 + j
        let mut rows = [0u64; 16];
        for i in 0..16usize {
            for j in 0..16usize {
                let e = i * 16 + j;
                if (f[e / 64] >> (e % 64)) & 1 == 1 {
                    rows[i] |= 1u64 << j;
                }
            }
        }
        let r = rank16(&rows);
        let m: usize = mask.iter().map(|w| w.count_ones() as usize).sum();
        println!("c{} (m = {}): the weave rank = {}", ci, m, r);
    }
}
