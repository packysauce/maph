use bertrand_bounded::{BOUND, FIRST, FOUND};

fn main() {
    println!("Bertrand's postulate, as far as a bound carries it:");
    println!("for every n with {FIRST} <= n < {BOUND}, there is a prime p with n < p < 2n.\n");
    println!("{:<3} {:<7} {:<8} in range", "n", "prime", "2n");
    for (index, prime) in FOUND.iter().enumerate() {
        let n = FIRST + index;
        println!(
            "{:<3} {:<7} {:<8} {}",
            n,
            prime,
            2 * n,
            n < *prime && *prime < 2 * n
        );
    }
    println!(
        "\n{} witnesses, one per index. The array length is the bound, so a missing case is an array that does",
        FOUND.len()
    );
    println!("not typecheck — the receipt cannot lose a case without losing its type.");
    println!(
        "The theorem is unbounded and this is the honest subset; the serial number says which."
    );
}
