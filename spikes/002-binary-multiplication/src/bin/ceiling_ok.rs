use binary_multiplication::{Mul, SixtyFiveThousandFiveThirtyFive, Value, show};

fn main() {
    println!(
        "65535 × 65535 = {}",
        show::<<SixtyFiveThousandFiveThirtyFive as Mul<SixtyFiveThousandFiveThirtyFive>>::Output>()
    );
    // Touch the value trait so the bound is part of the proof.
    let _: usize =
        <SixtyFiveThousandFiveThirtyFive as Mul<SixtyFiveThousandFiveThirtyFive>>::Output::VALUE;
}
