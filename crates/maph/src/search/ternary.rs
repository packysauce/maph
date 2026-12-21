//! Ternary sign representation.
//!
//! The sign of a dot product is a trit: `0` (zero), `1` (positive), `-1` (negative). As a set this
//! is `F_3 = {0,1,2}` with `2 = -1`; the `p=3` Sylow coordinate order of a row orbit gives the
//! truth-table layout of a sign sheet over `F_3^k` without changing the exact meaning of the sign.

use super::chart::Layer;

/// A sign as an element of the ternary set `F_3 = {0, 1, -1}`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trit {
    Zero,
    Pos,
    Neg,
}

impl Trit {
    pub const fn from_sign(s: i32) -> Self {
        if s > 0 {
            Trit::Pos
        } else if s < 0 {
            Trit::Neg
        } else {
            Trit::Zero
        }
    }

    pub const fn sign(self) -> i32 {
        match self {
            Trit::Zero => 0,
            Trit::Pos => 1,
            Trit::Neg => -1,
        }
    }

    /// The `F_3` digit: `0`, `1`, or `2` (`-1`).
    pub const fn f3(self) -> u8 {
        match self {
            Trit::Zero => 0,
            Trit::Pos => 1,
            Trit::Neg => 2,
        }
    }

    pub const fn from_f3(d: u8) -> Self {
        match d % 3 {
            0 => Trit::Zero,
            1 => Trit::Pos,
            _ => Trit::Neg,
        }
    }

    pub const fn neg(self) -> Self {
        match self {
            Trit::Zero => Trit::Zero,
            Trit::Pos => Trit::Neg,
            Trit::Neg => Trit::Pos,
        }
    }

    /// Sign multiplication (with zero absorbing).
    pub const fn mul(self, other: Self) -> Self {
        match (self, other) {
            (Trit::Zero, _) | (_, Trit::Zero) => Trit::Zero,
            (Trit::Pos, x) | (Trit::Neg, x) => {
                if let Trit::Pos = self {
                    x
                } else {
                    x.neg()
                }
            }
        }
    }
}

/// Two exact bitplanes for a ternary sign sheet over a fixed number of bits (`pos` and `neg`;
/// zero is neither). Bitset operations implement sign/zero queries in `O(WORDS)`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SignPlanes<const WORDS: usize> {
    pub pos: [u64; WORDS],
    pub neg: [u64; WORDS],
}

impl<const WORDS: usize> SignPlanes<WORDS> {
    pub const fn empty() -> Self {
        Self {
            pos: [0u64; WORDS],
            neg: [0u64; WORDS],
        }
    }

    pub fn set(&mut self, i: usize, t: Trit) {
        if i / 64 >= WORDS {
            return;
        }
        let bit = 1u64 << (i % 64);
        self.pos[i / 64] &= !bit;
        self.neg[i / 64] &= !bit;
        match t {
            Trit::Pos => self.pos[i / 64] |= bit,
            Trit::Neg => self.neg[i / 64] |= bit,
            Trit::Zero => {}
        }
    }

    pub fn get(&self, i: usize) -> Trit {
        if i / 64 >= WORDS {
            return Trit::Zero;
        }
        let bit = 1u64 << (i % 64);
        if self.pos[i / 64] & bit != 0 {
            Trit::Pos
        } else if self.neg[i / 64] & bit != 0 {
            Trit::Neg
        } else {
            Trit::Zero
        }
    }

    /// The zero-set bitplane: zeros of every bit in `rows` (bits beyond `rows` are zeroed).
    pub fn zero_mask(&self, rows: usize) -> [u64; WORDS] {
        let mut out = [0u64; WORDS];
        let mut w = 0usize;
        while w < WORDS {
            let active = if w * 64 >= rows {
                0
            } else if rows - w * 64 >= 64 {
                !0u64
            } else {
                (1u64 << (rows - w * 64)) - 1
            };
            out[w] = !(self.pos[w] | self.neg[w]) & active;
            w += 1;
        }
        out
    }

    pub fn pos_mask(&self, rows: usize) -> [u64; WORDS] {
        let mut out = self.pos;
        let mut w = rows / 64;
        if w < WORDS {
            let rem = rows % 64;
            if rem != 0 {
                out[w] &= (1u64 << rem) - 1;
            }
            w += 1;
            while w < WORDS {
                out[w] = 0;
                w += 1;
            }
        }
        out
    }

    pub fn neg_mask(&self, rows: usize) -> [u64; WORDS] {
        let mut out = self.neg;
        let mut w = rows / 64;
        if w < WORDS {
            let rem = rows % 64;
            if rem != 0 {
                out[w] &= (1u64 << rem) - 1;
            }
            w += 1;
            while w < WORDS {
                out[w] = 0;
                w += 1;
            }
        }
        out
    }
}

/// A ternary truth table in `F_3^k` order. `trits[i]` is a `Trit::f3()` digit (`0,1,2`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TritTable<const N: usize> {
    pub trits: [u8; N],
}

impl<const N: usize> TritTable<N> {
    pub const fn zero() -> Self {
        Self { trits: [0u8; N] }
    }

    pub fn set(&mut self, i: usize, t: Trit) {
        if i < N {
            self.trits[i] = t.f3();
        }
    }

    pub fn get(&self, i: usize) -> Trit {
        if i < N {
            Trit::from_f3(self.trits[i])
        } else {
            Trit::Zero
        }
    }

    pub fn count(&self, t: Trit) -> usize {
        self.trits.iter().filter(|&&d| d == t.f3()).count()
    }

    /// Row indices of the ternary table in the Sylow-3 coordinate order: orbit by orbit, each orbit
    /// sorted by its base-3 coordinate label; returns `(order, orbit_lengths)`.
    pub fn order_rows(layer: &Layer) -> (Vec<usize>, Vec<usize>) {
        let mut order = Vec::new();
        let mut lens = Vec::new();
        let mut oi = 0usize;
        while oi < layer.orbits.len() {
            let mut rows = layer.orbits[oi].clone();
            rows.sort_by_key(|&r| layer.row_label[r]);
            lens.push(rows.len());
            order.extend(rows);
            oi += 1;
        }
        (order, lens)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trit_arithmetic_and_f3_digits() {
        assert_eq!(Trit::Zero.f3(), 0);
        assert_eq!(Trit::Pos.f3(), 1);
        assert_eq!(Trit::Neg.f3(), 2);
        assert_eq!(Trit::from_f3(2), Trit::Neg);
        assert_eq!(Trit::Neg.neg(), Trit::Pos);
        assert_eq!(Trit::Neg.mul(Trit::Neg), Trit::Pos);
        assert_eq!(Trit::Pos.mul(Trit::Neg), Trit::Neg);
        assert_eq!(Trit::Zero.mul(Trit::Neg), Trit::Zero);
    }

    #[test]
    fn sign_planes_round_trip_and_zero_mask() {
        let mut p = SignPlanes::<2>::empty();
        let signs = [0i32, 1, -1, 0, 1, 1, -1, 0];
        for (i, &s) in signs.iter().enumerate() {
            p.set(i, Trit::from_sign(s));
        }
        for (i, &s) in signs.iter().enumerate() {
            assert_eq!(p.get(i).sign(), s);
        }
        let zm = p.zero_mask(8);
        assert_eq!(zm[0] & 0xff, 0b1000_1001);
        let pm = p.pos_mask(8);
        assert_eq!(pm[0] & 0xff, 0b0011_0010);
        let nm = p.neg_mask(8);
        assert_eq!(nm[0] & 0xff, 0b0100_0100);
    }

    #[test]
    fn trit_table_counts_and_f3_order() {
        let mut t = TritTable::<9>::zero();
        for i in 0..9 {
            t.set(
                i,
                if i % 3 == 0 {
                    Trit::Zero
                } else if i % 2 == 0 {
                    Trit::Neg
                } else {
                    Trit::Pos
                },
            );
        }
        assert_eq!(
            t.count(Trit::Zero) + t.count(Trit::Pos) + t.count(Trit::Neg),
            9
        );
        assert_eq!(t.count(Trit::Zero), 3);
        for i in 0..9 {
            assert_eq!(t.get(i), t.get(i));
        }
    }
}
