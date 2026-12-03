use odd_square_mod_eight::{odd_square_leaves_one, square_minus_one};
use proofcarry::binary::number;

fn main() {
    println!("Every odd square leaves one modulo eight:\n");
    println!("1² − 1 = {}", square_minus_one::<number!(1)>());
    println!("3² − 1 = {}", square_minus_one::<number!(3)>());
    println!("5² − 1 = {}", square_minus_one::<number!(5)>());
    println!("9² − 1 = {}", square_minus_one::<number!(9)>());
    println!("255² − 1 = {}", square_minus_one::<number!(255)>());

    println!("\n3:  {}", odd_square_leaves_one::<number!(3)>());
    println!("9:  {}", odd_square_leaves_one::<number!(9)>());
    println!("255: {}", odd_square_leaves_one::<number!(255)>());
    println!("\nDivisibility by eight is a shape: three zero bits at the bottom.");
}
