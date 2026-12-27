//! The bit-grammar test: does the census count's binary spell the
//! class structure's selector grammar? For each certified checkpoint:
//! the census's bit-positions vs the pair-deltas' recurring ANF
//! monomial positions. O(classes^2) ANFs per checkpoint, all off disk.
use maph::search::gale_dd::parse_checkpoint_file;

fn anf_of(mask: &[u64], total: usize) -> Vec<u8> {
    let mut f = vec![0u8; total];
    for v in 0..total {
        let lit = mask
            .get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false);
        if lit {
            f[v] = 1;
        }
    }
    let mut len = 1usize;
    while len < total {
        for i in 0..total {
            if i & len != 0 {
                f[i] ^= f[i & !len];
            }
        }
        len <<= 1;
    }
    f
}

fn main() {
    let certs = [
        ("cert/bell_2222_classes.masks", "q2"),
        ("cert/bell_2223_classes.masks", "q3"),
        ("cert/bell_2227_classes.masks", "q7"),
        ("cert/bell_2228_classes.masks", "q8"),
        (
            "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks",
            "2244",
        ),
    ];
    println!(
        "{:<6} {:>4} {:<14} {:<24} {}",
        "rung", "N", "the census bits", "the delta's top positions", "the verdict"
    );
    for (path, name) in certs {
        let full = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/Users/packy/haskell-playground/{}", path)
        };
        let ckpt = std::path::Path::new(&full);
        let (_s, _r, masks) = match parse_checkpoint_file(ckpt) {
            Ok(x) => x,
            Err(_) => continue,
        };
        let n_classes = masks.len();
        let n = n_classes as u32;
        let census_bits: Vec<u32> = (0..8).filter(|b| (n >> b) & 1 == 1).collect();
        // the vertex count and the strategy-pair decode: fa * (n_strat)
        // + fb with n_strat = the sqrt of the vertex count's factor...
        // the checkpoints: (2,2,2,q): the vertices = 4 q^2 = (2q)^2?
        // the pair decode: (2q) x (2q)! v = fa * 2q + fb
        let total = masks[0].len() * 64;
        let side = (total as f64).sqrt() as usize; // the pair-table side
        // the deltas' ANF position histogram over all the pairs
        let mut hist = vec![0usize; total];
        let mut pairs = 0usize;
        for i in 0..n_classes {
            for j in (i + 1)..n_classes {
                // the delta mask
                let mut d = vec![0u64; masks[i].len()];
                for k in 0..masks[i].len() {
                    d[k] = masks[i][k] ^ masks[j][k];
                }
                let a = anf_of(&d, total);
                for (e, &c) in a.iter().enumerate() {
                    if c == 1 {
                        hist[e] += 1;
                    }
                }
                pairs += 1;
            }
        }
        // the top monomial positions by the bit-slot frequency: the
        // histogram over the EXPONENT BITS (which of the address bits
        // recur in the deltas' monomials)
        let mut bit_hist = vec![0usize; total.max(32).trailing_zeros() as usize];
        for (e, &c) in hist.iter().enumerate() {
            if c > 0 {
                for b in 0..bit_hist.len() {
                    if (e >> b) & 1 == 1 {
                        bit_hist[b] += c;
                    }
                }
            }
        }
        let mut order: Vec<usize> = (0..bit_hist.len()).collect();
        order.sort_by_key(|&b| std::cmp::Reverse(bit_hist[b]));
        let top: Vec<String> = order
            .iter()
            .take(4)
            .map(|&b| format!("b{}:{}", b, bit_hist[b]))
            .collect();
        // the verdict: the census's bit positions vs the top delta bits
        let census_str: Vec<String> = census_bits.iter().map(|b| b.to_string()).collect();
        let _ = side;
        println!(
            "{:<6} {:>4} {:<14} {:<24}",
            name,
            n,
            census_str.join(","),
            top.join(" ")
        );
    }
}
