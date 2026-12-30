//! The interleaved bit order and the float reinterpret cast: what survives.
//!
//! Measured here (8-digit receipts, run with `--nocapture`):
//!  1. `key(f)` (x >= 0: bits ^ sign bit; x < 0: !bits) is monotone and equals
//!     `f32::total_cmp` order on specials and 200k random pairs.
//!  2. Inside one binade the key's low bits ARE the mantissa verbatim, so the
//!     interleave of two float keys is the mantissa interleave under fixed
//!     high bits: the dyadic address lifts into the float square unchanged.
//!  3. An aligned pair of key blocks (2^a in x, 2^b in y) is ONE contiguous
//!     run iff a == b or a == b + 1; otherwise the run count is 2^(a-b-1)
//!     (a > b) or 2^(b-a) (b > a). Asymmetric: x owns the even bits.
//!  4. A value-dyadic cell contained in a binade is one aligned key block
//!     (verified in f32: [1,1.25), [1,1.125), ...); a cell that STRADDLES a
//!     binade boundary is not ([1.5,2.5) = blocks 2^22 + 2^23), and its toy
//!     square splits into 5 runs. Hence: dyadic intervals of the address
//!     module stay contiguous under the float key exactly while they stay in
//!     one binade; the float's own contiguous cells are the binade-local
//!     (mantissa-prefix) cells, i.e. the shared-exponent interleave.

use maph::tower::interleave;

/// Order-preserving bit image of an f32 (IEEE totalOrder order).
fn key(x: f32) -> u32 {
    let b = x.to_bits();
    if b >> 31 == 1 { !b } else { b ^ 0x8000_0000 }
}

fn from_key(k: u32) -> f32 {
    let b = if k >> 31 == 1 { k ^ 0x8000_0000 } else { !k };
    f32::from_bits(b)
}

fn fmort(x: f32, y: f32) -> u64 {
    interleave(key(x), key(y))
}

/// Number of maximal contiguous runs in a sorted list of integers.
fn runs(mut keys: Vec<u64>) -> usize {
    keys.sort_unstable();
    keys.dedup();
    let mut count = 0usize;
    for (i, &k) in keys.iter().enumerate() {
        if i == 0 || k != keys[i - 1] + 1 {
            count += 1;
        }
    }
    count
}

/// Largest power-of-two block decomposition of the integer interval [lo, hi):
/// returns the list of (start, size) aligned blocks.
fn dyadic_blocks(lo: u32, hi: u32) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut at = lo;
    while at < hi {
        let rem = hi - at;
        let align = if at == 0 {
            1 << 31
        } else {
            at & at.wrapping_neg()
        };
        let mut size = align.min(1 << 31);
        while size > rem {
            size >>= 1;
        }
        out.push((at, size));
        at += size;
    }
    out
}

#[test]
fn the_order_preserving_bit_image_is_monotone() {
    // special values in the expected total order
    let specials: [f32; 12] = [
        f32::from_bits(0xffff_ffff), // -NaN
        f32::NEG_INFINITY,
        -1.0,
        -f32::from_bits(1),
        -0.0,
        0.0,
        f32::from_bits(1),
        f32::MIN_POSITIVE,
        1.0,
        f32::MAX,
        f32::INFINITY,
        f32::from_bits(0x7fc0_0000), // +NaN
    ];
    for w in specials.windows(2) {
        assert_eq!(
            key(w[0]).cmp(&key(w[1])),
            w[0].total_cmp(&w[1]),
            "specials disagree: {w:?}"
        );
    }
    // dense sampled sweep of the whole bit space, pairs checked against total_cmp
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut prev = 0u32;
    for i in 0..200_000u32 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let a = (state >> 32) as u32;
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let b = if i == 0 { prev } else { (state >> 32) as u32 };
        prev = a;
        let fa = from_key(a);
        let fb = from_key(b);
        assert_eq!(
            a.cmp(&b),
            fa.total_cmp(&fb),
            "key order and total_cmp disagree on {a:#010x} / {b:#010x}"
        );
    }
    println!("key order == f32::total_cmp on specials + 200,000 random pairs");
}

#[test]
fn within_a_binade_the_key_is_the_mantissa() {
    // For x in [1, 2): bits() = 0x3f800000 | mant, key = 0xbf800000 | mant,
    // so the high bits are fixed and interleaved high bits are fixed too:
    // the order is exactly interleave(mant_x, mant_y).
    let mut state = 0x1234_5678_9abc_def0u64;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 32) as u32
    };
    let mut mismatches = 0usize;
    for _ in 0..200_000 {
        let ax = 1.0f32 + (next() & 0x7f_ffff) as f32 / 8388608.0;
        let ay = 1.0f32 + (next() & 0x7f_ffff) as f32 / 8388608.0;
        let bx = 1.0f32 + (next() & 0x7f_ffff) as f32 / 8388608.0;
        let by = 1.0f32 + (next() & 0x7f_ffff) as f32 / 8388608.0;
        let mx = ax.to_bits() & 0x7f_ffff;
        let my = ay.to_bits() & 0x7f_ffff;
        let nx = bx.to_bits() & 0x7f_ffff;
        let ny = by.to_bits() & 0x7f_ffff;
        let lhs = fmort(ax, ay) < fmort(bx, by);
        let rhs = interleave(mx, my) < interleave(nx, ny);
        if lhs != rhs {
            mismatches += 1;
        }
    }
    assert_eq!(mismatches, 0, "the lift of the mantissa interleave moved");
    // and the key's low 23 bits are the mantissa verbatim
    for m in [0u32, 1, 12345, 0x7f_ffff] {
        let x = f32::from_bits(0x3f80_0000 | m);
        assert_eq!(key(x), 0xbf80_0000 | m);
    }
    println!(
        "within a binade fmort order == interleave(mantissa_x, mantissa_y); 0 mismatches in 200k pairs"
    );
}

#[test]
fn block_runs_follow_the_size_difference() {
    // A contiguous run of interleaved keys is the low bits of the word free:
    // bit 0 = x bit 0, bit 1 = y bit 0, bit 2 = x bit 1, ... So an aligned
    // block pair (2^a in x, 2^b in y) is ONE run iff a == b or a == b + 1
    // (x may be one bit coarser — it owns the even bits from bit 0 up).
    // Otherwise the run count is 2^(a-b-1) when a > b, and 2^(b-a) when b > a.
    for base in [0u32, 0x3000_0000u32] {
        for a in 0..=5u32 {
            for b in 0..=5u32 {
                let mut keys = Vec::new();
                for x in base..base + (1u32 << a) {
                    for y in
                        base.wrapping_add(0x2000_0000)..base.wrapping_add(0x2000_0000) + (1u32 << b)
                    {
                        keys.push(interleave(x, y));
                    }
                }
                let r = runs(keys);
                let predicted = if a == b {
                    1
                } else if a > b {
                    1usize << (a - b - 1)
                } else {
                    1usize << (b - a)
                };
                assert_eq!(r, predicted, "run count at a={a} b={b} base={base:#x}");
            }
        }
    }
    // asymmetry witness: x coarser by one bit is ONE run, y coarser by one is not
    let mut k1 = Vec::new();
    for x in 0..4u32 {
        for y in 0..2u32 {
            k1.push(interleave(x, y));
        }
    }
    let mut k2 = Vec::new();
    for x in 0..2u32 {
        for y in 0..4u32 {
            k2.push(interleave(x, y));
        }
    }
    assert_eq!(runs(k1.clone()), 1);
    assert_eq!(runs(k2.clone()), 2);
    k1.sort_unstable();
    k2.sort_unstable();
    assert_eq!(k1, vec![0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(k2, vec![0, 1, 2, 3, 8, 9, 10, 11]);
}

#[test]
fn value_dyadic_cells_in_a_toy_float() {
    // toy float: sign 1, exponent 3 (bias 3), mantissa 4 bits -> 128 positive patterns
    let toy_value = |bits: u32| -> f64 {
        let e = (bits >> 4) & 0x7;
        let m = bits & 0xf;
        if e == 0 {
            (m as f64) / 16.0 * 2f64.powi(1 - 3)
        } else {
            (1.0 + m as f64 / 16.0) * 2f64.powi(e as i32 - 3)
        }
    };
    // check toy key monotone (for exponents 0..=6; 7 = inf/NaN)
    let mut prev = f64::NEG_INFINITY;
    for bits in 0..0x70u32 {
        let v = toy_value(bits);
        assert!(
            v > prev,
            "toy values not increasing at {bits:#x}: {v} <= {prev}"
        );
        prev = v;
    }
    // keys inside the toy float in value order are the bit patterns themselves
    let keys_in = |lo: f64, hi: f64| -> Vec<u32> {
        (0..0x70u32)
            .filter(|&b| {
                let v = toy_value(b);
                v >= lo && v < hi
            })
            .collect()
    };
    let toy_runs = |ix: &[u32], iy: &[u32]| -> usize {
        let mut ks = Vec::new();
        for &x in ix {
            for &y in iy {
                ks.push(interleave(x, y));
            }
        }
        runs(ks)
    };
    // a grid of dyadic value intervals
    let intervals: Vec<(f64, f64)> = vec![
        (0.5, 1.0),
        (1.0, 1.5),
        (1.5, 2.0),
        (1.0, 2.0),
        (1.5, 2.5), // crosses the binade boundary
        (2.0, 2.5),
        (2.0, 3.0),
        (1.75, 2.25),
        (1.5, 2.25),
        (1.25, 2.5),
    ];
    println!("\ntoy-float dyadic value cells (exp 3, mant 4, bias 3; 112 finite values)");
    println!("cell x  x cell y : n_x x n_y keys | runs | x key blocks, y key blocks");
    for &(lo, hi) in &intervals {
        for &(lo2, hi2) in &intervals {
            let ix = keys_in(lo, hi);
            let iy = keys_in(lo2, hi2);
            if ix.is_empty() || iy.is_empty() {
                continue;
            }
            let blocks_x = dyadic_blocks(ix[0], ix[ix.len() - 1] + 1);
            let blocks_y = dyadic_blocks(iy[0], iy[iy.len() - 1] + 1);
            let r = toy_runs(&ix, &iy);
            println!(
                "[{lo:.2},{hi:.2}) x [{lo2:.2},{hi2:.2}) : {} x {} keys | runs {:>3} | x blocks {:?} y blocks {:?}",
                ix.len(),
                iy.len(),
                r,
                blocks_x,
                blocks_y
            );
        }
    }
    // sanity: the aligned same-binade dyadic squares are one run
    let sq = keys_in(1.0, 1.5);
    assert_eq!(toy_runs(&sq, &sq), 1, "the aligned dyadic square split");
    let sq2 = keys_in(1.0, 2.0);
    assert_eq!(toy_runs(&sq2, &sq2), 1, "the full-binade square split");
    // the cross-binade dyadic half [1.5,2.0) is aligned; [1.5,2.5) is not
    let a = keys_in(1.5, 2.0);
    let b = keys_in(2.0, 2.5);
    assert_eq!(toy_runs(&a, &a), 1);
    let c = keys_in(1.5, 2.5);
    let r_cross = toy_runs(&c, &c);
    println!("cross-binade [1.5,2.5) x itself: runs = {r_cross}");
    assert!(
        r_cross > 1,
        "a cross-binade cell unexpectedly stayed one run"
    );
}

#[test]
fn f32_value_dyadic_cell_key_blocks() {
    // real f32: what key interval does a value-dyadic cell at scale 2^-p give?
    // inside a binade [1,2), cell [1 + j*2^-p, 1 + (j+1)*2^-p)
    println!("\nf32 value-dyadic cells in [1,2): key interval and dyadic blocks");
    for p in [2u32, 3, 4, 20, 21] {
        for j in [0u32, 1, 2] {
            let lo = 1.0f32 + j as f32 * 2f32.powi(-(p as i32));
            let hi = 1.0f32 + (j + 1) as f32 * 2f32.powi(-(p as i32));
            if hi > 2.0 {
                continue;
            }
            // first float >= lo, first >= hi
            let klo = key(lo);
            let khi = key(hi);
            let n = khi - klo;
            let blocks = dyadic_blocks(klo, khi);
            let aligned = n.is_power_of_two() && (klo % n == 0);
            assert!(
                aligned && blocks.len() == 1,
                "binade dyadic cell not one aligned key block: p={p} j={j}"
            );
            println!(
                "p={p:>2} j={j}: value [{lo:.6},{hi:.6}) key [{klo:#010x},{khi:#010x}) n={n} blocks={:?} aligned={aligned}",
                blocks
            );
        }
    }
    // cross-binade cell: [1.5, 2.5): key interval and blocks
    let klo = key(1.5f32);
    let khi = key(2.5f32);
    let blocks = dyadic_blocks(klo, khi);
    println!(
        "cross-binade [1.5,2.5): key [{klo:#010x},{khi:#010x}) n={} blocks={:?}",
        khi - klo,
        blocks
    );
    assert!(
        blocks.len() > 1,
        "cross-binade cell was a single dyadic block"
    );
}
