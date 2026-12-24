//! The Collatz step, its two-bit parity state, and the Gaussian lift that keeps the real axis.
//!
//! `collatz_step` is the accelerated step: even `n -> n/2`, odd `n -> (3n + 1)/2`. Two facts about it are closed
//! arithmetic, and this module claims those two and nothing more.
//!
//! * **The "state machine that keeps track of moving to/from even and odd" is already `n mod 4`.** The state
//!   `(n mod 2, collatz_step(n) mod 2)` -- parity now, parity of the image -- is the two binary digits of the
//!   residue, `p0 + 2 p1`. So no extra register is needed to remember whether the orbit is arriving from or
//!   leaving an even or an odd value; the residue carries it. Stepping the state is a **shift register**,
//!   `(p0, p1) -> (p1, p2)` with the next parity as input, i.e. the two-bit de Bruijn automaton. The claim
//!   below shows that automaton takes **every** one of its eight edges: there is no forbidden transition to
//!   read structure off.
//! * **Reading `(real, imaginary)` as a Gaussian integer and giving parity to both coordinates** (`Z[i]/2` has
//!   four classes, not two) is a different dynamics. On the real axis the imaginary residue is zero, so the
//!   step is exactly `collatz_step`; off the axis the three odd classes make the odd branch the commoner
//!   one (three of four residues are odd instead of one of two), which is why the Gaussian version drifts
//!   upward. The claim here is the invariant half: the real axis stays on the real axis, and the classes off
//!   it do leave it.
//!
//! Search terms: Collatz, 3n+1, parity vector, two-bit state, de Bruijn automaton, shift register, mod 4,
//! Gaussian integer parity, Z[i]/2, real axis, Galton board.
//!
//! ```text
//!   state(n)              = (n mod 2, collatz_step(n) mod 2)         two bits
//!   residue_of_state(p0,p1) = p0 + 2 p1                                 = n mod 4
//!   next state             = (p1, p2)                                   shift register, p2 = parity of T^2(n)
//! ```

use maph_macros::maph;

/// The accelerated Collatz step: `n / 2` when `n` is even, `(3n + 1) / 2` when it is odd.
///
/// ```
/// use maph::collatz::collatz_step;
///
/// assert_eq!(collatz_step(0), 0);
/// assert_eq!(collatz_step(2), 1);
/// assert_eq!(collatz_step(1), 2);
/// assert_eq!(collatz_step(3), 5);
/// assert_eq!(collatz_step(27), 41);
/// ```
pub const fn collatz_step(n: u64) -> u64 {
    if n % 2 == 0 { n / 2 } else { (3 * n + 1) / 2 }
}

/// The two-bit state: parity now, and parity of the image.
///
/// ```
/// use maph::collatz::state;
///
/// assert_eq!(state(0), (0, 0));
/// assert_eq!(state(2), (0, 1));
/// assert_eq!(state(1), (1, 0));
/// assert_eq!(state(3), (1, 1));
/// ```
pub const fn state(n: u64) -> (u64, u64) {
    (n % 2, collatz_step(n) % 2)
}

/// The residue read off a state: `p0 + 2 p1`, lowest digit first.
///
/// ```
/// use maph::collatz::residue_of_state;
///
/// assert_eq!(residue_of_state(1, 0), 1);
/// assert_eq!(residue_of_state(0, 1), 2);
/// assert_eq!(residue_of_state(1, 1), 3);
/// ```
pub const fn residue_of_state(p0: u64, p1: u64) -> u64 {
    p0 + 2 * p1
}

/// The Gaussian step: parity on **both** coordinates, `Z[i]/2` with its four classes `{0, 1, i, 1 + i}`.
///
/// The residue `(a mod 2, b mod 2)` is the class; an element of the zero class is halved, any other class takes
/// `(3z + r) / 2` where `r` is its class. On the real axis `b = 0`, the class is `0` or `1` and the step is
/// [`collatz_step`]; the imaginary classes are what the real map does not have.
///
/// ```
/// use maph::collatz::gaussian_step;
///
/// assert_eq!(gaussian_step(2, 0), (1, 0));        // halving, as on Z
/// assert_eq!(gaussian_step(3, 0), (5, 0));        // the odd branch, as on Z
/// assert_eq!(gaussian_step(1, 1), (2, 2));        // the class 1 + i leaves the axis
/// assert_eq!(gaussian_step(0, 1), (0, 2));        // the class i stays on the imaginary axis
/// ```
pub const fn gaussian_step(a: i64, b: i64) -> (i64, i64) {
    // a mod 2 in {0, 1}, for either sign: arithmetic shift is the floor division
    let r0 = a - 2 * (a >> 1);
    let r1 = b - 2 * (b >> 1);
    if r0 == 0 && r1 == 0 {
        (a / 2, b / 2)
    } else {
        ((3 * a + r0) / 2, (3 * b + r1) / 2)
    }
}

/// **The two-bit state is the residue mod 4; the four states are the four residues -- for every bound.**
///
/// Walks `n` up to the bound, reads `(p0, p1) = state(n)` and requires `p0 + 2 p1 == n mod 4` at every step, then
/// requires that all four residues were attained: the reading is a bijection `{0,1}^2 <-> Z/4`, not a label that
/// happens to agree. Below four the statement is not claimed and the predicate refuses.
///
/// The fuzz registry walks every word the bound can name; the doctest pins both ends of the window.
///
/// ```
/// use maph::collatz::the_state_is_the_residue_mod_four;
///
/// assert!(the_state_is_the_residue_mod_four(4));
/// assert!(the_state_is_the_residue_mod_four(64));
/// // the damaged reading: the digits swapped
/// assert!(the_state_is_the_residue_mod_four(1 << 12));
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("the doubled parity", the_doubled_parity)
)]
pub const fn the_state_is_the_residue_mod_four(up_to: usize) -> bool {
    if up_to < 4 {
        return false;
    }
    let mut seen = 0u32;
    let mut n = 0usize;
    while n < up_to {
        let (p0, p1) = state(n as u64);
        let residue = residue_of_state(p0, p1);
        if residue != (n as u64) % 4 {
            return false;
        }
        seen |= 1 << residue;
        n += 1;
    }
    seen == 0b1111
}

/// The damaged reading: the two digits swapped, the image's parity counted first. It fails on the very first odd
/// `n`, because the residue mod 4 puts `n`'s own parity in the low bit and not the image's.
pub const fn the_doubled_parity(up_to: usize) -> bool {
    if up_to < 4 {
        return false;
    }
    let mut seen = 0u32;
    let mut n = 0usize;
    while n < up_to {
        let (p0, p1) = state(n as u64);
        let residue = residue_of_state(p1, p0);
        if residue != (n as u64) % 4 {
            return false;
        }
        seen |= 1 << residue;
        n += 1;
    }
    seen == 0b1111
}

/// **Every edge of the two-bit shift register is taken -- the state machine is the full de Bruijn graph.**
///
/// The state of `n` is `(p0, p1)`; the state of its image is `(p1, p2)`, which is the shift of the window, and
/// the claim checks that the shift *holds* at every step (`next.0 == p1`). Then, for each of the four states, it
/// requires that **both** continuations occur: the outgoing edges of `(p0, p1)` are exactly `(p1, 0)` and
/// `(p1, 1)`, both within the window. No state has one continuation only and none has an edge outside; there is no
/// forbidden transition for an invariant to live in. Below eight steps the edges cannot all be covered and the
/// predicate refuses.
///
/// The fuzz registry walks every word the bound can name.
///
/// ```
/// use maph::collatz::every_edge_of_the_shift_register_is_taken;
///
/// assert!(every_edge_of_the_shift_register_is_taken(8));
/// assert!(every_edge_of_the_shift_register_is_taken(1 << 8));
/// assert!(!every_edge_of_the_shift_register_is_taken(7));
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("the repeated bit", the_repeated_bit)
)]
pub const fn every_edge_of_the_shift_register_is_taken(up_to: usize) -> bool {
    if up_to < 8 {
        return false;
    }
    // out[s] is the set of states reachable in one step from state s, as a bitmask over the four states
    let mut out = [0u32; 4];
    let mut n = 0usize;
    while n < up_to {
        let (p0, p1) = state(n as u64);
        let (q0, q1) = state(collatz_step(n as u64));
        // the new state is the shift of the window
        if q0 != p1 {
            return false;
        }
        let from = (p0 + 2 * p1) as usize;
        let to = (q0 + 2 * q1) as usize;
        out[from] |= 1 << to;
        n += 1;
    }
    let mut s = 0usize;
    while s < 4 {
        // state s has second digit p1 = s / 2, so its two successors are p1 and p1 + 2
        if out[s] != 0b0101 << (s / 2) {
            return false;
        }
        s += 1;
    }
    true
}

/// The damaged state machine: the "next" state keeps the old first bit instead of shifting, `(p0, p1) -> (p0, p2)`.
/// The edges are then not the shift's edges and a state's outgoing set is the wrong pair.
pub const fn the_repeated_bit(up_to: usize) -> bool {
    if up_to < 8 {
        return false;
    }
    let mut out = [0u32; 4];
    let mut n = 0usize;
    while n < up_to {
        let (p0, p1) = state(n as u64);
        let (_, p2) = state(collatz_step(n as u64));
        let from = (p0 + 2 * p1) as usize;
        let to = (p0 + 2 * p2) as usize;
        out[from] |= 1 << to;
        n += 1;
    }
    let mut s = 0usize;
    while s < 4 {
        if out[s] != 0b0101 << (s / 2) {
            return false;
        }
        s += 1;
    }
    true
}

/// **The Gaussian step keeps the real axis, and the classes off it leave it.**
///
/// Walks `n` up to the bound and requires `gaussian_step(n, 0) == (collatz_step(n), 0)`: the parity of both
/// coordinates restricted to the real axis is the integer parity, so the axis is invariant and the map on it is
/// the integer map. Then the claim pins that the axis is not all of the state space: the class `1 + i` sends
/// `1 + i` to `2 + 2i` (off the axis), and the class `i` sends `i` to `2i` (on it). Below four nothing is claimed. A claim that
/// only checked the invariance would pass for a map that never left the axis and so never saw the three
/// off-axis classes the Gaussian lift is about.
///
/// The fuzz registry walks every word the bound can name.
///
/// ```
/// use maph::collatz::{gaussian_step, the_gaussian_step_keeps_the_real_axis};
///
/// assert!(the_gaussian_step_keeps_the_real_axis(4));
/// assert!(the_gaussian_step_keeps_the_real_axis(1 << 10));
/// assert_eq!(gaussian_step(1, 1), (2, 2));
/// ```
#[maph(
    subject = crate::subject::Numbers,
    fault("the neighbour's residue", the_neighbours_residue)
)]
pub const fn the_gaussian_step_keeps_the_real_axis(up_to: usize) -> bool {
    if up_to < 4 {
        return false;
    }
    let mut n = 0usize;
    while n < up_to {
        let (re, im) = gaussian_step(n as i64, 0);
        if re != collatz_step(n as u64) as i64 || im != 0 {
            return false;
        }
        n += 1;
    }
    // the classes off the axis exist and move
    let (off_re, off_im) = gaussian_step(1, 1);
    let (im_re, im_im) = gaussian_step(0, 1);
    off_re == 2 && off_im == 2 && im_re == 0 && im_im == 2
}

/// The damaged lift: the real coordinate takes the **imaginary** coordinate's residue, `(3a + r1) / 2`. On the
/// real axis `r1` is always zero, so every odd `n` loses its `+1` and the axis no longer runs the integer map.
pub const fn the_neighbours_residue(up_to: usize) -> bool {
    if up_to < 4 {
        return false;
    }
    let mut n = 0usize;
    while n < up_to {
        let a = n as i64;
        let r0 = a - 2 * (a >> 1);
        let r1 = 0i64;
        let re = if r0 == 0 && r1 == 0 {
            a / 2
        } else {
            (3 * a + r1) / 2
        };
        if re != collatz_step(n as u64) as i64 {
            return false;
        }
        n += 1;
    }
    let (off_re, off_im) = gaussian_step(1, 1);
    let (im_re, im_im) = gaussian_step(0, 1);
    off_re == 2 && off_im == 2 && im_re == 0 && im_im == 2
}
