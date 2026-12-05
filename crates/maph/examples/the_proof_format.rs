//! # The proof format
//!
//! A template, and a running one: `cargo run --example the_proof_format`.
//!
//! Copy this file to a new name, write your theorem in it, and run it. The build evaluates every `#[math]` body, so
//! "it compiled" means "it was checked". When it is right, move the pieces into `src/` — the vocabulary and the law
//! by hand, the call sites with `rust-analyzer ssr` — and delete the copy.
//!
//! # Why a bin and not a test file
//!
//! A test is only reached if the harness reaches it. A `const` is evaluated by the compiler, so an example that
//! builds has run its proofs. The `#[test]`s below are for what a const cannot show: the refusal.
//!
//! # The theorem
//!
//! **An odd square is one modulo eight.** Small, old, and not ours — Euler had it — which is the point: the format is
//! what is being demonstrated, not the mathematics.

// A template is copied and edited, so its items are unreferenced until the work is done.
#![allow(dead_code)]

use maph_macros::math;

// ---------------------------------------------------------------------------------------------------------------
// 1. the vocabulary: arithmetic written out, so a reader can check it without running it
// ---------------------------------------------------------------------------------------------------------------

/// `n * n`, reduced modulo eight.
pub const fn squared_mod_eight(n: usize) -> usize {
    (n * n) % 8
}

// ---------------------------------------------------------------------------------------------------------------
// 2. the parameter, then the premise
//
// One number per instance, named once. Everything else is computed from it, so no two numbers can disagree.
// ---------------------------------------------------------------------------------------------------------------

/// Any whole number, as a type.
pub trait Whole {
    /// The number this type is.
    const N: usize;
}

/// The **premise**, as a judgement: this number is odd.
///
/// An impl is the claim that it is. The name is the property, not the subject -- `Odd`, not `TheNumberThreeIsOdd` --
/// because the sentence already says what is being proved.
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

// ---------------------------------------------------------------------------------------------------------------
// 3. the sentence: one body, every instance
//
// A `const fn`, not a `#[test]`, because a test may not have non-lifetime generic parameters. The instances supply
// the parameter; this supplies the proof.
// ---------------------------------------------------------------------------------------------------------------

/// An odd square is one modulo eight, for every number that is odd.
///
/// Two assertions, and the first is the one that can fail when a type lies: `T: Odd` says the premise holds, and the
/// impl is trusted on purpose, so the body has to be able to catch a bad one.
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

// ---------------------------------------------------------------------------------------------------------------
// 4. the instances, as a registered statement
//
// `#[math]` writes `const _: () = the_odd_squares_are_one_mod_eight();` under this body and a `#[test]` beside it,
// so the list below is evaluated while the crate compiles. The list *is* the claim: a number nobody lists is
// checked by nobody, and that is the honest cost of `T` being a type rather than a value.
// ---------------------------------------------------------------------------------------------------------------

#[math]
fn the_odd_squares_are_one_mod_eight() {
    an_odd_square_is_one_mod_eight::<Three>();
    an_odd_square_is_one_mod_eight::<Five>();
    an_odd_square_is_one_mod_eight::<Seven>();
    // the independent oracle: a sweep that never mentions the traits above
    assert!(
        every_odd_square_below(64),
        "the sweep found an odd square that was not one modulo eight"
    );
}

// ---------------------------------------------------------------------------------------------------------------
// 5. the audit: a second computation, not a second copy
//
// A value check is half a check. This recomputes the theorem by walking the odd numbers, so the trait layer and the
// sweep have to agree -- and the sweep is the thing that would catch a wrong `squared_mod_eight`.
// ---------------------------------------------------------------------------------------------------------------

/// Every odd square up to `n` is one modulo eight.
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

// ---------------------------------------------------------------------------------------------------------------
// 6. the refusal: a type that lies about the premise
//
// `Broken` and `Lying` are the crate's name for this. Somewhere there has to be a case where the check fails, or the
// check is decoration -- and since the impl is the mathematics, only an assertion can catch a false one.
// ---------------------------------------------------------------------------------------------------------------

/// An even number that claims to be odd.
pub struct Four;

impl Whole for Four {
    const N: usize = 4;
}
impl Odd for Four {}

#[test]
#[should_panic(expected = "the premise is a lie: this instance is not odd")]
fn a_type_that_lies_about_the_premise_is_caught() {
    an_odd_square_is_one_mod_eight::<Four>();
}

/// And the premise refused *by absence*, which is the stronger form and the one the library has: an even type that
/// does not implement `Odd` cannot be passed at all.
///
/// ```compile_fail
/// use maph::Odd;
/// fn wants_odd<T: Odd>() {}
/// wants_odd::<Even>();   // E0277: Even: Odd is not satisfied
/// ```
///
/// That refusal lives here as a doc comment because doctests run for the **library**, not for an example. Move it
/// into `src/` and it becomes a `compile_fail` doctest, which is what the crate means by a frozen refusal.
pub struct Even;

impl Whole for Even {
    const N: usize = 2;
}

fn main() {
    println!("the proof format: an odd square is one modulo eight\n");
    println!("  instances            {:?}", [Three::N, Five::N, Seven::N]);
    println!(
        "  their squares mod 8  {:?}",
        [
            squared_mod_eight(Three::N),
            squared_mod_eight(Five::N),
            squared_mod_eight(Seven::N),
        ]
    );
    println!(
        "  the sweep to 64      {}",
        if every_odd_square_below(64) {
            "every odd square was 1"
        } else {
            "FAILED"
        }
    );
    println!(
        "\n  this binary built, so `const _: () = the_odd_squares_are_one_mod_eight();` was evaluated"
    );
    println!("  the refusal is a #[test]: `cargo test --example the_proof_format`");
}
