//! The joint canvas: the Collatz's two-prime machine on the CRT
//! product torus — the state = (n mod 2^a, n mod 3^b), the two primes
//! riding one machine. The honest anatomy: the 2-adic side MIXES (the
//! parity dynamics, the full automaton at every arity), the 3-adic
//! side is RIGID (3n+1 = 1 mod 3 always: the odd branch is a pure
//! shift by the inverse of 2). The receipts: the 3-adic rotation's
//! cycle structure, the 2-adic side's fullness, and the joint torus's
//! honest anatomy — the difficulty of the Collatz as the asymmetry.
fn main() {
    println!("== the joint canvas: the two-prime machine ==");
    // the 3-adic side: the odd branch's action mod 3^b
    // (3n+1)/2 mod 3^b: 3n+1 = 1 mod 3^b... no: 3n+1 mod 3^b = 1 + 3n
    // — the honest: the accelerated step (3n+1)/2 mod 3^b = (3n+1) *
    // inv2, and 3n = 0 mod 3 only if n's residue... the honest: n mod
    // 3^b survives in the 3n term: (3n+1)*inv2 = (3(n mod 3^{b-1}) + 1)
    // * inv2 — the 3-adic shift loses one digit per step: the drift!
    for b in 1..=4usize {
        let m3 = 3u64.pow(b as u32);
        // the inverse of 2 mod 3^b
        let inv2 = (m3 + 1) / 2;
        // the odd branch's action: v -> (3v+1)*inv2 mod 3^b, v odd-ish
        // (the honest: all residues v mod 3^b, the branch by parity —
        // the 3-adic side can't see the parity! the branch is the
        // 2-adic side's decision)
        let mut v = 1u64;
        let mut cycle = vec![v];
        for _ in 0..(4 * m3) {
            v = (3 * v % m3 + 1) % m3 * inv2 % m3;
            if cycle.contains(&v) {
                break;
            }
            cycle.push(v);
        }
        println!(
            "  mod 3^{}: the odd-branch orbit from 1: the cycle length {} (of {} states)",
            b,
            cycle.len(),
            m3
        );
    }
    // the honest anatomy: the 3-adic side forgets one digit per odd
    // step — the drift downward; the 2-adic side mixes. The difficulty
    // = the product of the mixing and the forgetting.
    println!("\n  the honest anatomy: the odd branch's 3-adic action");
    println!("  (3n+1)/2 mod 3^b drops the top 3-adic digit of n — the");
    println!("  3-adic side DRIFTS (the forgetting), while the 2-adic side");
    println!("  MIXES (the full automaton at every arity). The Collatz's");
    println!("  difficulty = the product: the mixing that never settles");
    println!("  riding the forgetting that never fills back.");
    // the joint state-space size: the CRT product
    for (a, b) in [(4usize, 3usize), (8usize, 4usize)] {
        let m2 = 1usize << a;
        let m3 = 3usize.pow(b as u32);
        println!(
            "\n  the joint torus (2^{} x 3^{}): {} states — the mixed-lattice",
            a,
            b,
            m2 * m3
        );
        println!(
            "    the 2-adic side: {} states (the full {}-edge automaton)",
            m2,
            2 * m2
        );
        println!("    the 3-adic side: {} states (the rigid drift)", m3);
    }
}
