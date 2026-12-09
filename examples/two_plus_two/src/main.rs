use two_plus_two::{ALSO, THEOREM};

fn main() {
    println!("2 + 2 = 4\n");
    println!("The claim is a type: `SameNumber<{{ 2 + 2 }}, 4>`.");
    println!(
        "Its only maker is `refl`, and `refl` exists for `SameNumber<N, N>` alone — so whether the"
    );
    println!(
        "two sides are equal is decided by the compiler's arithmetic, not by a comparison at run time.\n"
    );

    let _ = THEOREM;
    println!("held:  SameNumber<{{ 2 + 2 }}, 4>");
    let _ = ALSO;
    println!("held:  SameNumber<{{ 255 + 1 }}, {{ 2 * 128 }}>");

    println!("\nMove either side by one and there is no term to write. That is the whole proof.");
    println!("Every other crate in `examples/` is this shape with more steps.");
}
