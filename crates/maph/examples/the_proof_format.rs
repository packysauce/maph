//! An odd square is one modulo eight — Euler's theorem, standing in as a blank form.
//!
//! Copy this file, write your theorem in it, and `cargo run --example <name>`. A bin that builds has run its proofs:
//! every `#[maph]` body is a `const`. `cargo test --example <name>` runs the refusal. Then move it to `src/`.

// A template is copied and edited, so its items are unreferenced until the work is done.
#![allow(dead_code)]

use maph_macros::maph;

// The arithmetic, written out.
pub const fn squared_mod_eight(n: usize) -> usize {
    (n * n) % 8
}

// A number, as a type. Everything else is computed from it.
pub trait Whole {
    const N: usize;
}

// The premise, as a judgement: an impl is the claim that it holds.
pub trait Odd: Whole {}

pub struct Three;
pub struct Five;
pub struct Seven;

impl Whole for Three {
    const N: usize = 3;
}
impl Whole for Five {
    const N: usize = 5;
}
impl Whole for Seven {
    const N: usize = 7;
}

impl Odd for Three {}
impl Odd for Five {}
impl Odd for Seven {}

// One body, every instance. The first assertion is the one that catches a type lying about the premise.
pub const fn an_odd_square_is_one_mod_eight<T: Odd>() {
    assert!(
        T::N % 2 == 1,
        "the premise is a lie: this instance is not odd"
    );
    assert!(
        squared_mod_eight(T::N) == 1,
        "an odd square was not one modulo eight"
    );
}

// The instances are the claim. `#[maph]` evaluates this while the crate compiles, writes a test beside it, and
// records the citation -- which is the only thing a reader cannot check for themselves.
#[maph(cite(
    authors = "Euler, L.",
    year = "1748",
    title = "Introductio in analysin infinitorum",
    venue = "Lausanne"
))]
fn the_odd_squares_are_one_mod_eight() {
    an_odd_square_is_one_mod_eight::<Three>();
    an_odd_square_is_one_mod_eight::<Five>();
    an_odd_square_is_one_mod_eight::<Seven>();
    assert!(
        every_odd_square_below(64),
        "the sweep found an odd square that was not one modulo eight"
    );
}

// The premise is **necessary**, and that is a separate claim: two squared is four, so the theorem fails without it.
// A liar type shows the guard works; this shows the guard is needed.
#[maph]
fn two_is_why_the_premise_is_there() {
    assert!(
        squared_mod_eight(2) != 1,
        "the theorem held without its premise, so the premise is decoration"
    );
}

// The oracle: a second computation, so the theorem is never compared against itself.
pub const fn every_odd_square_below(n: usize) -> bool {
    let mut k = 1usize;
    while k <= n {
        if squared_mod_eight(k) != 1 {
            return false;
        }
        k += 2;
    }
    true
}

// The refusal: a type that lies about the premise, so the check is shown to be able to fail.
pub struct Four;

impl Whole for Four {
    const N: usize = 4;
}
impl Odd for Four {}

#[test]
#[should_panic(expected = "the premise is a lie: this instance is not odd")]
fn a_type_that_lies_is_caught() {
    an_odd_square_is_one_mod_eight::<Four>();
}

// And refused by *absence*, which is stronger: a type with no `impl Odd` cannot be passed at all. That one belongs in
// `src/` as a `compile_fail` doctest, because doctests run for the library and not for an example.
pub struct Even;

impl Whole for Even {
    const N: usize = 2;
}

fn main() {
    println!("an odd square is one modulo eight\n");
    println!("  the instances      {:?}", [Three::N, Five::N, Seven::N]);
    println!(
        "  squared, modulo 8  {:?}",
        [
            squared_mod_eight(Three::N),
            squared_mod_eight(Five::N),
            squared_mod_eight(Seven::N),
        ]
    );
    println!("  the sweep to 64    {}", every_odd_square_below(64));
    println!(
        "\n  this built, so the const under `the_odd_squares_are_one_mod_eight` was evaluated"
    );
}
