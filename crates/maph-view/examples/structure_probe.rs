//! The structure probe: Patrick saw in the run-geography panels "at
//! least 3 interacting patterns — the onehot 4x4 grid, a 2x1 grid, a
//! 1x2 grid, and the half-matrix triangles." The question: is that
//! structure the machinery's own objects (the address digits a0,a1,b0,b1,
//! the Morton packing, the phase slots, the CG matrix's 6+6+36) or
//! something unwired? The probe prints: (1) the certified masks
//! decomposed at every digit scale — the 4x4 block grid and its
//! per-block run alphabet; (2) the CG row's 48-column sparsity — the
//! a-block, the b-block, the 6x6 joint — where the triangles would
//! live if they are the CG's.
use maph::search::gale_dd::parse_checkpoint_file;
use maph::search::pivot_isa::Rows;
use std::path::Path;

fn main() {
    let ckpt = Path::new("/Users/packy/haskell-playground/cert/bell_2244_34classes.masks");
    let (_s, _r, masks) = parse_checkpoint_file(ckpt).expect("the checkpoint");
    let at = |m: &[u64], fa: usize, fb: usize| -> bool {
        let v = fa * 16 + fb;
        m.get(v / 64)
            .map(|w| (w >> (v % 64)) & 1 == 1)
            .unwrap_or(false)
    };

    println!("== 1. the digit-block decomposition (the (a0,a1) x (b1,b0) grids) ==");
    // the 16x16: row = fa = a0*4 + a1, col = fb = b1*4 + b0.
    // scale A: the 4x4 grid of (a0, b1) blocks, each block 4x4 = the
    // (a1, b0) cells; the per-block density tells the pattern alphabet
    for c in [0usize, 2, 15, 16] {
        println!("  --- c{} ---", c);
        for a0 in 0..4usize {
            let mut line = String::new();
            for b1 in 0..4usize {
                // the block: fa = a0*4+a1 (a1 0..3), fb = b1*4+b0 (b0 0..3)
                let mut density = 0usize;
                let mut row_pattern = String::new();
                for a1 in 0..4usize {
                    let fa = a0 * 4 + a1;
                    let mut r = 0usize;
                    let mut bits = String::new();
                    for b0 in 0..4usize {
                        let fb = b1 * 4 + b0;
                        if at(&masks[c], fa, fb) {
                            density += 1;
                            bits.push('#');
                            r += 1;
                        } else {
                            bits.push('.');
                        }
                    }
                    row_pattern.push_str(&bits);
                    row_pattern.push(' ');
                }
                let tag: String = match density {
                    0 => "     ".to_string(),
                    16 => "FULL ".to_string(),
                    _ => {
                        // the run alphabet: the rows' lit counts
                        let mut counts = Vec::new();
                        for a1 in 0..4usize {
                            let fa = a0 * 4 + a1;
                            let mut r = 0usize;
                            for b0 in 0..4usize {
                                if at(&masks[c], fa, b1 * 4 + b0) {
                                    r += 1;
                                }
                            }
                            counts.push(r);
                        }
                        format!("{:?}", counts)
                    }
                };
                line.push_str(&format!("[{} {:>9}] ", density, tag));
            }
            println!("    a0={}: {}", a0, line);
        }
    }

    println!();
    println!("== 2. the CG row's 48-column sparsity (the 6+6+36) ==");
    let rows = Rows::of_scenario(2, 4, 2, 4).expect("the scenario certifies");
    assert_eq!((rows.count(), rows.width()), (256, 49));
    for v in [0usize, 5, 64] {
        let row = rows.row(v);
        // the a-block (cols 0..6), the b-block (6..12), the joint (12..48)
        let strip = |lo: usize, hi: usize| -> String {
            (lo..hi)
                .map(|k| if row[k] != 0 { '#' } else { '.' })
                .collect()
        };
        println!("  v{}: a[{}] b[{}]", v, strip(0, 6), strip(6, 12));
        // the joint as a 6x6 grid
        for i in 0..6usize {
            let mut line = String::new();
            for j in 0..6usize {
                line.push(if row[12 + i * 6 + j] != 0 { '#' } else { '.' });
            }
            println!("         J[{}] {}", i, line);
        }
    }
}
