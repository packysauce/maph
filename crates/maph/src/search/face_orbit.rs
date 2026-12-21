//! Generic face-orbit folding.
//!
//! A face tree (facets -> ridges -> subridges, or any graded incidence structure) is reduced
//! level by level by the stabiliser of the current face: children are collapsed to orbits under
//! the current group, and recursion continues with the child's stabiliser. The recursion
//! terminates when there are no children or the stabiliser becomes trivial; for a finite group
//! the strict stabiliser chain has depth at most the sum of the prime valuations of its order.

/// A finite group action on `Item` (`Item: Clone + Eq`).
pub trait GroupAction<Item: Clone + Eq>: Sized {
    type Elem: Clone;
    fn elements(&self) -> &[Self::Elem];
    fn act(&self, g: &Self::Elem, item: &Item) -> Item;
    /// The subgroup fixing `item`.
    fn stabilizer(&self, item: &Item) -> Self;
    fn order(&self) -> usize {
        self.elements().len()
    }
}

/// One node of the orbit-folded face tree: a representative, its orbit size under the parent
/// group, and the already-folded children under this node's stabiliser.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceOrbit<Item> {
    pub rep: Item,
    pub orbit_size: usize,
    pub children: Vec<FaceOrbit<Item>>,
}

impl<Item> FaceOrbit<Item> {
    /// Number of full-tree leaves represented by this folded tree (product of orbit sizes along
    /// each path, summed at branching nodes).
    pub fn leaf_count(&self) -> usize {
        if self.children.is_empty() {
            return self.orbit_size;
        }
        let mut total = 0usize;
        for c in &self.children {
            total += c.leaf_count();
        }
        self.orbit_size.saturating_mul(total)
    }

    pub fn depth(&self) -> usize {
        1 + self.children.iter().map(|c| c.depth()).max().unwrap_or(0)
    }

    pub fn orbit_sizes(&self) -> Vec<usize> {
        let mut out = vec![self.orbit_size];
        for c in &self.children {
            out.extend(c.orbit_sizes());
        }
        out
    }
}

/// Fold a face tree under `group`: children of every node are reduced to group orbits, and each
/// representative recurses under the child's stabiliser. `children` must be acyclic (a face has
/// strictly lower dimension than its parent).
pub fn fold_faces<Item, G, C>(root: Item, group: &G, children: C) -> FaceOrbit<Item>
where
    Item: Clone + Eq,
    G: GroupAction<Item>,
    C: Fn(&Item) -> Vec<Item>,
{
    fold_faces_ref(&root, group, &children)
}

fn fold_faces_ref<Item, G, C>(root: &Item, group: &G, children: &C) -> FaceOrbit<Item>
where
    Item: Clone + Eq,
    G: GroupAction<Item>,
    C: Fn(&Item) -> Vec<Item>,
{
    let kids = children(root);
    let mut visited = vec![false; kids.len()];
    let mut folded = Vec::new();
    for i in 0..kids.len() {
        if visited[i] {
            continue;
        }
        let seed = kids[i].clone();
        let mut orbit: Vec<Item> = Vec::new();
        for g in group.elements() {
            let img = group.act(g, &seed);
            if !orbit.contains(&img) {
                orbit.push(img);
            }
        }
        for (j, kid) in kids.iter().enumerate() {
            if orbit.contains(kid) {
                visited[j] = true;
            }
        }
        let rep = seed;
        let stab = group.stabilizer(&rep);
        let sub = fold_faces_ref(&rep, &stab, children);
        folded.push(FaceOrbit {
            orbit_size: orbit.len(),
            children: sub.children,
            rep,
        });
    }
    FaceOrbit {
        rep: root.clone(),
        orbit_size: 1,
        children: folded,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// S3 acting on 3-bit masks by permuting coordinates.
    #[derive(Clone)]
    struct S3 {
        elems: Vec<[usize; 3]>,
    }

    impl GroupAction<u8> for S3 {
        type Elem = [usize; 3];
        fn elements(&self) -> &[Self::Elem] {
            &self.elems
        }
        fn act(&self, g: &Self::Elem, item: &u8) -> u8 {
            let mut out = 0u8;
            for b in 0..3 {
                if (item >> b) & 1 == 1 {
                    out |= 1 << g[b];
                }
            }
            out
        }
        fn stabilizer(&self, item: &u8) -> Self {
            Self {
                elems: self
                    .elems
                    .iter()
                    .copied()
                    .filter(|g| self.act(g, item) == *item)
                    .collect(),
            }
        }
    }

    fn s3() -> S3 {
        S3 {
            elems: vec![
                [0, 1, 2],
                [0, 2, 1],
                [1, 0, 2],
                [1, 2, 0],
                [2, 0, 1],
                [2, 1, 0],
            ],
        }
    }

    #[test]
    fn face_orbit_folds_boolean_cube_under_s3() {
        // Faces of the 3-cube as masks of fixed popcount: root at popcount 0, children add one bit.
        // The tree stops at popcount 3. Under S3 the cube is transitive at each level.
        let fold = fold_faces(0u8, &s3(), |m| {
            let pc = m.count_ones();
            if pc >= 3 {
                return Vec::new();
            }
            (0..3)
                .filter(|b| (m >> b) & 1 == 0)
                .map(|b| m | (1 << b))
                .collect()
        });
        assert_eq!(fold.orbit_size, 1);
        assert_eq!(fold.children.len(), 1);
        assert_eq!(fold.children[0].orbit_size, 3);
        assert_eq!(fold.children[0].children.len(), 1);
        assert_eq!(fold.children[0].children[0].orbit_size, 2);
        assert_eq!(fold.children[0].children[0].children.len(), 1);
        assert_eq!(fold.children[0].children[0].children[0].orbit_size, 1);
        assert_eq!(fold.leaf_count(), 6); // 3 * 2 * 1 vertices of the cube
        assert_eq!(fold.depth(), 4);
    }
}
