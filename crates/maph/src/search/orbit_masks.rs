//! Fixed-size, const-friendly mask orbit reduction in the no-std core.
//!
//! No heap, no maps, no clones: masks are `[u64; W]`, generators are permuted index arrays
//! `[usize; N]`, and the orbit table is fixed `[u32; CAP]` storage. All functions are `const fn`
//! so the same algorithm can be evaluated at compile time or emitted.

use maph_macros::{cuda, metal};

/// Equality of two fixed-size masks without slice/array trait comparisons (not const).
#[cuda(W = 4)]
#[metal(W = 4)]
pub const fn mask_eq<const W: usize>(a: &[u64; W], b: &[u64; W]) -> bool {
    let mut i = 0usize;
    while i < W {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// Move bit `p` to bit `perm[p]` for every set bit `p` of `mask`, writing into `out`.
#[cuda(W = 4, N = 256)]
#[metal(W = 4, N = 256)]
pub const fn permute_mask_bits<const W: usize, const N: usize>(
    mask: &[u64; W],
    perm: &[usize; N],
    out: &mut [u64; W],
) {
    let mut w = 0usize;
    while w < W {
        out[w] = 0;
        w += 1;
    }
    w = 0;
    let one: u64 = 1;
    while w < W {
        let mut bits: u64 = mask[w];
        while bits != 0 {
            let mut b: usize = 0;
            let mut probe: u64 = 1;
            while (bits & probe) == 0 {
                b += 1;
                probe <<= 1;
            }
            bits &= bits - 1;
            let p: usize = w * 64 + b;
            if p < N {
                let q: usize = perm[p];
                if q / 64 < W {
                    out[q / 64] |= one << (q % 64);
                }
            }
        }
        w += 1;
    }
}

/// A small fixed generator set: the active slots are a few `u64`s and each permutation is
/// `N` bytes (for `N <= 256`). `iter()` yields only active generators without allocation.
#[derive(Clone, Copy)]
pub struct GeneratorSet<const G: usize, const N: usize, const WORDS: usize> {
    active: [u64; WORDS],
    perms: [[u32; N]; G],
}

impl<const G: usize, const N: usize, const WORDS: usize> GeneratorSet<G, N, WORDS> {
    pub const fn empty() -> Self {
        Self {
            active: [0u64; WORDS],
            perms: [[0u32; N]; G],
        }
    }

    pub fn set(&mut self, slot: usize, perm: &[usize]) {
        if slot >= G || slot / 64 >= WORDS {
            return;
        }
        let mut i = 0usize;
        while i < N {
            self.perms[slot][i] = if i < perm.len() {
                perm[i] as u32
            } else {
                i as u32
            };
            i += 1;
        }
        self.active[slot / 64] |= 1u64 << (slot % 64);
    }

    pub fn clear(&mut self, slot: usize) {
        if slot < G && slot / 64 < WORDS {
            self.active[slot / 64] &= !(1u64 << (slot % 64));
        }
    }

    pub fn len(&self) -> usize {
        let mut n = 0usize;
        let mut w = 0usize;
        while w < WORDS {
            n += self.active[w].count_ones() as usize;
            w += 1;
        }
        n
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub const fn perms(&self) -> &[[u32; N]; G] {
        &self.perms
    }

    pub fn iter(&self) -> GeneratorIter<'_, G, N, WORDS> {
        GeneratorIter {
            set: self,
            word: 0,
            bits: self.active[0],
        }
    }
}

pub struct GeneratorIter<'a, const G: usize, const N: usize, const WORDS: usize> {
    set: &'a GeneratorSet<G, N, WORDS>,
    word: usize,
    bits: u64,
}

impl<'a, const G: usize, const N: usize, const WORDS: usize> Iterator
    for GeneratorIter<'a, G, N, WORDS>
{
    type Item = (usize, &'a [u32; N]);
    fn next(&mut self) -> Option<Self::Item> {
        while self.word < WORDS {
            if self.bits != 0 {
                let bit = self.bits.trailing_zeros() as usize;
                self.bits &= self.bits - 1;
                let slot = self.word * 64 + bit;
                if slot < G {
                    return Some((slot, &self.set.perms[slot]));
                }
            }
            self.word += 1;
            if self.word < WORDS {
                self.bits = self.set.active[self.word];
            }
        }
        None
    }
}

/// Sum the words of a mask through a fixed-array iterator (`for x in mask.iter()`), a walker
/// test for structural iterator lowering.
#[cuda]
#[metal]
pub fn mask_word_sum(mask: [u64; 4]) -> u64 {
    let mut total: u64 = 0;
    for x in mask.iter() {
        total += x;
    }
    total
}

/// Iterator-typed parameter test: `I: Iterator<Item = u64>` lowers the loop to the
/// `next(it, &mut x)` protocol with a typed item local.
#[cuda]
#[metal]
pub fn iterator_sum<I: Iterator<Item = u64>>(it: I) -> u64 {
    let mut total: u64 = 0;
    for x in it {
        total += x;
    }
    total
}

/// FNV-style xor/shift hash of a fixed-size mask.
#[cuda(W = 4)]
#[metal(W = 4)]
pub const fn mask_hash<const W: usize>(mask: &[u64; W]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325u64;
    let mut i: usize = 0;
    while i < W {
        let mut b: usize = 0;
        while b < 8 {
            h ^= (mask[i] >> (b * 8)) & 0xffu64;
            h = (h << 11) | (h >> 53);
            h ^= h >> 7;
            b += 1;
        }
        i += 1;
    }
    h
}

/// Fixed-table indexed mask orbit reduction: no heap, no hash maps, no clones. `table` is an
/// open-addressed caller-supplied `[u32; TABLE]` storing mask index + 1 (0 = empty).
/// Returns `(rep_count, complete)`.
pub const fn orbit_reduce_masks_indexed<
    const GENS: usize,
    const N: usize,
    const W: usize,
    const TABLE: usize,
    const GEN_WORDS: usize,
>(
    masks: &[[u64; W]],
    count: usize,
    gen_count: usize,
    gens: &GeneratorSet<GENS, N, GEN_WORDS>,
    table: &mut [u32; TABLE],
    orbit_of: &mut [u32],
    reps: &mut [u32],
    sizes: &mut [u32],
    stack: &mut [u32],
) -> (usize, bool) {
    let mut complete = true;
    // Populate table.
    if count > masks.len() || count > orbit_of.len() {
        return (0, false);
    }
    let mut i = 0usize;
    while i < count {
        let h = mask_hash::<W>(&masks[i]);
        let mut slot = (h as usize) & (TABLE - 1);
        let mut placed = false;
        let mut probes = 0usize;
        while probes < TABLE {
            if table[slot] == 0 {
                table[slot] = (i + 1) as u32;
                placed = true;
                break;
            }
            let j = (table[slot] - 1) as usize;
            if mask_eq::<W>(&masks[j], &masks[i]) {
                placed = true;
                break;
            }
            slot = (slot + 1) & (TABLE - 1);
            probes += 1;
        }
        if !placed {
            complete = false;
        }
        orbit_of[i] = u32::MAX;
        i += 1;
    }
    let mut rep_count = 0usize;
    let mut start = 0usize;
    while start < count {
        if orbit_of[start] == u32::MAX {
            let id = rep_count as u32;
            if rep_count < reps.len() {
                reps[rep_count] = start as u32;
                rep_count += 1;
            } else {
                complete = false;
                break;
            }
            orbit_of[start] = id;
            if stack.is_empty() {
                complete = false;
                break;
            }
            let mut top = 1usize;
            stack[0] = start as u32;
            let mut size = 0u32;
            while top > 0 {
                top -= 1;
                let k = stack[top] as usize;
                size += 1;
                let mut gi = 0usize;
                while gi < gen_count && gi < GENS {
                    if (gens.active[gi / 64] >> (gi % 64)) & 1 == 0 {
                        gi += 1;
                        continue;
                    }
                    let mut img = [0u64; W];
                    permute_mask_bytes::<W, N>(&masks[k], &gens.perms[gi], &mut img);
                    let mut found = u32::MAX;
                    let h = mask_hash::<W>(&img);
                    let mut slot = (h as usize) & (TABLE - 1);
                    let mut probes = 0usize;
                    while probes < TABLE {
                        if table[slot] == 0 {
                            break;
                        }
                        let j = (table[slot] - 1) as usize;
                        if mask_eq::<W>(&masks[j], &img) {
                            found = j as u32;
                            break;
                        }
                        slot = (slot + 1) & (TABLE - 1);
                        probes += 1;
                    }
                    if found == u32::MAX {
                        complete = false;
                    } else if orbit_of[found as usize] == u32::MAX {
                        orbit_of[found as usize] = id;
                        if top < stack.len() {
                            stack[top] = found;
                            top += 1;
                        } else {
                            complete = false;
                        }
                    }
                    gi += 1;
                }
            }
            sizes[id as usize] = size;
        }
        start += 1;
    }
    (rep_count, complete)
}

/// Packed-generator variant of [`permute_mask_bits`] (`u32` permutation entries so the
/// dialect type table can spell them).
#[cuda(W = 4, N = 256)]
#[metal(W = 4, N = 256)]
pub const fn permute_mask_bytes<const W: usize, const N: usize>(
    mask: &[u64; W],
    perm: &[u32; N],
    out: &mut [u64; W],
) {
    let mut w: usize = 0;
    while w < W {
        out[w] = 0;
        w += 1;
    }
    w = 0;
    let one: u64 = 1;
    while w < W {
        let mut bits: u64 = mask[w];
        while bits != 0 {
            let mut b: usize = 0;
            let mut probe: u64 = 1;
            while (bits & probe) == 0 {
                b += 1;
                probe <<= 1;
            }
            bits &= bits - 1;
            let p: usize = w * 64 + b;
            if p < N {
                let q: usize = perm[p] as usize;
                if q / 64 < W {
                    out[q / 64] |= one << (q % 64);
                }
            }
        }
        w += 1;
    }
}

/// Orbit table of a mask list under a list of permutation generators.
#[derive(Clone, Copy)]
pub struct MaskOrbitTable<const CAP: usize> {
    pub reps: [u32; CAP],
    pub orbit_of: [u32; CAP],
    pub size_of: [u32; CAP],
    pub rep_count: usize,
    pub complete: bool,
}

/// Reduce `masks[..count]` to orbits under `gens` by fixed-array BFS: no heap, no hash map,
/// no per-step clones (each image is a fixed `[u64; W]` value).
pub const fn orbit_reduce_masks<
    const CAP: usize,
    const GENS: usize,
    const N: usize,
    const W: usize,
>(
    masks: &[[u64; W]; CAP],
    count: usize,
    gens: &[[usize; N]; GENS],
) -> MaskOrbitTable<CAP> {
    let mut reps = [0u32; CAP];
    let mut orbit_of = [u32::MAX; CAP];
    let mut size_of = [0u32; CAP];
    let mut stack = [0u32; CAP];
    let mut complete = true;
    let mut rep_count = 0usize;
    let mut start = 0usize;
    while start < count {
        if orbit_of[start] == u32::MAX {
            let id = rep_count as u32;
            reps[rep_count] = start as u32;
            rep_count += 1;
            orbit_of[start] = id;
            let mut top = 1usize;
            stack[0] = start as u32;
            let mut size = 0u32;
            while top > 0 {
                top -= 1;
                let k = stack[top] as usize;
                size += 1;
                let mut gi = 0usize;
                while gi < GENS {
                    let mut img = [0u64; W];
                    permute_mask_bits::<W, N>(&masks[k], &gens[gi], &mut img);
                    let mut found = u32::MAX;
                    let mut j = 0usize;
                    while j < count {
                        if mask_eq::<W>(&masks[j], &img) {
                            found = j as u32;
                            break;
                        }
                        j += 1;
                    }
                    if found == u32::MAX {
                        complete = false;
                    } else if orbit_of[found as usize] == u32::MAX {
                        orbit_of[found as usize] = id;
                        if top < CAP {
                            stack[top] = found;
                            top += 1;
                        } else {
                            complete = false;
                        }
                    }
                    gi += 1;
                }
            }
            size_of[id as usize] = size;
        }
        start += 1;
    }
    MaskOrbitTable {
        reps,
        orbit_of,
        size_of,
        rep_count,
        complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASKS: [[u64; 1]; 6] = [[1], [2], [4], [3], [6], [5]];
    const GENS: [[usize; 3]; 1] = [[1, 2, 0]]; // 3-cycle on bits
    const TABLE: MaskOrbitTable<6> = orbit_reduce_masks::<6, 1, 3, 1>(&MASKS, 6, &GENS);

    #[test]
    fn const_orbit_reduction_of_masks() {
        assert!(TABLE.complete);
        assert_eq!(TABLE.rep_count, 2);
        assert_eq!(TABLE.size_of[0], 3);
        assert_eq!(TABLE.size_of[1], 3);
    }

    #[test]
    fn permute_bits_moves_sets() {
        let p = [1usize, 2, 0];
        let mut moved = [0u64; 1];
        permute_mask_bits::<1, 3>(&[0b001], &p, &mut moved);
        assert_eq!(moved, [0b010]);
    }

    #[test]
    fn indexed_table_orbit_reduction_matches() {
        let masks: [[u64; 1]; 6] = [[1], [2], [4], [3], [6], [5]];
        let mut gens = GeneratorSet::<1, 3, 1>::empty();
        gens.set(0, &[1, 2, 0]);
        let mut table = [0u32; 16];
        let mut orbit = [u32::MAX; 6];
        let mut reps = [0u32; 6];
        let mut sizes = [0u32; 6];
        let mut stack = [0u32; 6];
        let (rc, complete) = orbit_reduce_masks_indexed::<1, 3, 1, 16, 1>(
            &masks, 6, 1, &gens, &mut table, &mut orbit, &mut reps, &mut sizes, &mut stack,
        );
        assert!(complete);
        assert_eq!(rc, 2);
        assert_eq!(sizes[0], 3);
        assert_eq!(sizes[1], 3);
        let slots: Vec<(usize, [u32; 3])> = gens.iter().map(|(s, p)| (s, *p)).collect();
        assert_eq!(slots, vec![(0, [1u32, 2, 0])]);
    }
}
