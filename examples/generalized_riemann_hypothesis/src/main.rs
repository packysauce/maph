use generalized_riemann_hypothesis::{
    ARGUMENT, BLANKS, PROOF_BLANKS, argument_ledger, bound, explicit_error, tree,
};
use proofcarry::binary::number;
use proofcarry::ledger::Kind;

fn main() {
    println!("Generalized Riemann hypothesis");
    println!("Every nontrivial zero of every Dirichlet L-function has real part one half.\n");

    println!("The argument graph — every node, and what it stands on:\n");
    print!("{}", argument_ledger());

    let graph = &ARGUMENT.graph;
    println!(
        "\n{} claims, {} cited, {} checked, {} blanks, {} edges.",
        graph.count(Kind::Claim),
        graph.count(Kind::Cited),
        graph.count(Kind::Checked),
        graph.count(Kind::Blank),
        graph.edge_count(),
    );

    println!("\nThe consequence tree, as types:\n");
    print!("{}", tree());

    println!("\nThe least-prime bound, computed from the tower:");
    println!("  q = 255:   (log2 255)^2   = {}", bound::<number!(255)>());
    println!(
        "  q = 65535: (log2 65535)^2 = {}",
        bound::<number!(65535)>()
    );

    println!("\nThe error term, square root squared away:");
    println!(
        "  x = 255:   x · (log2 x)^4 = {}",
        explicit_error::<number!(255)>()
    );
    println!(
        "  x = 65535: x · (log2 x)^4 = {}",
        explicit_error::<number!(65535)>()
    );

    println!("\nBlanks to fill next:");
    for (index, blank) in BLANKS.iter().enumerate() {
        println!("  {}. {blank}", index + 1);
    }
    for blank in PROOF_BLANKS {
        println!("  + {blank}");
    }

    println!(
        "\nThe explicit formula is the hinge: one type, two premises. The DAG renders as Mermaid via argument_mermaid()."
    );
}
