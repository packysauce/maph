use binary_peano::{assert_even, TwicePlusOne, Zero};

// 1 has a 1 as its lowest bit; asking for `Even` must be refused.
type One = TwicePlusOne<Zero>;

fn main() {
    let _ = assert_even::<One>();
}
