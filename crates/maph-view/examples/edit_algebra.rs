//! The edit algebra: are the 34 class ANFs = one base + a small set of
//! gel edits? The GF(2) rank of the deltas from c15 (the noble gas)
//! answers it: the rank is the number of independent gels; the basis
//! deltas are the gels; every class = c15 XOR a gel sum. The gel
//! metaphor's registration holes = the structure the gels share.
use maph::search::gale_dd::parse_checkpoint_file;

/// The ANF of a mask (the Mobius transform over 8 bits).
fn anf_of(mask: &[u64]) -> [u64; 4] {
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
    f
}

/// The GF(2) elimination with provenance: (the rank, the dependencies
/// as the class-index subsets whose deltas sum to zero).
fn gf2_rank(vs: &[([u64; 4], u32)]) -> (usize, Vec<u32>) {
    let mut basis: Vec<([u64; 4], u32)> = Vec::new();
    let mut deps = Vec::new();
    for (v, tag) in vs {
        let mut w = *v;
        let mut t = *tag;
        loop {
            let lead = w.iter().rposition(|&x| x != 0);
            if lead.is_none() {
                break;
            }
            let li = lead.unwrap();
            let hb = 63 - w[li].leading_zeros();
            let hit = basis.iter().position(|(b, _)| {
                let bl = b.iter().rposition(|&x| x != 0).unwrap();
                bl == li && (b[li] >> hb) & 1 == 1
            });
            match hit {
                Some(k) => {
                    let (b, bt) = basis[k];
                    for j in 0..4 {
                        w[j] ^= b[j];
                    }
                    t ^= bt;
                }
                None => {
                    basis.push((w, t));
                    w = [0u64; 4];
                    break;
                }
            }
        }
        if t != 0 && w.iter().all(|&x| x == 0) {
            deps.push(t);
        }
    }
    (basis.len(), deps)
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let anfs: Vec<[u64; 4]> = masks.iter().map(|m| anf_of(m)).collect();
    // the deltas from c15 (the noble gas, the densest = the base guess)
    let mut deltas = Vec::new();
    for (ci, a) in anfs.iter().enumerate() {
        if ci == 15 {
            continue;
        }
        let mut d = [0u64; 4];
        for k in 0..4 {
            d[k] = a[k] ^ anfs[15][k];
        }
        deltas.push((d, 1u32 << ci));
    }
    let (rank, deps) = gf2_rank(&deltas);
    println!(
        "the edit rank: {} independent gels among the 33 deltas (the space is 256-bit)",
        rank
    );
    for t in &deps {
        let classes: Vec<String> = (0..34)
            .filter(|&ci| ci != 15 && (t >> ci) & 1 == 1)
            .map(|ci| format!("c{}", ci))
            .collect();
        println!(
            "THE ONE DEPENDENCY: {} sum to zero (with c15 implicit)",
            classes.join(" + ")
        );
    }
    // also from c5 (the sparsest ANF tower) as the alternative base
    let deltas5: Vec<([u64; 4], u32)> = anfs
        .iter()
        .enumerate()
        .filter(|&(ci, _)| ci != 5)
        .map(|(ci, a)| {
            let mut d = [0u64; 4];
            for k in 0..4 {
                d[k] = a[k] ^ anfs[5][k];
            }
            (d, 1u32 << ci)
        })
        .collect();
    let (rank5, deps5) = gf2_rank(&deltas5);
    println!(
        "from c5 instead: the rank = {}, the dependencies = {}",
        rank5,
        deps5.len()
    );
}
