//! The music bench's exact heart: a written sheet, the rule-110 automaton it
//! seeds, and the DFT readout in `Z[ζ₁₂]`.
//!
//! The pitch classes are the twelve roots of unity; the written steps are the
//! sheet; the last written column is the 12-bit seed. Rule 110 (the same
//! `lane_rule` as the Bell machine's donut PC, in `maph::pipeline::donut`) and
//! rule 90 grow the rest of the roll. Every column is a chord of `μ₁₂`, and the
//! analysis is the one from `docs/music-theory.md`: exact DFT values in
//! `Z[ζ₁₂]`, energies in `Z[√3]`, interval vector, and the root sum `X(1)`.

use maph::gauss::{Elem, Root};
use maph::unitary::dft;

/// The number of pitch classes: the roots of unity `μ₁₂`.
pub const N: usize = 12;
/// How many columns the written sheet occupies.
pub const SHEET_STEPS: usize = 12;
/// How many columns the cellular automaton adds.
pub const CA_STEPS: usize = 12;
/// The full roll: sheet + CA.
pub const STEPS: usize = SHEET_STEPS + CA_STEPS;

/// Pitch-class names, C = 0.
pub const NOTE_NAMES: [&str; N] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
/// The circle of fifths, as pitch-class indices: 0, 7, 2, 9, ...
pub const FIFTHS: [usize; N] = [0, 7, 2, 9, 4, 11, 6, 1, 8, 3, 10, 5];

/// The seed chord at the end of the default sheet: C major.
pub const SEED_MAJOR: u16 = (1 << 0) | (1 << 4) | (1 << 7);

/// The written melody: the "Ode to Joy" opening in C, ending on the C-major
/// seed chord. Warm columns 0..10 are single notes; column 11 is the seed.
pub const DEFAULT_SHEET: [u16; SHEET_STEPS] = [
    1 << 4,     // E
    1 << 4,     // E
    1 << 5,     // F
    1 << 7,     // G
    1 << 7,     // G
    1 << 5,     // F
    1 << 4,     // E
    1 << 2,     // D
    1 << 0,     // C
    1 << 0,     // C
    1 << 2,     // D
    SEED_MAJOR, // C major: the CA seed
];

/// The two local rules the bench can run on the 12-cell ring.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CaRule {
    /// Rule 110, through the Bell machine's own `lane_rule`.
    #[default]
    Rule110,
    /// Rule 90: the XOR of the two neighbours.
    Rule90,
}

impl CaRule {
    /// The other rule.
    pub fn next(self) -> Self {
        match self {
            CaRule::Rule110 => CaRule::Rule90,
            CaRule::Rule90 => CaRule::Rule110,
        }
    }

    /// The short name for the status line and the roll header.
    pub fn label(self) -> &'static str {
        match self {
            CaRule::Rule110 => "110",
            CaRule::Rule90 => "90",
        }
    }
}

/// One cyclic CA step on the 12 pitch classes. Cells are bit `i` of the mask;
/// the ring wraps, so `left` is `i − 1` and `right` is `i + 1`.
pub fn ca_step(mask: u16, rule: CaRule) -> u16 {
    let mut out = 0u16;
    for i in 0..N {
        let left = (mask >> ((i + N - 1) % N)) & 1 != 0;
        let center = (mask >> i) & 1 != 0;
        let right = (mask >> ((i + 1) % N)) & 1 != 0;
        let next = match rule {
            CaRule::Rule110 => maph::pipeline::donut::lane_rule(left, center, right),
            CaRule::Rule90 => left ^ right,
        };
        if next {
            out |= 1 << i;
        }
    }
    out
}

/// The full roll: the written sheet, then `CA_STEPS` generations from its
/// last column.
pub fn build_frames(sheet: &[u16; SHEET_STEPS], rule: CaRule) -> [u16; STEPS] {
    let mut frames = [0u16; STEPS];
    frames[..SHEET_STEPS].copy_from_slice(sheet);
    for t in SHEET_STEPS..STEPS {
        frames[t] = ca_step(frames[t - 1], rule);
    }
    frames
}

/// The active pitch classes of a mask.
pub fn bits(mask: u16) -> Vec<usize> {
    (0..N).filter(|i| (mask >> i) & 1 == 1).collect()
}

/// The step count for the current mode: 24 with the CA, 12 without it.
pub fn total_steps(ca_play: bool) -> usize {
    if ca_play { STEPS } else { SHEET_STEPS }
}

/// The next column, wrapping at the end of the playable roll.
pub fn next_step(step: usize, ca_play: bool) -> usize {
    (step + 1) % total_steps(ca_play)
}

/// The previous column, wrapping.
pub fn prev_step(step: usize, ca_play: bool) -> usize {
    (step + total_steps(ca_play) - 1) % total_steps(ca_play)
}

/// `a + b√3`, with a readable sign.
pub fn fmt_energy((a, b): (i64, i64)) -> String {
    if b == 0 {
        return a.to_string();
    }
    let sign = if b > 0 { "+" } else { "-" };
    if a == 0 {
        return if b > 0 {
            format!("{}√3", b.abs())
        } else {
            format!("-{}√3", b.abs())
        };
    }
    format!("{a} {sign} {}√3", b.abs())
}

/// The pitch-class names of a mask, in chromatic order; `rest` for silence.
pub fn names(mask: u16) -> String {
    let ns = bits(mask);
    if ns.is_empty() {
        return "rest".to_string();
    }
    ns.iter()
        .map(|&i| NOTE_NAMES[i])
        .collect::<Vec<_>>()
        .join(" ")
}

/// The exact readout of one chord: DFT energies in `Z[√3]`, the interval
/// vector, and whether the root sum `X(1)` vanishes.
#[derive(Clone, PartialEq, Eq)]
pub struct Analysis {
    /// The indicator's DFT values `X(k)`.
    pub spectrum: [Elem<Root<N>>; N],
    /// `|X(k)|² = a + b√3`, k = 0..11.
    pub energies: [(i64, i64); N],
    /// Interval classes 1..6: autocorrelation at +d, with the tritone halved.
    pub interval_vector: [usize; 6],
    /// Is `X(1) = Σ_{j ∈ S} ζ^j` zero?
    pub root_sum_zero: bool,
}

/// The real-subfield coordinates of `x · conj(x)`: `(a, b)` for `a + b√3`.
///
/// A real element has `c₂ = 0` and `c₁ = −2c₃`; then `c₀ + c₁ζ + c₃ζ³ =
/// c₀ + (c₁/2)√3`. The assertions are the receipt on the extraction.
pub fn energy_ab(x: &Elem<Root<N>>) -> (i64, i64) {
    let e = x.multiply(&x.conjugate());
    let (c0, c1, c2, c3) = (
        e.coefficient(0),
        e.coefficient(1),
        e.coefficient(2),
        e.coefficient(3),
    );
    assert!(c2 == 0, "the energy is not in the real subfield: c₂ = {c2}");
    assert!(
        c1 % 2 == 0 && c3 == -(c1 / 2),
        "the real subfield pairing is not c₁ = −2c₃: ({c1}, {c3})"
    );
    (c0, c1 / 2)
}

/// The exact DFT analysis of a pitch-class mask.
pub fn analyze(mask: u16) -> Analysis {
    let indicator: [i64; N] = core::array::from_fn(|j| i64::from((mask >> j) & 1 == 1));
    let spectrum = dft::<Root<N>, N>(indicator);
    let energies = core::array::from_fn(|k| energy_ab(&spectrum[k]));
    let zero = Elem::<Root<N>>::zero();
    let root_sum_zero = spectrum[1].same(&zero);

    // A(d) = |S ∩ (S − d)|: ordered pairs at step d, then the tritone halves.
    let a = |d: usize| -> usize {
        (0..N)
            .filter(|&x| (mask >> x) & 1 == 1 && (mask >> ((x + d) % N)) & 1 == 1)
            .count()
    };
    let interval_vector = [a(1), a(2), a(3), a(4), a(5), a(6) / 2];

    Analysis {
        spectrum,
        energies,
        interval_vector,
        root_sum_zero,
    }
}

/// The notes one column sends to the synth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepSound {
    /// MIDI notes to play.
    pub notes: Vec<u8>,
    /// An optional low root, for the CA generations.
    pub bass: Option<u8>,
    /// Written or evolved: the synth uses it to pick the timbre.
    pub voice: Voice,
}

/// Which half of the roll a column belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// The warm written sheet.
    Written,
    /// The cool automaton.
    Evolved,
}

/// What a column sounds like. Written columns play their notes at octave 4;
/// CA columns play the notes that are *born* at octave 5, over the lowest
/// active pitch class as a bass. If no note is born, the bass speaks alone.
pub fn step_sound(frames: &[u16; STEPS], step: usize, ca_play: bool) -> StepSound {
    if step < SHEET_STEPS {
        let notes = bits(frames[step])
            .into_iter()
            .map(|pc| 60 + pc as u8)
            .collect();
        StepSound {
            notes,
            bass: None,
            voice: Voice::Written,
        }
    } else if ca_play {
        let current = frames[step];
        let previous = frames[step - 1];
        let born = current & !previous;
        let mut notes: Vec<u8> = bits(born).into_iter().map(|pc| 72 + pc as u8).collect();
        if notes.is_empty() {
            // A flat generation: let the two highest active notes answer.
            notes = bits(current)
                .into_iter()
                .rev()
                .take(2)
                .map(|pc| 72 + pc as u8)
                .collect();
        }
        let bass = bits(current).first().map(|&pc| 48 + pc as u8);
        StepSound {
            notes,
            bass,
            voice: Voice::Evolved,
        }
    } else {
        StepSound {
            notes: Vec::new(),
            bass: None,
            voice: Voice::Evolved,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_110_wraps_a_single_cell() {
        // A single 1 at pitch class 0 makes 0 and 11 under rule 110.
        assert_eq!(bits(ca_step(1 << 0, CaRule::Rule110)), vec![0, 11]);
    }

    #[test]
    fn the_c_major_seed_grows_the_known_branch() {
        let frames = build_frames(&DEFAULT_SHEET, CaRule::Rule110);
        assert_eq!(frames[11], SEED_MAJOR);
        assert_eq!(bits(frames[12]), vec![0, 3, 4, 6, 7, 11]);
        // The sheet half is copied exactly and is never rewritten by the CA.
        assert_eq!(&frames[..SHEET_STEPS], &DEFAULT_SHEET);
    }

    #[test]
    fn the_major_triad_is_the_docs_triad() {
        let a = analyze(SEED_MAJOR);
        assert_eq!(a.interval_vector, [0, 0, 1, 1, 1, 0]);
        assert!(!a.root_sum_zero);
        assert_eq!(a.energies[0], (9, 0));
        assert_eq!(a.energies[1], (2, -1));
        assert_eq!(a.energies[5], (2, 1));
        assert_eq!(a.energies[6], (1, 0));
        // Parseval: Σ E(k) = 12·|S|.
        let sum: i64 = a.energies.iter().map(|&(x, _)| x).sum();
        assert_eq!(sum, 36);
        assert!(a.energies.iter().all(|&(_, y)| y == 0 || y.abs() <= 4));
    }

    #[test]
    fn the_augmented_triad_vanishes_and_its_spectrum_is_flat_on_the_duals() {
        let a = analyze((1 << 0) | (1 << 4) | (1 << 8));
        assert!(a.root_sum_zero);
        assert_eq!(a.interval_vector, [0, 0, 0, 3, 0, 0]);
        for (k, &e) in a.energies.iter().enumerate() {
            assert_eq!(e, if k % 3 == 0 { (9, 0) } else { (0, 0) }, "k = {k}");
        }
    }

    #[test]
    fn the_sheet_sounds_the_written_note_then_the_born_notes() {
        let frames = build_frames(&DEFAULT_SHEET, CaRule::Rule110);
        let written = step_sound(&frames, 0, true);
        assert_eq!(written.notes, vec![64]); // E4
        assert_eq!(written.voice, Voice::Written);
        let evolved = step_sound(&frames, 12, true);
        assert_eq!(evolved.voice, Voice::Evolved);
        assert_eq!(evolved.bass, Some(48)); // C3: the lowest active class is C
        assert_eq!(evolved.notes, vec![75, 78, 83]); // born: 3,6,11 -> D#5, F#5, B5
        let off = step_sound(&frames, 12, false);
        assert!(off.notes.is_empty() && off.bass.is_none());
    }

    #[test]
    fn the_circle_of_fifths_is_a_generator() {
        let mut seen = [false; N];
        let mut pc = 0usize;
        for _ in 0..N {
            assert!(!seen[pc]);
            seen[pc] = true;
            pc = (pc + 7) % N;
        }
        assert!(seen.iter().all(|&b| b));
    }
}
