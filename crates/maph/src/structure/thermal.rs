//! The exact thermal move on finite-group link lattices.
//!
//! A greedy sweep settles and freezes; to watch a lattice *fluctuate* it
//! needs a temperature. For a finite link group the action is an integer,
//! so a single-link move has an integer action difference `d` in a bounded
//! set, and the whole Boltzmann weight collapses into a frozen threshold
//! table: `thresholds[d] = floor(2^32 · exp(-beta · d))`. Build the table
//! once (the only place a transcendental appears, and it is a constant like
//! a CODATA value), then the sweep is integer arithmetic over the group
//! with a deterministic xorshift draw — bit-reproducible from
//! `(start state, seed, table)`.
//!
//! The move is the standard Metropolis step on a link: propose `g · U` with
//! `g` drawn uniformly from the group (the identity is a null move), accept
//! when `d <= 0` or when a 32-bit draw falls below `thresholds[d]`.

/// The largest action difference a single-link move can make on the link
/// lattices here: two plaquettes of at most 9 (a triangle of the 27-group),
/// so 18. (An SU(2) square plaquette is at most 4, so at most 8.)
pub const MAX_DELTA: usize = 18;

/// The frozen Boltzmann thresholds for `d = 0..=MAX_DELTA`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Boltzmann {
    pub thresholds: [u32; MAX_DELTA + 1],
}

impl Boltzmann {
    /// Infinite temperature (`beta = 0`): accept every move.
    pub const fn hot() -> Self {
        Boltzmann {
            thresholds: [u32::MAX; MAX_DELTA + 1],
        }
    }

    /// Zero temperature (`beta = ∞`): accept only moves that lower the
    /// action (a plain greedy sweep).
    pub const fn cold() -> Self {
        Boltzmann {
            thresholds: [0u32; MAX_DELTA + 1],
        }
    }
}

#[cfg(feature = "std")]
impl Boltzmann {
    /// Build the threshold table at `beta`: `floor(2^32 · exp(-beta·d))`.
    /// This is the one transcendental in the thermal path; it is evaluated
    /// once per table, and the dynamics afterwards is pure integer.
    pub fn new(beta: f64) -> Self {
        let mut thresholds = [0u32; MAX_DELTA + 1];
        let mut d = 0usize;
        while d <= MAX_DELTA {
            let x = beta * d as f64;
            let v = if x > 40.0 {
                0.0
            } else {
                (-x).exp() * 4294967296.0
            };
            thresholds[d] = if v >= 4_294_967_295.0 {
                u32::MAX
            } else {
                v as u32
            };
            d += 1;
        }
        Boltzmann { thresholds }
    }
}

/// A deterministic xorshift64: the sweep's only randomness, so a run
/// replays exactly from its seed.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// A generator from a nonzero seed (zero is replaced by the golden
    /// ratio constant).
    pub const fn new(seed: u64) -> Self {
        Rng {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        }
    }

    /// The next 64-bit word.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// A uniform integer in `0..n` (multiply-shift; `n > 0`).
    pub fn below(&mut self, n: u64) -> u64 {
        ((self.next_u64() as u128 * n as u128) >> 64) as u64
    }
}

/// What a finite-group link lattice must expose to the thermal move.
pub trait LinkLattice {
    /// The group element on a link.
    type Link: Copy + PartialEq + 'static;
    /// Every element of the group (the trial multipliers and the null move).
    const ELEMENTS: &'static [Self::Link];

    /// The number of links.
    fn len(&self) -> usize;
    /// The link at flat index `i`.
    fn link(&self, i: usize) -> Self::Link;
    /// Overwrite the link at flat index `i`.
    fn set(&mut self, i: usize, value: Self::Link);
    /// The trial move: multiply link `a` on the left by `g`.
    fn left_mul(a: Self::Link, g: Self::Link) -> Self::Link;
    /// The sum of the actions of the plaquettes touching link `i`.
    fn local_action(&self, i: usize) -> i32;
}

/// One Metropolis sweep over every link. Returns the number of accepted
/// moves (a null move — `g` the identity — counts as accepted: nothing
/// changed).
pub fn metropolis<L: LinkLattice>(l: &mut L, table: &Boltzmann, rng: &mut Rng) -> u64 {
    let mut accepted = 0u64;
    let g_len = L::ELEMENTS.len() as u64;
    for i in 0..l.len() {
        let old = l.link(i);
        let before = l.local_action(i);
        let g = L::ELEMENTS[rng.below(g_len) as usize];
        l.set(i, L::left_mul(old, g));
        let after = l.local_action(i);
        let delta = after - before;
        let keep = delta <= 0 || ((rng.next_u64() as u32) < table.thresholds[delta as usize]);
        if keep {
            accepted += 1;
        } else {
            l.set(i, old);
        }
    }
    accepted
}
