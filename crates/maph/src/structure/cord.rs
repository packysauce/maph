//! Cyclic indexed sequences and their iterator-like adapters.
//!
//! Search terms: telephone cord, protein, zipper, cyclic word, tape, fold, expand, contract,
//! shift, zip, overlap, grid flatten, row-major, column-major.
//!
//! A [`Cord`] is a finite cyclic sequence with random access: `symbol(i)` wraps modulo
//! `len()`. It is deliberately small and object-free, so adapters (`CordIter`, `Shifted`,
//! `Zipped`) compose the way `Iterator` adapters do. [`Expansion`] and [`Contraction`] are the
//! 16x16 ↔ 256 bridge: a scan order turns a grid into a cord and folds the cord back.

use core::iter::FusedIterator;

use crate::structure::pow2_mask::Pow2Mask;

/// A finite cyclic sequence with random access.
///
/// Implementations must accept any index (wrapping modulo [`Cord::len`]). `Symbol` is `Copy`
/// and comparable so `zip`/`overlap` can be composed without allocation.
pub trait Cord {
    /// The element stored at each cyclic index.
    type Symbol: Copy + PartialEq;

    /// Number of positions on the cord; a unit-period cord is empty.
    fn len(&self) -> usize;

    /// Whether the cord has no positions.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The symbol at `index`, taken modulo [`Cord::len`].
    fn symbol(&self, index: usize) -> Self::Symbol;

    /// The symbol at a signed index, wrapping through negative offsets.
    fn at(&self, index: isize) -> Self::Symbol
    where
        Self: Sized,
    {
        let span = self.len() as isize;
        assert!(span > 0, "a non-empty cord has a position");
        self.symbol(index.rem_euclid(span) as usize)
    }

    /// Iterate the cord once, front to back, without allocating.
    fn iter(&self) -> CordIter<'_, Self>
    where
        Self: Sized,
    {
        CordIter {
            cord: self,
            front: 0,
            back: self.len(),
        }
    }

    /// The same cord with every index shifted by `by` (the trit offsets are `-1, 0, 1`).
    fn shift(&self, by: isize) -> Shifted<'_, Self>
    where
        Self: Sized,
    {
        Shifted { cord: self, by }
    }

    /// Zip the cord with another cyclic cord at a relative `shift`.
    fn zip_with<'a, B: Cord>(&'a self, other: &'a B, shift: isize) -> Zipped<'a, Self, B>
    where
        Self: Sized,
    {
        Zipped {
            left: self,
            right: other,
            shift,
        }
    }

    /// Number of positions where two equally long cords agree at a relative `shift`.
    fn overlap<B>(&self, other: &B, shift: isize) -> usize
    where
        Self: Sized,
        B: Cord<Symbol = Self::Symbol>,
    {
        let span = self.len();
        assert_eq!(span, other.len(), "overlap compares equal-length cords");
        self.zip_with(other, shift)
            .iter()
            .filter(|(a, b)| a == b)
            .count()
    }
}

impl<T: Copy + PartialEq, const N: usize> Cord for [T; N] {
    type Symbol = T;

    fn len(&self) -> usize {
        N
    }

    fn symbol(&self, index: usize) -> Self::Symbol {
        self[index % N]
    }
}

impl Cord for Pow2Mask<4> {
    type Symbol = bool;

    fn len(&self) -> usize {
        Self::BITS
    }

    fn symbol(&self, index: usize) -> Self::Symbol {
        self.test(index % Self::BITS)
    }
}

/// An iterator over a [`Cord`]; yields one full, cyclic lap.
#[derive(Clone, Debug)]
pub struct CordIter<'a, C: Cord + ?Sized> {
    cord: &'a C,
    front: usize,
    back: usize,
}

impl<C: Cord + ?Sized> Iterator for CordIter<'_, C> {
    type Item = C::Symbol;

    fn next(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }
        let out = self.cord.symbol(self.front);
        self.front += 1;
        Some(out)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.back - self.front;
        (remaining, Some(remaining))
    }
}

impl<C: Cord + ?Sized> DoubleEndedIterator for CordIter<'_, C> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }
        self.back -= 1;
        Some(self.cord.symbol(self.back))
    }
}

impl<C: Cord + ?Sized> ExactSizeIterator for CordIter<'_, C> {
    fn len(&self) -> usize {
        self.back - self.front
    }
}

impl<C: Cord + ?Sized> FusedIterator for CordIter<'_, C> {}

/// A cord viewed at a relative offset; an adapter produced by [`Cord::shift`].
#[derive(Clone, Debug)]
pub struct Shifted<'a, C: Cord + ?Sized> {
    cord: &'a C,
    by: isize,
}

impl<C: Cord + ?Sized> Cord for Shifted<'_, C> {
    type Symbol = C::Symbol;

    fn len(&self) -> usize {
        self.cord.len()
    }

    fn symbol(&self, index: usize) -> Self::Symbol {
        let span = self.len() as isize;
        assert!(span > 0, "a non-empty cord has a position");
        self.cord
            .symbol((index as isize + self.by).rem_euclid(span) as usize)
    }
}

/// A zipped pair of cords; an adapter produced by [`Cord::zip_with`].
#[derive(Clone, Debug)]
pub struct Zipped<'a, A: Cord + ?Sized, B: Cord + ?Sized> {
    left: &'a A,
    right: &'a B,
    shift: isize,
}

impl<A: Cord + ?Sized, B: Cord + ?Sized> Cord for Zipped<'_, A, B> {
    type Symbol = (A::Symbol, B::Symbol);

    fn len(&self) -> usize {
        self.left.len()
    }

    fn symbol(&self, index: usize) -> Self::Symbol {
        let span = self.right.len() as isize;
        assert!(span > 0, "a non-empty cord has a position");
        let right_index = (index as isize + self.shift).rem_euclid(span) as usize;
        (self.left.symbol(index), self.right.symbol(right_index))
    }
}

/// Expand a source object into a cord along a fixed scan order.
pub trait Expansion {
    /// The object being flattened.
    type Source;
    /// The cord produced from it.
    type Output: Cord;

    /// Flatten `source` into a cord.
    fn expand(&self, source: &Self::Source) -> Self::Output;
}

/// Contract a cord back into a target object along the inverse scan order.
pub trait Contraction {
    /// The cord being folded.
    type Input: Cord;
    /// The folded object.
    type Target;

    /// Fold `input` back into a target.
    fn contract(&self, input: &Self::Input) -> Self::Target;
}

/// A scan order that both expands and contracts along inverse directions.
///
/// The associated-type bounds are the round-trip law: `contract(expand(x))` must have the
/// source type, and `expand` accepts what `contract` produces.
pub trait Scan:
    Expansion + Contraction<Input = <Self as Expansion>::Output, Target = <Self as Expansion>::Source>
{
}

impl<T> Scan for T where
    T: Expansion + Contraction<Input = <T as Expansion>::Output, Target = <T as Expansion>::Source>
{
}

/// A 16x16 bit grid held as sixteen 16-bit row words.
pub type GridRows = [u16; 16];

/// The 256 positions of a flattened 16x16 grid.
pub type GridCord = [bool; 256];

/// Row-major scan: position `16 * row + column`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RowMajor;

/// Column-major scan: position `16 * column + row`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ColumnMajor;

macro_rules! impl_scan_grid {
    ($name:ty, $index:expr) => {
        impl Expansion for $name {
            type Source = GridRows;
            type Output = GridCord;

            fn expand(&self, source: &GridRows) -> GridCord {
                let mut cord = [false; 256];
                for (position, slot) in cord.iter_mut().enumerate() {
                    let row = $index[0](position);
                    let column = $index[1](position);
                    *slot = (source[row] >> column) & 1 == 1;
                }
                cord
            }
        }

        impl Contraction for $name {
            type Input = GridCord;
            type Target = GridRows;

            fn contract(&self, input: &GridCord) -> GridRows {
                let mut grid = [0u16; 16];
                for (position, bit) in input.iter().enumerate() {
                    let row = $index[0](position);
                    let column = $index[1](position);
                    if bit {
                        grid[row] |= 1u16 << column;
                    }
                }
                grid
            }
        }
    };
}

impl_scan_grid!(RowMajor, [|p: usize| p / 16, |p: usize| p % 16]);
impl_scan_grid!(ColumnMajor, [|p: usize| p % 16, |p: usize| p / 16]);
