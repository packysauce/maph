use maph::ledger::Kind;
use maph::ratio::gcd;
use shors_algorithm::{
    ARGUMENT, SOURCE, SOURCE_CHECK, STATEMENT, argument_ledger, order, read_out, residue, transform,
};

fn main() {
    println!("Shor's algorithm");
    println!("{STATEMENT}.\n");

    println!("The argument graph — every node, and what it stands on:\n");
    print!("{}", argument_ledger());
    let graph = &ARGUMENT.graph;
    println!(
        "\n{} claim, {} checked, {} cited, {} blank, {} edges.",
        graph.count(Kind::Claim),
        graph.count(Kind::Checked),
        graph.count(Kind::Cited),
        graph.count(Kind::Blank),
        graph.edge_count(),
    );

    println!("\nThe order, half of it, and the two gcds, for every unit modulo 15:");
    println!("    a   r   a^(r/2)   gcd(-1)   gcd(+1)");
    let mut a = 1usize;
    while a < 15 {
        if gcd(a, 15) == 1 {
            match order(a, 15, 8) {
                Some(r) if r % 2 == 0 => {
                    let half = residue(a, r / 2, 15);
                    println!(
                        "  {a:>3} {r:>3}   {half:>6}   {:>7}   {:>7}",
                        gcd(half - 1, 15),
                        gcd(half + 1, 15),
                    );
                }
                Some(r) => println!("  {a:>3} {r:>3}   {:>6}   {:>7}   {:>7}", "-", "-", "-"),
                None => println!("  {a:>3}   ?"),
            }
        }
        a += 1;
    }
    println!("\nSix of the eight units give a factor. The failures are 1 (order one, odd)");
    println!("and -1 = 14 (half the order lands on -1): the two ways the certificate refuses.");

    println!(
        "\nThe transform of a comb, exactly, in Z[zeta_8] (weight |F(k)|^2 at each frequency):"
    );
    for (offset, r) in [(1usize, 4usize), (3usize, 2usize)] {
        print!("  period {r}, offset {offset}:  k =");
        let mut k = 0usize;
        while k < 8 {
            match transform(k, offset, r).squared_modulus() {
                Some(weight) => print!(" {weight}"),
                None => print!(" ?"),
            }
            k += 1;
        }
        println!();
    }
    println!("  r teeth of weight (Q/r)^2, spaced Q/r apart: a sample lands on a multiple of Q/r.");

    println!("\nThe readout, Q = 16, the least fraction with denominator at most 4:");
    println!("     y   fraction   denominator   the period");
    let mut seen: Vec<(usize, usize)> = Vec::new();
    let mut a = 1usize;
    while a < 15 {
        if gcd(a, 15) == 1 {
            if let Some(r) = order(a, 15, 8) {
                let mut m = 1usize;
                while m < r {
                    if gcd(m, r) == 1 && !seen.contains(&(r, m)) {
                        seen.push((r, m));
                    }
                    m += 1;
                }
            }
        }
        a += 1;
    }
    for (r, m) in seen {
        let y = m * 16 / r;
        let (p, q) = read_out(y, 16, 4);
        println!("  {y:>4}       {p}/{q}       {q:<11}   {r}");
    }
    println!("  every unit's tooth is one of these rows, and every row reads back its own period.");

    println!("\nCited: {SOURCE}");
    println!("What it is worth: {SOURCE_CHECK}.");
}
