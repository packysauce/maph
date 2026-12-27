//! The addressbook's Morton page: every vertex addressed by the
//! Z-order interleave of its answer digits — v_morton =
//! tower::interleave(fa, fb) instead of the concatenated fa*16+fb.
//! The crate's own const-checked primitive (tower::interleave, the
//! registry's round_trips claim) is the engine; the session's
//! instruments stop re-inventing concatenated addresses. The receipt:
//! the locality demonstration — the plane-neighbors' Morton addresses
//! cluster (the spatial order), the concatenated form's do not.
use maph::number::tower::{coefficient_of, exponent_of, interleave};
use maph::search::gale_dd::parse_checkpoint_file;

fn main() {
    // the Morton addresses of all 256 vertices: v_morton = the
    // interleave of (fa, fb), and the inverse read
    let mut morton_of: Vec<u64> = Vec::with_capacity(256);
    for fa in 0..16u32 {
        for fb in 0..16u32 {
            morton_of.push(interleave(fa, fb));
        }
    }
    println!("== the addressbook's Morton page: the vertices in the Z-order ==");
    // the first 16 Morton addresses in order: the (fa, fb) pairs they
    // name — the locality: the small mortons = the small fb swings
    for (rank, &m) in morton_of.iter().enumerate().take(16) {
        let fa = coefficient_of(m as u64);
        let fb = exponent_of(m as u64);
        println!(
            "  morton {:04x} = (fa {}, fb {})   // the plane-order: the neighbor planes",
            m, fa, fb
        );
    }
    // the locality receipt: the 4-neighborhood of the vertex (fa, fb)
    // in the Morton order vs the concatenated order — the mean
    // |address distance| of the neighbors
    let mean_neighbor_spread = |addr_of: &dyn Fn(u32, u32) -> u64| -> f64 {
        let mut total = 0.0f64;
        let mut count = 0usize;
        for fa in 1..15u32 {
            for fb in 1..15u32 {
                let a = addr_of(fa, fb);
                let mut local = 0.0;
                let n4 = [
                    addr_of(fa + 1, fb),
                    addr_of(fa - 1, fb),
                    addr_of(fa, fb + 1),
                    addr_of(fa, fb - 1),
                ];
                for x in n4 {
                    local += (x as i64 - a as i64).unsigned_abs() as f64;
                }
                total += local / 4.0;
                count += 1;
            }
        }
        total / count as f64
    };
    let morton_spread = mean_neighbor_spread(&|fa, fb| interleave(fa, fb));
    let concat_spread = mean_neighbor_spread(&|fa, fb| (fa * 16 + fb) as u64);
    println!(
        "  the 4-neighborhood's mean address spread: morton {:.1} vs concatenated {:.1}",
        morton_spread, concat_spread
    );
    // the five-field fork address, Morton-packed: the (class, phase)
    // interleaved, the move-bit as the word's top bit
    println!("== the fork's five-field address, packed ==");
    let (class, rung, move_bit, phase) = (16u32, 4u32, 1u32, 27u32);
    let packed = interleave(class, phase) | ((move_bit as u64) << 63);
    let back_class = coefficient_of(packed & !(1u64 << 63));
    let back_phase = exponent_of(packed & !(1u64 << 63));
    println!(
        "  (2,4,2,4).r{}.c{}.{} <- phase {}: word {:016x} (the class and the phase interleaved, the move-bit on top)",
        rung,
        class,
        if move_bit == 1 { "up" } else { "down" },
        phase,
        packed
    );
    assert_eq!(back_class, class, "the packed class round-trips");
    assert_eq!(back_phase, phase, "the packed phase round-trips");
    println!("  the round-trip: exact");
    // the honest note: the machine's masks unchanged — the Morton is
    // the addressing's upgrade, not the data's
    let (_s, _r, masks) = parse_checkpoint_file(std::path::Path::new(
        "/Users/packy/haskell-playground/cert/bell_2244_34classes.masks",
    ))
    .expect("the checkpoint");
    let m0: u32 = masks[0].iter().map(|w| w.count_ones()).sum::<u32>() as u32;
    println!(
        "  the machine's data untouched: c0's m = {} (the certified mask, the addressing alone moved)",
        m0
    );
}
