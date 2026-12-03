use binary_multiplication::{Six, odd_square_is_odd};

// 6 is even, so the theorem does not apply. The compiler must refuse it.
fn main() {
    println!("6² is {}", odd_square_is_odd::<Six>());
}
