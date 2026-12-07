use dirichlet_mod_four::{ARGUMENT, SOURCE, SOURCE_CHECK, STATEMENT, argument_ledger, tree};
use maph::character::characters_mod_four;
use maph::ledger::Kind;
use maph::progression::TableIsWellFormed;
use maph::progression::{Progresses, StaysClearOfZero, reciprocal_sum_in_class};

fn main() {
    // the argument is assembled: every row has a sentence and a supplier, and the count is
    // the table's own
    let _ = TableIsWellFormed::<13>::witness();

    println!("Dirichlet, modulus four");
    println!("{STATEMENT}.\n");
    println!("Source: {SOURCE}");
    println!("{SOURCE_CHECK}\n");

    println!("The argument graph — every node, and what it stands on:\n");
    print!("{}", argument_ledger());

    let graph = &ARGUMENT.graph;
    println!(
        "\n{} claims, {} cited, {} checked, {} blank, {} edges.",
        graph.count(Kind::Claim),
        graph.count(Kind::Cited),
        graph.count(Kind::Checked),
        graph.count(Kind::Blank),
        graph.edge_count(),
    );

    println!("\nThe consequence tree, as types:\n");
    print!("{}", tree());

    println!("\nA prime of each odd class, found by the compiler:");
    // Const generics cannot take a loop variable, so each bound is written out — and
    // the gate is discharged at each one.
    let _ = Progresses::<10, 1>::witness();
    let _ = Progresses::<10, 3>::witness();
    println!(
        "  above    10:  {} = 1 mod 4,  {} = 3 mod 4",
        Progresses::<10, 1>::prime(),
        Progresses::<10, 3>::prime()
    );
    let _ = Progresses::<100, 1>::witness();
    let _ = Progresses::<100, 3>::witness();
    println!(
        "  above   100:  {} = 1 mod 4,  {} = 3 mod 4",
        Progresses::<100, 1>::prime(),
        Progresses::<100, 3>::prime()
    );
    let _ = Progresses::<1_000, 1>::witness();
    let _ = Progresses::<1_000, 3>::witness();
    println!(
        "  above  1000:  {} = 1 mod 4,  {} = 3 mod 4",
        Progresses::<1_000, 1>::prime(),
        Progresses::<1_000, 3>::prime()
    );
    let _ = Progresses::<10_000, 1>::witness();
    let _ = Progresses::<10_000, 3>::witness();
    println!(
        "  above 10000:  {} = 1 mod 4,  {} = 3 mod 4",
        Progresses::<10_000, 1>::prime(),
        Progresses::<10_000, 3>::prime()
    );

    println!("\nThe character, which is what tells the classes apart:");
    for a in [1usize, 2, 3, 4, 5] {
        let [principal, other] = characters_mod_four(a);
        println!("  a = {a}:  principal {principal:?},   chi {other:?}");
    }

    println!("\nThe nonvanishing, as arithmetic:");
    println!(
        "  the first eleven partial sums stay above a half: {:?}",
        StaysClearOfZero::<11>::value()
    );

    println!("\nThe reciprocals, which are where the citation starts:");
    for up_to in [1_000usize, 100_000, 1_000_000] {
        println!(
            "  up to {up_to:>8}:  class 1 {:.4},   class 3 {:.4}",
            reciprocal_sum_in_class(1, up_to),
            reciprocal_sum_in_class(3, up_to)
        );
    }

    println!("\nEvery step is a gate; the gates bottom out at two principles:");
    print!("{}", maph::foundation::report());

    println!("\nWhat this argument needed from the reals:");
    print!("{}", maph::real::report());

    println!("\nThe argument, assembled — every step and who supplies it:");
    print!("{}", maph::progression::report());
}
