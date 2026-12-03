use binary_multiplication::{
    Eleven, Fifteen, Five, Mul, One, OneTwentySeven, Seven, Six, Thirteen, Three, Two,
    TwoFiftyFive, assert_even, assert_odd, assert_same, show,
};

fn main() {
    // A type-level equality: the product is *literally* the type `Fifteen`.
    assert_same::<<Three as Mul<Five>>::Output, Fifteen>();

    let check = |label: &str, got: usize, want: usize| {
        assert_eq!(got, want, "{label}");
        println!("{label} = {got}");
    };

    check("3 × 5", show::<<Three as Mul<Five>>::Output>(), 15);
    check("6 × 7", show::<<Six as Mul<Seven>>::Output>(), 42);
    check("13 × 11", show::<<Thirteen as Mul<Eleven>>::Output>(), 143);
    check(
        "255 × 255",
        show::<<TwoFiftyFive as Mul<TwoFiftyFive>>::Output>(),
        65025,
    );
    check("2 × 2", show::<<Two as Mul<Two>>::Output>(), 4);
    check("1 × 1", show::<<One as Mul<One>>::Output>(), 1);
    check(
        "127 × 1",
        show::<<OneTwentySeven as Mul<One>>::Output>(),
        127,
    );

    assert_eq!(assert_odd::<<Three as Mul<Five>>::Output>(), "odd by shape");
    assert_eq!(
        assert_even::<<Six as Mul<Seven>>::Output>(),
        "even by shape"
    );
    println!("every product above matches its type-level result");
}
