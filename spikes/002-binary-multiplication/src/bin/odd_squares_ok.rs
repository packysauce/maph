use binary_multiplication::{Five, Three, TwoFiftyFive, odd_square_is_odd};

// The theorem holds for every odd number, so these must compile and print.
fn main() {
    println!("3² is {}", odd_square_is_odd::<Three>());
    println!("5² is {}", odd_square_is_odd::<Five>());
    println!("255² is {}", odd_square_is_odd::<TwoFiftyFive>());
}
