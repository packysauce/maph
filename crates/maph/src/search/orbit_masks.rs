//! Fixed-size, const-friendly mask orbit reduction in the no-std core.
//!
//! No heap, no maps, no clones: masks are `[u64; W]`, generators are permuted index arrays
//! `[usize; N]`, and the orbit table is fixed `[u32; CAP]` storage. All functions are `const fn`
//! so the same algorithm can be evaluated at compile time or emitted.

/// Equality of two fixed-size masks without slice/array trait comparisons (not const).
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

/// Move bit `p` to bit `perm[p]` for every set bit `p` of `mask`.
pub const fn permute_mask_bits<const W: usize, const N: usize>(
    mask: &[u64; W],
    perm: &[usize; N],
) -> [u64; W] {
    let mut out = [0u64; W];
    let mut w = 0usize;
    while w < W {
        let mut bits = mask[w];
        while bits != 0 {
            let b = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let p = w * 64 + b;
            if p < N {
                let q = perm[p];
                if q / 64 < W {
                    out[q / 64] |= 1u64 << (q % 64);
                }
            }
        }
        w += 1;
    }
    out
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
                    let img = permute_mask_bits::<W, N>(&masks[k], &gens[gi]);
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
        let moved = permute_mask_bits::<1, 3>(&[0b001], &p);
        assert_eq!(moved, [0b010]);
    }
}
