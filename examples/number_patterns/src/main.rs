use number_patterns::{Neighbors, neighbors_multiply_even, odd_square_is_odd, square_of, tower};
use proofcarry::binary::{Next, Shape, bits, is_odd, number};
use proofcarry::typed::{ProofView, Tree};

type Three = number!(3);
type TwoFiftyFive = number!(255);

const THREE_SQUARED: usize = square_of::<Three>();
const TWO_FIFTY_FIVE_SQUARED: usize = square_of::<TwoFiftyFive>();
const NEIGHBORS: Neighbors<8> = Neighbors::new();

fn main() {
    println!("Squares of odd numbers");
    println!("3 × 3 = {THREE_SQUARED}");
    println!("255 × 255 = {TWO_FIFTY_FIVE_SQUARED}");
    println!("3² is {}", odd_square_is_odd::<Three>());
    println!("255² is {}", odd_square_is_odd::<TwoFiftyFive>());

    println!("\nThe tower that spells 255:");
    print!("{}", tower::<TwoFiftyFive>());
    println!("bits(255) = {}", bits::<TwoFiftyFive>());
    println!("is_odd(255) = {}", is_odd::<TwoFiftyFive>());

    println!("\nNeighbors, one pair at a time:");
    print!("{}", NEIGHBORS.value_view(&mut Tree).tree());
    println!("next after 8 is {}", <number!(8) as Next>::Output::COUNT);
    println!(
        "n(n+1) is even for every n: {}",
        neighbors_multiply_even::<number!(255)>()
    );

    println!("\nThe square claim covers every odd number; the coprime claim checks one pair.");
}
