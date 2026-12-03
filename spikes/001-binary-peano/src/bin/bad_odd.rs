use binary_peano::{assert_odd, Twice, TwicePlusOne, Zero};

// 2 has a 0 as its lowest bit; asking for `Odd` must be refused.
type Two = Twice<TwicePlusOne<Zero>>;

fn main() {
    let _ = assert_odd::<Two>();
}
