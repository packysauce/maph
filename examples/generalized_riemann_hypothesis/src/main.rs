use generalized_riemann_hypothesis::{BLANKS, tree};

fn main() {
    println!("Generalized Riemann hypothesis");
    println!("Every nontrivial zero of every Dirichlet L-function has real part one half.\n");

    println!("The argument, from the top down:\n");
    print!("{}", tree());

    println!("\nBlanks to fill next:");
    for (index, blank) in BLANKS.iter().enumerate() {
        println!("  {}. {blank}", index + 1);
    }

    println!("\nOne leaf is cited. Two steps are wired. Two blanks are named.");
}
