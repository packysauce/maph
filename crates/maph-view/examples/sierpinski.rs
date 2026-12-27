//! The Sierpinski probe: is c27 a tensor tower? The Sierpinski on
//! 2^k x 2^k is the Kronecker product of the 2x2 corner cell, k times —
//! the recursive algebra the eye sees as "little top-left matrices".
//! Each candidate base cell (16 of them) builds its tower; the Hamming
//! distance from c27's mask picks the match. The ANF predicted for the
//! Sierpinski: the product form = 3^4 = 81 monomials; c27 has 93.
use maph::search::gale_dd::parse_checkpoint_file;

fn kron(a: &[u8], b: &[u8], n: usize) -> Vec<u8> {
    // the Kronecker product of two n x n patterns -> n^2 x n^2
    let mut out = vec![0u8; n * n * n * n];
    for i in 0..n {
        for j in 0..n {
            if a[i * n + j] == 1 {
                for di in 0..n {
                    for dj in 0..n {
                        out[(i * n + di) * (n * n) + (j * n + dj)] = b[di * n + dj]; // the row width is n^2
                    }
                }
            }
        }
    }
    out
}

fn main() {
    let ckpt =
        std::path::Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    // c27's mask as the 16x16 pattern (the bit (fa, fb))
    let to_grid = |mask: &[u64]| -> Vec<u8> {
        (0..256)
            .map(|v| {
                mask.get(v / 64)
                    .map(|w| (w >> (v % 64)) & 1 == 1)
                    .unwrap_or(false) as u8
            })
            .collect()
    };
    let c27 = to_grid(&masks[27]);
    println!("c27 popcount = {}", c27.iter().sum::<u8>());
    // the 16 base cells, each towered 4 deep (2 -> 4 -> 8 -> 16)
    let mut best: Vec<(usize, usize, [u8; 4])> = Vec::new(); // (dist, popcount, cell)
    for cell_id in 0..16usize {
        let cell: [u8; 4] = [
            (cell_id & 1) as u8,
            ((cell_id >> 1) & 1) as u8,
            ((cell_id >> 2) & 1) as u8,
            ((cell_id >> 3) & 1) as u8,
        ]; // [a, b, c, d] row-major
        let mut tower: Vec<u8> = cell.to_vec();
        let mut n = 2usize;
        for _ in 0..3 {
            tower = kron(&tower, &tower, n);
            n *= 2;
        }
        let dist: usize = tower
            .iter()
            .zip(c27.iter())
            .filter(|(t, c)| *t != *c)
            .count();
        let pop: usize = tower.iter().sum::<u8>() as usize;
        best.push((dist, pop, cell));
    }
    best.sort_by_key(|&(d, _, _)| d);
    println!("== the tensor-tower distances from c27 ==");
    for &(d, pop, cell) in best.iter().take(4) {
        println!(
            "  cell [{}, {}, {}, {}] (popcount {}): hamming distance {}",
            cell[0], cell[1], cell[2], cell[3], pop, d
        );
    }
    // the anf cross-check: the sierpinski's predicted 3^4 = 81
    let anf_terms: usize = {
        let mut f = c27.clone();
        let mut len = 1usize;
        while len < 256 {
            for i in 0..256 {
                if i & len != 0 {
                    f[i] ^= f[i & !len];
                }
            }
            len <<= 1;
        }
        f.iter().filter(|&&c| c == 1).count()
    };
    println!(
        "c27 anf terms = {} (the pure Sierpinski would be 3^4 = 81)",
        anf_terms
    );
}
