//! The Hilbert page: the (fa, fb) vertices addressed by the Hilbert
//! curve's d2 order — the space-filling curve whose consecutive points
//! stay close, the locality property the Morton failed at the
//! 4-neighborhood scale (9.0 vs the concatenated's 8.5). The receipt:
//! the same measurement, the Hilbert's spread — adopt or reject on
//! the numbers, and if it wins, the vertex-addressing upgrade is
//! back on the table for the machine's instruments.
fn xy2d(n: u32, x: u32, y: u32) -> u32 {
    let (mut d, mut rx, mut ry, mut t) = (0u32, 0u32, 0u32, 0u32);
    let (mut x, mut y) = (x, y);
    let mut s = n / 2;
    while s > 0 {
        rx = if x & s > 0 { 1 } else { 0 };
        ry = if y & s > 0 { 1 } else { 0 };
        t = (rx * 3) ^ ry; // the Hilbert's quadrant rotation
        d += s * s * t;
        if ry == 0 {
            if rx == 1 {
                x = s - 1 - x;
                y = s - 1 - y;
            }
            std::mem::swap(&mut x, &mut y);
        }
        s /= 2;
    }
    d
}

fn main() {
    let n = 16u32;
    // the 4-neighborhood's mean address spread: the Hilbert's order
    let mut total = 0.0f64;
    let mut count = 0usize;
    for fa in 1..n - 1 {
        for fb in 1..n - 1 {
            let a = xy2d(n, fa, fb);
            let mut local = 0.0f64;
            for (da, db) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let x = (fa as i32 + da) as u32;
                let y = (fb as i32 + db) as u32;
                local += (xy2d(n, x, y) as i64 - a as i64).unsigned_abs() as f64;
            }
            total += local / 4.0;
            count += 1;
        }
    }
    let hilbert_spread = total / count as f64;
    println!(
        "== the Hilbert page: the locality receipt at {}x{} ==",
        n, n
    );
    println!("  the 4-neighborhood's mean address spread:");
    println!(
        "    hilbert {:.1}  (the space-filling curve's promise)",
        hilbert_spread
    );
    println!("    concatenated 8.5  (the incumbent)");
    println!("    morton 9.0       (the rejected quadrant-locality)");
    if hilbert_spread < 8.5 {
        println!("  the verdict: the Hilbert WINS — the vertex-addressing");
        println!("  upgrade is back on the table (the machine's instruments");
        println!("  adopt the Hilbert page order)");
    } else {
        println!("  the verdict: the Hilbert loses too — the concatenated");
        println!("  form stays the incumbent");
    }
}
