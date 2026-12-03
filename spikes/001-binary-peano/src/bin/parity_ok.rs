use binary_peano::{assert_even, assert_odd, Twice, TwicePlusOne, Zero};

// 1      = 1b
// 3      = 11b
// 6      = 110b (bit 0 outermost, so Twice wraps the rest)
type One = TwicePlusOne<Zero>;
type Three = TwicePlusOne<TwicePlusOne<Zero>>;
type Six = Twice<TwicePlusOne<TwicePlusOne<Zero>>>;

fn main() {
    println!("1 is {}", assert_odd::<One>());
    println!("3 is {}", assert_odd::<Three>());
    println!("6 is {}", assert_even::<Six>());
}
