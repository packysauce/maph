//! The swizzle search: the Sierpinski mask ((x & y) == 0 on the 4+4 bit
//! split of the strategy pair) under every bit-assignment — which bit of
//! fa goes to which x coordinate, which bit of fb to which y — 8!/(0!)
//! = 40320 assignments. c27's popcount is 80 = 3^4 - 1: one flip off
//! the pure Sierpinski. The best swizzle's Hamming distance answers
//! whether the recursive algebra is the Pascal tower seen through a
//! swizzle.
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let c27: Vec<u8> = (0..256)
        .map(|v| {
            masks[27]
                .get(v / 64)
                .map(|w| (w >> (v % 64)) & 1 == 1)
                .unwrap_or(false) as u8
        })
        .collect();
    println!("c27 popcount = {}", c27.iter().sum::<u8>());
    // the assignments: the x-set = a 4-subset of the 8 bit slots (the
    // fa bits 0..3, the fb bits 4..7), the order within each side
    let mut best: Vec<(usize, [usize; 8])> = Vec::new();
    let mut perm = [0usize; 8];
    let mut count = 0usize;
    // iterate all 8! permutations: the first 4 = x's bits (from fa or fb
    // slots), the rest = y's — constrained: x's bits drawn from fa's
    // slots? NO: the swizzle may mix fa and fb bits into x and y.
    for p in 0..40320usize {
        // the next permutation of [0..8)
        if p == 0 {
            for i in 0..8 {
                perm[i] = i;
            }
        } else {
            // the standard next-permutation
            let mut i = 7usize;
            while i > 0 && perm[i - 1] >= perm[i] {
                i -= 1;
            }
            if i == 0 {
                break;
            }
            let mut j = 7usize;
            while perm[j] <= perm[i - 1] {
                j -= 1;
            }
            perm.swap(i - 1, j);
            perm[i..].reverse();
        }
        count += 1;
        // the mask under this assignment: the vertex v's bits: bit k of
        // v = ((fa >> a) & 1) for a<4, ((fb >> b) & 1) for b<4; the
        // assignment maps the bit slot -> the x or y position
        let mut dist = 0usize;
        for v in 0..256usize {
            let fa = v / 16;
            let fb = v % 16;
            // the bit of slot s: s < 4 -> fa's bit s; s >= 4 -> fb's bit s-4
            let slot_bit = |s: usize| -> u8 {
                if s < 4 {
                    ((fa >> s) & 1) as u8
                } else {
                    ((fb >> (s - 4)) & 1) as u8
                }
            };
            // x = the bits in the first 4 slots, read as a 4-bit number
            // where slot perm[t] contributes bit t
            let mut x = 0u8;
            let mut y = 0u8;
            for t in 0..4 {
                x |= slot_bit(perm[t]) << t;
                y |= slot_bit(perm[4 + t]) << t;
            }
            let f = ((x & y) == 0) as u8;
            if f != c27[v] {
                dist += 1;
            }
        }
        if best.len() < 3 || dist < best[best.len() - 1].0 {
            best.push((dist, perm));
            best.sort_by_key(|&(d, _)| d);
            best.truncate(3);
        }
    }
    println!("searched {} assignments", count);
    println!("== the best swizzles ==");
    for &(d, perm) in &best {
        let ps: Vec<String> = perm.iter().map(|p| p.to_string()).collect();
        println!("  distance {}: swizzle [{}]", d, ps.join(" "));
    }
}
