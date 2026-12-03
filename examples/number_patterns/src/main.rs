use number_patterns::{
    assert_shares_only_one, difference, neighbors_differ_by_one, neighbors_multiply_even,
    neighbors_share_only_one, odd_square_is_odd, shared_divisor, square_of, tower,
};
use proofcarry::binary::{Next, Shape, bits, gcd, is_odd, number, quotient_of, remainder_of};

type Three = number!(3);
type Eight = number!(8);
type Nine = number!(9);
type Ten = number!(10);
type TwoFiftyFive = number!(255);
type TwoFiftySix = number!(256);
type One = number!(1);

const THREE_SQUARED: usize = square_of::<Three>();
const TWO_FIFTY_FIVE_SQUARED: usize = square_of::<TwoFiftyFive>();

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

    println!("\nShared divisors, computed:");
    println!("gcd(8, 9) = {}", gcd::<Eight, Nine>());
    println!("gcd(8, 10) = {}", gcd::<Eight, Ten>());
    println!("gcd(255, 256) = {}", gcd::<TwoFiftyFive, TwoFiftySix>());
    assert_shares_only_one::<{ gcd::<Eight, Nine>() }>();
    assert_shares_only_one::<{ gcd::<TwoFiftyFive, TwoFiftySix>() }>();
    println!("8 and 9 carry SharedDivisor<1>; 8 and 10 would be refused.");

    println!("next after 8 is {}", <number!(8) as Next>::Output::COUNT);
    println!(
        "n(n+1) is even for every n: {}",
        neighbors_multiply_even::<number!(255)>()
    );

    println!("\nDifferences, computed:");
    println!("4 − 1 = {}", difference::<number!(4), One>());
    println!("255 − 1 = {}", difference::<TwoFiftyFive, One>());
    println!("255 − 255 = {}", difference::<TwoFiftyFive, TwoFiftyFive>());
    println!("255 and 256: {}", neighbors_differ_by_one::<TwoFiftyFive>());

    println!("\nDivision, one bit at a time:");
    println!(
        "13 ÷ 5 = {} remainder {}",
        quotient_of::<number!(13), number!(5)>(),
        remainder_of::<number!(13), number!(5)>()
    );
    println!(
        "255 ÷ 16 = {} remainder {}",
        quotient_of::<number!(255), number!(16)>(),
        remainder_of::<number!(255), number!(16)>()
    );

    println!("\nShared divisors, as types:");
    println!("gcd(8, 9) = {}", shared_divisor::<Eight, Nine>());
    println!("gcd(8, 10) = {}", shared_divisor::<Eight, Ten>());
    println!(
        "gcd(255, 256) = {}",
        shared_divisor::<TwoFiftyFive, TwoFiftySix>()
    );
    println!(
        "255 and 256: {}",
        neighbors_share_only_one::<TwoFiftyFive>()
    );

    println!(
        "\nSquares, products, and differences are statements; gcd is both a receipt and a type."
    );
}
