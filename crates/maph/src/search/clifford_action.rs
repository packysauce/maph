//! Bridge between finite group actions and the Clifford algebra library.
//!
//! This is the only place that knows both worlds: it implements
//! [`GroupAction`](super::face_orbit::GroupAction) for Clifford elements by conjugation, and
//! adapts [`fold_faces`](super::face_orbit::fold_faces) to blades/faces. `search::group` and
//! `structure::clifford` do not import each other.

use super::face_orbit::{FaceOrbit, GroupAction, fold_faces};
use crate::structure::clifford::Pga;

/// A finite group of invertible Clifford elements acting by conjugation
/// `x ↦ g x g~` on blades/subspaces.
#[derive(Clone)]
pub struct CliffordConjugation {
    pub elements: Vec<Pga>,
}

impl GroupAction<Pga> for CliffordConjugation {
    type Elem = Pga;

    fn elements(&self) -> &[Self::Elem] {
        &self.elements
    }

    fn act(&self, g: &Self::Elem, item: &Pga) -> Pga {
        g.mul(item).mul(&g.reverse())
    }

    fn stabilizer(&self, item: &Pga) -> Self {
        Self {
            elements: self
                .elements
                .iter()
                .copied()
                .filter(|g| self.act(g, item).same(item))
                .collect(),
        }
    }
}

/// Fold a Clifford face tree by the conjugation action. The caller supplies the face's
/// children (e.g. wedge/meet with the next hyperplane); the library only handles incidence.
pub fn fold_clifford_faces(
    root: Pga,
    group: &CliffordConjugation,
    children: impl Fn(&Pga) -> Vec<Pga>,
) -> FaceOrbit<Pga> {
    fold_faces(root, group, children)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structure::clifford::{Pga, plane};

    #[test]
    fn scalar_group_fixes_a_plane() {
        let group = CliffordConjugation {
            elements: vec![Pga::scalar(1), Pga::scalar(-1)],
        };
        let face = plane(1, 0, 0, -1);
        let folded = fold_clifford_faces(face, &group, |_| Vec::new());
        assert_eq!(folded.orbit_size, 1);
        assert!(group.act(&Pga::scalar(1), &face).same(&face));
    }
}
