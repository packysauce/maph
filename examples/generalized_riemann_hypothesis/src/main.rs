use generalized_riemann_hypothesis::{
    BLANKS, PROOF_BLANKS, bound, explicit_error, obligations, tree,
};
use proofcarry::binary::number;

fn main() {
    println!("Generalized Riemann hypothesis");
    println!("Every nontrivial zero of every Dirichlet L-function has real part one half.\n");

    println!("The argument, from the top down:\n");
    print!("{}", tree());

    println!("\nThe least-prime bound, computed from the tower:");
    println!("  q = 255:   (log2 255)^2   = {}", bound::<number!(255)>());
    println!(
        "  q = 65535: (log2 65535)^2 = {}",
        bound::<number!(65535)>()
    );

    println!("\nThe explicit formula's error term, square root squared away:");
    println!(
        "  x = 255:   x · (log2 x)^4 = {}",
        explicit_error::<number!(255)>()
    );
    println!(
        "  x = 65535: x · (log2 x)^4 = {}",
        explicit_error::<number!(65535)>()
    );
    println!("  and x <= x · (log2 x)^4 is checked for the numbers above.");

    println!("\nBlanks to fill next:");
    for (index, blank) in BLANKS.iter().enumerate() {
        println!("  {}. {blank}", index + 1);
    }

    println!("\nWhat proving it would take:\n");
    print!("{}", obligations());

    println!("\nThe proof-side blank:");
    for blank in PROOF_BLANKS {
        println!("  - {blank}");
    }

    println!(
        "\nConsequences: one leaf cited, three steps wired, two blanks named. Proving: one gap, positivity."
    );
}
