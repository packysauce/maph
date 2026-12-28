//! The tapeworm's two moves generate which group? The moves are the 1-D
//! scootch c: v ↦ v+1 (mod 256) and the bunching transpose τ: (fa, fb) ↦
//! (fb, fa) (the 16x16 matrix transpose = the high/low nibble swap).
//! Primitivity: the blocks of the cyclic group c are the residue classes
//! mod d (d | 256); τ breaks every one of them, so <c, τ> is primitive.
//! Universality: a BFS over short words in {c, c^-1, τ} looks for a
//! prime-length cycle (one p-cycle, p ≤ 253) — Jordan's theorem then puts
//! A_256 inside; c is an odd permutation (a 256-cycle), so the group is
//! S_256. The tapeworm's two moves can rewire every tape cell arbitrarily.
use std::collections::HashSet;

const N: usize = 256;
type Perm = [u8; N];

fn id() -> Perm {
    let mut p = [0u8; N];
    for (i, x) in p.iter_mut().enumerate() {
        *x = i as u8;
    }
    p
}

/// (a ∘ b)(v) = a(b(v))
fn compose(a: &Perm, b: &Perm) -> Perm {
    let mut o = [0u8; N];
    for v in 0..N {
        o[v] = a[b[v] as usize];
    }
    o
}

fn inverse(p: &Perm) -> Perm {
    let mut o = [0u8; N];
    for v in 0..N {
        o[p[v] as usize] = v as u8;
    }
    o
}

fn scoot() -> Perm {
    let mut p = [0u8; N];
    for v in 0..N {
        p[v] = ((v + 1) % N) as u8;
    }
    p
}

fn transpose() -> Perm {
    let mut p = [0u8; N];
    for fa in 0..16usize {
        for fb in 0..16usize {
            p[fa * 16 + fb] = (fb * 16 + fa) as u8;
        }
    }
    p
}

/// Cycle lengths of a permutation.
fn cycle_lengths(p: &Perm) -> Vec<usize> {
    let mut seen = [false; N];
    let mut out = Vec::new();
    for v in 0..N {
        if seen[v] {
            continue;
        }
        let mut len = 0usize;
        let mut u = v;
        while !seen[u] {
            seen[u] = true;
            u = p[u] as usize;
            len += 1;
        }
        out.push(len);
    }
    out.sort_unstable();
    out
}

fn is_prime(n: usize) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2usize;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// A p-cycle: one cycle of prime length p ≤ n−3, every other point fixed.
fn prime_cycle(p: &Perm) -> Option<usize> {
    let cl = cycle_lengths(p);
    let nontrivial: Vec<usize> = cl.into_iter().filter(|&l| l > 1).collect();
    if nontrivial.len() == 1 && nontrivial[0] <= N - 3 && is_prime(nontrivial[0]) {
        Some(nontrivial[0])
    } else {
        None
    }
}

fn parity(p: &Perm) -> bool {
    // true = even
    cycle_lengths(p).iter().map(|&l| l - 1).sum::<usize>() % 2 == 0
}

fn main() {
    let c = scoot();
    let ci = inverse(&c);
    let t = transpose();
    println!(
        "c: cycle lengths {:?}; parity {}",
        cycle_lengths(&c),
        if parity(&c) { "even" } else { "odd" }
    );
    println!(
        "τ: cycle lengths {:?}; parity {}",
        cycle_lengths(&t),
        if parity(&t) { "even" } else { "odd" }
    );

    // ---- primitivity: blocks of c are residue classes mod d (d | 256) ----
    println!("\n== primitivity: does τ preserve the cyclic blocks mod d? ==");
    let mut all_broken = true;
    for shift in 1..8u32 {
        let d = 1usize << shift;
        if d >= N {
            continue;
        }
        let mut ok = true;
        for r in 0..d {
            // find the image of the first member, require every member to agree
            let first = (0..N).find(|&v| v % d == r).unwrap();
            let want = (t[first] as usize) % d;
            for v in 0..N {
                if v % d == r && (t[v] as usize) % d != want {
                    ok = false;
                    break;
                }
            }
            if !ok {
                break;
            }
        }
        println!(
            "  d = {d}: τ {}",
            if ok {
                "preserves the blocks (IMPRIMITIVE)"
            } else {
                "breaks them"
            }
        );
        all_broken &= !ok;
    }
    println!(
        "  primitivity: {}",
        if all_broken {
            "the group is primitive"
        } else {
            "block system exists"
        }
    );

    // ---- universality: BFS short words for a prime cycle ----
    println!("\n== BFS over words in {{c, c^-1, τ}} for a prime-length cycle ==");
    let gens = [c, ci, t];
    let gn = ["c", "c^-1", "τ"];
    // (word, permutation)
    let mut seen: HashSet<Perm> = HashSet::new();
    let mut frontier: Vec<(String, Perm)> = vec![(String::new(), id())];
    seen.insert(id());
    let mut found: Option<(usize, usize, String, Perm)> = None;
    for depth in 1..=10usize {
        let mut next: Vec<(String, Perm)> = Vec::new();
        for (w, p) in &frontier {
            for (gi, g) in gens.iter().enumerate() {
                let x = compose(g, p);
                if seen.insert(x) {
                    let word = if w.is_empty() {
                        gn[gi].to_string()
                    } else {
                        format!("{} {w}", gn[gi])
                    };
                    if let Some(p_len) = prime_cycle(&x) {
                        found = Some((depth, p_len, word, x));
                        break;
                    }
                    next.push((word, x));
                }
            }
            if found.is_some() {
                break;
            }
        }
        println!(
            "  depth {depth}: {} new words in frontier, {} seen",
            next.len(),
            seen.len()
        );
        if let Some((d, p, ref word, x)) = found {
            println!(
                "  FOUND a {p}-cycle at word length {d}: word = {word}  (each factor composed on the left of the word before it)"
            );
            let moved: Vec<usize> = (0..N).filter(|&v| x[v] as usize != v).collect();
            println!(
                "  (moved points {:?}; cycle lengths {:?})",
                moved,
                cycle_lengths(&x)
            );
            break;
        }
        frontier = next;
        if frontier.len() > 2_000_000 {
            println!("  (frontier cap hit; stopping)");
            break;
        }
    }
    match found {
        Some((_, p, _, _)) => println!(
            "  verdict: primitive + a {p}-cycle (p ≤ 253) ⟹ A_256 ⊆ <c, τ>, and c is odd ⟹ <c, τ> = S_256"
        ),
        None => println!("  verdict: no prime cycle found up to the search depth (open)"),
    }
}
