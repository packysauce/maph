use generalized_riemann_hypothesis::{BLANKS, bound, tree};
use proofcarry::binary::number;

fn main() {
    println!("Generalized Riemann hypothesis");
    println!("Every nontrivial zero of every Dirichlet L-function has real part one half.\n");

    println!("The argument, from the top down:\n");
    print!("{}", tree());

    println!("\nThe bound, computed from the tower:");
    println!("  q = 255:   (log2 255)^2   = {}", bound::<number!(255)>());
    println!(
        "  q = 65535: (log2 65535)^2 = {}",
        bound::<number!(65535)>()
    );
    println!("  and bits(q)^2 <= q^2 is checked, not asserted.");

    println!("\nBlanks to fill next:");
    for (index, blank) in BLANKS.iter().enumerate() {
        println!("  {}. {blank}", index + 1);
    }

    println!("\nOne leaf is cited. Two steps are wired. Two blanks are named.");
}
