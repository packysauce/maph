use binary_multiplication::{Build, Five, Fourteen, Mul, Three};

fn expect_fourteen(_: Fourteen) {}

// 3 × 5 is 15, not 14. The compiler must refuse the claim with a type mismatch.
fn main() {
    expect_fourteen(<Three as Mul<Five>>::Output::build());
}
