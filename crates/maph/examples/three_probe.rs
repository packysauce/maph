use maph::de_bruijn::de_bruijn_sequence;

/// The painted square: cell(r, c) = S[(c + t_r) % 256] with t quadratic.
fn painted(a: i64, b: i64) -> Vec<Vec<bool>> {
    let words = de_bruijn_sequence::<2, 8>();
    let s: Vec<bool> = words.iter().map(|w| (w >> 7) & 1 == 1).collect();
    let mut t = 0i64;
    let mut rows = Vec::with_capacity(256);
    for r in 0..256i64 {
        let mut row = Vec::with_capacity(256);
        for c in 0..256i64 {
            row.push(s[(((c + t) % 256 + 256) % 256) as usize]);
        }
        rows.push(row);
        t = (t + a + b * r) % 256; // e_r = a + b*r, prefix sums
    }
    rows
}

fn census(rows: &[Vec<bool>], m: usize, n: usize) -> usize {
    let (h, w) = (rows.len(), rows[0].len());
    let mut seen = std::collections::HashSet::new();
    for top in 0..h {
        for left in 0..w {
            let mut key: u64 = 0;
            for dy in 0..m {
                for dx in 0..n {
                    key = (key << 1) | rows[(top + dy) % h][(left + dx) % w] as u64;
                }
            }
            seen.insert(key);
        }
    }
    seen.len()
}

fn main() {
    let mut best = (0usize, (0i64, 0i64));
    let mut checked = 0usize;
    for b in (2..256).step_by(2) {
        for a in (1..256).step_by(2) {
            let rows = painted(a, b);
            let d = census(&rows, 4, 4);
            checked += 1;
            if d > best.0 {
                best = (d, (a, b));
                println!("new best: {d}/65536 at a={a} b={b}");
            }
        }
    }
    println!(
        "checked {checked} paintings; best = {}/65536 at a={} b={}",
        best.0, best.1.0, best.1.1
    );
}
