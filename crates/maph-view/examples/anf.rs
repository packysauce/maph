//! The ANF census: each class mask is a Boolean function on the 8-bit
//! strategy pair (fa's four bits x fb's four bits), and its algebraic
//! normal form is the XOR-tower the eye sees — which toggle levels
//! (the monomial degrees) carry the mask. The Möbius transform over
//! (Z/2)^8 computes it exactly. The c6-vs-c16 question: their ANF
//! difference is either structured (the theorem-shaped residue) or
//! arbitrary (the artifact) — the answer is computable.
use maph::search::gale_dd::parse_checkpoint_file;

/// The Möbius transform: the ANF of a Boolean function on 2^bits points.
fn anf(mut f: Vec<u8>) -> Vec<u8> {
    let n = f.len();
    let mut len = 1usize;
    while len < n {
        for i in 0..n {
            if i & len != 0 {
                f[i] ^= f[i & !len];
            }
        }
        len <<= 1;
    }
    f
}

/// The monomial's degree: the popcount of the exponent mask.
fn degree(e: usize) -> u32 {
    e.count_ones()
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_scenario, _rays, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    // the mask -> the Boolean function on 8 bits: the bit (fa, fb) of
    // the strategy pair, fa = the high nibble, fb = the low
    let to_fn = |mask: &[u64]| -> Vec<u8> {
        (0..256)
            .map(|v| {
                let lit = mask
                    .get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false);
                lit as u8
            })
            .collect()
    };
    // the census: every class's ANF degree histogram
    println!("== the ANF census: the XOR-toggle levels per class ==");
    let mut anfs = Vec::new();
    for (ci, mask) in masks.iter().enumerate() {
        let m: usize = mask.iter().map(|w| w.count_ones() as usize).sum();
        let a = anf(to_fn(mask));
        let mut hist = [0usize; 9];
        for (e, &c) in a.iter().enumerate() {
            if c == 1 {
                hist[degree(e) as usize] += 1;
            }
        }
        let levels: Vec<String> = hist
            .iter()
            .enumerate()
            .filter(|&(_, &n)| n > 0)
            .map(|(d, n)| format!("d{}:{}", d, n))
            .collect();
        println!(
            "c{} (m = {}): anf terms = {}, levels [{}]",
            ci,
            m,
            a.iter().filter(|&&c| c == 1).count(),
            levels.join(" ")
        );
        anfs.push(a);
    }
    // the c6 vs c16 difference: the differing monomials, by degree
    println!();
    println!("== c6 vs c16: the ANF difference ==");
    let d6 = &anfs[6];
    let d16 = &anfs[16];
    let mut diff = Vec::new();
    for e in 0..256 {
        if d6[e] != d16[e] {
            diff.push((e, degree(e)));
        }
    }
    let by_level: std::collections::BTreeMap<u32, Vec<usize>> =
        diff.iter().fold(Default::default(), |mut acc, &(e, d)| {
            acc.entry(d).or_default().push(e);
            acc
        });
    for (d, es) in &by_level {
        let es_str: Vec<String> = es.iter().map(|e| format!("{:02x}", e)).collect();
        println!(
            "  degree {}: {} monomials differ: {}",
            d,
            es.len(),
            es_str.join(" ")
        );
    }
    println!("  total: {} of 256 ANF coefficients differ", diff.len());
}
