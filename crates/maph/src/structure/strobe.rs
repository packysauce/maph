//! A twinkle and a sampler: the one cheap nonlinearity in a linear machine.
//!
//! Everything in [`crate::qubit`] is multiplication by a fixed matrix -- the ring is a group, the gates are
//! units, and a group has no room for behaviour that is not periodic. A **sampler** is the exception: it
//! maps a wider state onto four bits, and a map that loses information is not a permutation, so its cycles
//! need not divide the size of the state.
//!
//! # The machine, in four lines
//!
//! ```text
//!   state      four signs, a in {-1, +1}^4                        16 states, four bits
//!   twinkle    multiply by (1 + ζ)                                 an integer 4x4, coefficients grow
//!   sampler    the sign of each coefficient, with 0 taken as +1    four bits again
//!   the map    sign ∘ (1 + ζ)^d                                    one bit per coefficient
//! ```
//!
//! `d` is the beat: how many twinkles pass between two samples. It is the only knob, and it is a *timing*
//! relationship rather than data — which is what makes this a machine whose program is a clock ratio.
//!
//! # What the census says
//!
//! Enumerating all sixteen states for each `d`:
//!
//! ```text
//!   d        1   2   3   4   5   6   7   8   9  10  11  12  13  14  15  16
//!   cycle    1   8   6   4   3   8   7   2   7   8   3   4   6   8   1   1
//! ```
//!
//! Three of those -- **3, 6 and 7** -- do not divide sixteen, and no permutation of a sixteen-element set
//! has a cycle of such a length. That is the nonlinearity, and it costs four adders and four sign tests:
//! `(1 + ζ)a` is `(a₀ − a₃, a₀ + a₁, a₁ + a₂, a₂ + a₃)`.
//!
//! And the census **repeats with period sixteen in `d`** (from `d = 2` on): `(1 + ζ)¹⁶` is a positive
//! integer, and scaling by a positive integer cannot change a sign. So there are exactly fifteen distinct
//! machines here, and the sixteenth is the first one again.

use maph_macros::maph;

/// Four coefficients of `Z[ζ₈]`, as whole numbers: the state of the twinkle, before it is sampled.
pub type Coefficients = [i64; 4];

/// Multiply by `1 + ζ`, which is an integer `4 x 4` on the coefficients because `ζ⁴ = −1`.
pub const fn twinkle(a: &Coefficients) -> Coefficients {
    [a[0] - a[3], a[0] + a[1], a[1] + a[2], a[2] + a[3]]
}

/// A coefficient as a sign, with zero taken as plus one -- what a comparator does when it must answer and
/// cannot say "neither".
pub const fn sign(x: i64) -> i64 {
    if x >= 0 { 1 } else { -1 }
}

/// Twinkle `d` times, then sample: the map the machine computes.
pub const fn map(d: u32, a: &Coefficients) -> Coefficients {
    let mut value = *a;
    let mut step = 0u32;
    while step < d {
        value = twinkle(&value);
        step += 1;
    }
    [
        sign(value[0]),
        sign(value[1]),
        sign(value[2]),
        sign(value[3]),
    ]
}

/// The sixteenth state with this index: bit `i` set means coefficient `i` is minus one.
pub const fn state(index: usize) -> Coefficients {
    let mut a = [1i64; 4];
    let mut i = 0usize;
    while i < 4 {
        if (index >> i) & 1 == 1 {
            a[i] = -1;
        }
        i += 1;
    }
    a
}

/// The index of a state, the inverse of [`state`].
pub const fn index(a: &Coefficients) -> usize {
    let mut out = 0usize;
    let mut i = 0usize;
    while i < 4 {
        if a[i] < 0 {
            out |= 1 << i;
        }
        i += 1;
    }
    out
}

/// The cycle a state ends in, as `(length, how many states reach it)`, for the map at beat `d`.
pub const fn cycle_of(d: u32, start: usize) -> (usize, usize) {
    // walk until something repeats, then measure the loop
    let mut path = [0usize; 17];
    let mut length = 0usize;
    let mut at = start;
    while length <= 16 {
        let mut seen = 0usize;
        while seen < length {
            if path[seen] == at {
                return (length - seen, length - seen);
            }
            seen += 1;
        }
        path[length] = at;
        length += 1;
        at = index(&map(d, &state(at)));
    }
    (0, 0)
}

/// **The sampler buys behaviour a permutation cannot have**: at beats 3, 5, 7, 9, 11 and 13 the map has a
/// cycle whose length does not divide sixteen.
///
/// `6` at beat 3 and `7` at beat 7 are the clearest: a sixteen-element set under a permutation decomposes
/// into cycles whose lengths divide sixteen, and there is no permutation with a seven-cycle here. So the
/// map is not a group action and the sampler is where the machine stops being linear.
///
/// The same census also says the beat repeats with period sixteen -- `(1+ζ)¹⁶` is a positive integer and
/// scaling by one cannot flip a sign -- so there are fifteen machines, not infinitely many.
#[maph(subject = crate::subject::Algebra)]
fn the_sampler_buys_a_cycle_a_permutation_cannot_have() {
    // beat 3: a six-cycle, and six does not divide sixteen
    let (length, _) = cycle_of(3, 0);
    assert!(
        length == 6,
        "the beat-three map does not have the six-cycle it did when this was measured"
    );
    // beat 7: a seven-cycle
    let (length, _) = cycle_of(7, 0);
    assert!(
        length == 7,
        "the beat-seven map does not have the seven-cycle it did when this was measured"
    );

    // and no beat in the interesting set is a permutation: a permutation has every cycle length dividing 16
    let beats = [3u32, 5, 7, 9, 11, 13];
    let mut at = 0usize;
    while at < beats.len() {
        let (length, _) = cycle_of(beats[at], 0);
        assert!(
            length != 0 && 16 % length != 0,
            "a beat that was not a permutation now is, so the sampler stopped losing information"
        );
        at += 1;
    }

    // the census repeats with period sixteen in the beat
    let mut beat = 2u32;
    while beat <= 8 {
        let (early, _) = cycle_of(beat, 0);
        let (late, _) = cycle_of(beat + 16, 0);
        assert!(
            early == late,
            "the census is not period sixteen in the beat, so (1+zeta)^16 is not a positive integer"
        );
        beat += 1;
    }
}
