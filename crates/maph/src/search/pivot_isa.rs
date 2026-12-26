//! The pivot as an extended instruction — the A-extension of the Bell-ISA.
//!
//! Spike 001 named the sequel: the group opcodes are the "ALU move" class, and the
//! pivot — the exact cone swing `lam* . h + u` across a ridge — is the
//! "A-extension". Spike 002 validated it on a cube; spike 003 removed the one bug
//! class it found (an operand picked by arbitrary basis order where the contract
//! demands a geometric choice) by making every operand a type whose only
//! constructor is the certifier. This module is that port at scenario scale: the
//! same mathematics as [`super::adm::pivot_face_integer`], over the same
//! den-tracked integer row core, but as individually certified, individually
//! executable instructions — the face-lattice walk as a program rather than a
//! BFS interpreter's internal step.
//!
//! The operands are not neutral slots. A [`FaceDir`] vanishes on its face and is
//! strictly positive at every vertex outside it — certifying both is what makes
//! the face a facet of the hull. A [`RidgeDir`] vanishes on its ridge and moves
//! the face at the ridge's outside vertex; a `FaceDir` scores exactly zero there
//! (it vanishes on the whole face), so the collinear swing of spike 002's
//! postmortem has no call that produces it — a vector that could serve as `h`
//! cannot certify as `u`. A [`Step`] exists only as the largest contact step,
//! cross-multiplied and exact: the min/max porting postmortem, made structural.
//!
//! Scope, honestly: a facet's one-vertex removals are its ridges exactly when the
//! facet is a simplex (rank equals vertex count — the CHSH template at
//! `(2,2,2,2)` qualifies: eight vertices at rank eight). The wider rungs'
//! facets are not simplices, and their ridges are codimension-one faces of
//! the facet — found either as closed bounded-drop proposals
//! ([`Face::ridge_candidates`], honest at scenario scale but with a measured
//! blind spot the fourth rung's test records) or as the complete set by the
//! flat double description ([`Rows::ridges_of`], the leaf the ADM's recursive
//! descent also lands on). Past the DD's wall — the seed facet at
//! `(2,4,2,4)` passes a million rays at row 196 of 240 — the ADM's
//! group-pruned descent is the tool, which stays this module's sequel: the
//! rep-emitter at `(2,2,4,4)` in bounded instruction count, the enumeration
//! replaced by a listing.

use crate::search::integer_rows::{dot_int, integer_nulls, rref_integer};
pub use crate::search::periodic::{
    circle_points, d1_minus_d3, families, legal_modes, torus_shell_capacity,
};
use crate::search::pivot::ridges_with_retry;

/// A scenario's vertices as certified integer rows: the deterministic behaviours
/// lifted to homogeneous affine coordinates, each scaled to integers once. The
/// full set's rank is checked against its width — `rank == width` is the
/// polytope being full-dimensional in its affine hull, and every rank contract
/// below is stated against it.
pub struct Rows {
    nums: Vec<i128>,
    dens: Vec<i128>,
    count: usize,
    width: usize,
}

impl Rows {
    /// Build the certified rows of a Bell scenario `(settings_a, outcomes_a,
    /// settings_b, outcomes_b)`.
    pub fn of_scenario(
        settings_a: usize,
        outcomes_a: usize,
        settings_b: usize,
        outcomes_b: usize,
    ) -> Result<Self, String> {
        let vertices =
            crate::search::facets::behaviours(settings_a, outcomes_a, settings_b, outcomes_b);
        let (coordinates, affine_dim) = crate::search::facets::affine_coordinates(&vertices);
        let width = affine_dim + 1;
        if coordinates.len() != vertices.len() || coordinates.is_empty() {
            return Err("the affine lift does not cover the vertices".to_string());
        }
        let count = vertices.len();
        let mut nums = vec![0i128; count * width];
        let mut dens = vec![1i128; count];
        for (v, coord) in coordinates.iter().enumerate() {
            // the homogeneous row: the affine coordinates with a trailing one
            let mut row: Vec<crate::Frac> = coord.clone();
            row.push(crate::Frac::one());
            dens[v] =
                crate::search::integer_rows::integer_row(&row, &mut nums[v * width..][..width]);
        }
        // the rank contract: the full set spans its homogeneous width
        let mut work = nums.clone();
        let mut work_dens = dens.clone();
        let mut pivots = vec![0usize; width];
        let rank = rref_integer(&mut work, &mut work_dens, count, width, &mut pivots);
        if rank != width {
            return Err(format!(
                "the vertices are not full-dimensional: rank {rank} over width {width}"
            ));
        }
        Ok(Rows {
            nums,
            dens,
            count,
            width,
        })
    }

    /// How many vertices the scenario has.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The homogeneous coordinate width (the affine dimension plus one).
    pub fn width(&self) -> usize {
        self.width
    }

    /// The homogeneous integer row of vertex `v`, already scaled per row.
    pub fn row(&self, v: usize) -> &[i128] {
        &self.nums[v * self.width..][..self.width]
    }

    /// Every ridge of the face, by the flat double description over the
    /// face's integer rows — the same leaf the ADM's recursive descent lands
    /// on when the group is trivial. Exact and uncapped: no drop bound, the
    /// complete ridge set of the facet, at the cost the double description
    /// pays. The honest scope is scenario-scale facets; past them the DD's
    /// intermediate ray list blows up (the wall at `(2,4,2,4)`: a million
    /// rays at row 196 of 240) and the ADM's group-pruned descent is the
    /// tool.
    pub fn ridges_of(&self, verts: &[usize]) -> Vec<Vec<usize>> {
        let rows: Vec<Vec<i128>> = (0..self.count).map(|v| self.row(v).to_vec()).collect();
        ridges_with_retry(verts, &rows, None, 1).expect("no cap means no attempt is abandoned")
    }

    /// The facet's exposing ray, computed exactly: the one-dimensional
    /// nullspace of the facet's tight rows, signed to be positive at the
    /// first vertex outside the facet (the [`FaceDir`] convention). The
    /// rep-emitter's handoff to the ADM closure — a certified facet, as a
    /// ray.
    pub fn facet_ray(&self, verts: &[usize]) -> Result<(Vec<i128>, i128), String> {
        let (rank, work, _dens, pivots) = self.subset_rank(verts);
        if rank != self.width - 1 {
            return Err(format!(
                "not a facet-sized face: rank {rank} over the required {}",
                self.width - 1
            ));
        }
        let mut null_nums = vec![0i128; self.width * self.width];
        let mut null_dens = vec![1i128; self.width];
        let nulls = integer_nulls(
            &work,
            rank,
            self.width,
            &pivots[..rank],
            &mut null_nums,
            &mut null_dens,
        );
        if nulls != 1 {
            return Err(format!(
                "the face's nullspace is {nulls}-dimensional, not a facet ray"
            ));
        }
        let mut ray = null_nums[..self.width].to_vec();
        let den = null_dens[0];
        // the sign: positive at the first vertex outside the facet
        if let Some(v) = (0..self.count).find(|v| !verts.contains(v)) {
            if dot_int(&ray, self.row(v)) < 0 {
                for e in ray.iter_mut() {
                    *e = e.checked_neg().expect("a ray entry overflowed");
                }
            }
        }
        Ok((ray, den))
    }

    /// The rank of a vertex subset, over a caller-owned scratch row buffer.
    pub fn subset_rank(&self, verts: &[usize]) -> (usize, Vec<i128>, Vec<i128>, Vec<usize>) {
        let mut work = vec![0i128; verts.len() * self.width];
        let mut dens = vec![1i128; verts.len()];
        for (i, &v) in verts.iter().enumerate() {
            work[i * self.width..(i + 1) * self.width].copy_from_slice(self.row(v));
            dens[i] = self.dens[v];
        }
        let mut pivots = vec![0usize; self.width];
        let rank = rref_integer(&mut work, &mut dens, verts.len(), self.width, &mut pivots);
        (rank, work, dens, pivots)
    }

    /// The homogeneous rank of a vertex subset — the ridge and face contracts
    /// stated numerically, for callers that check geometry themselves.
    pub fn rank_of(&self, verts: &[usize]) -> usize {
        self.subset_rank(verts).0
    }
}

/// A face of the scenario's polytope: a vertex subset whose homogeneous rank is
/// one below the full set's. The rank is certified at construction; whether the
/// face is a facet *of the hull* is certified by its exposing direction — see
/// [`FaceDir::certify`], which is the only way to obtain one.
pub struct Face<'p> {
    rows: &'p Rows,
    verts: Vec<usize>,
}

impl<'p> Face<'p> {
    /// Certify a face by rank: nonempty, proper, contained, and of homogeneous
    /// rank `width - 1`. A rank-`(width-1)` subset that is not a facet of the
    /// hull is still constructible here — its direction certification will
    /// refuse it, which is the division of labor: the *type* carries the rank,
    /// the *direction* carries the hull.
    pub fn certify(rows: &'p Rows, verts: Vec<usize>) -> Result<Self, String> {
        if verts.is_empty() {
            return Err("an empty mask is not a face".to_string());
        }
        if verts.len() >= rows.count {
            return Err("the face fills the polytope: not a proper face".to_string());
        }
        for &v in &verts {
            if v >= rows.count {
                return Err(format!("vertex {v} is outside the scenario"));
            }
        }
        for i in 1..verts.len() {
            if verts[..i].contains(&verts[i]) {
                return Err(format!("vertex {} appears twice", verts[i]));
            }
        }
        let (rank, _, _, _) = rows.subset_rank(&verts);
        if rank != rows.width - 1 {
            return Err(format!(
                "not a facet-sized face: rank {rank} over the required {}",
                rows.width - 1
            ));
        }
        Ok(Face { rows, verts })
    }

    /// The face's vertices.
    pub fn verts(&self) -> &[usize] {
        &self.verts
    }

    /// The rows the face lives in.
    pub fn rows(&self) -> &'p Rows {
        self.rows
    }

    /// Candidate ridge vertex sets, by bounded vertex drops: every **closed**
    /// subset of the face with the ridge's rank — each raw drop is extended
    /// with every face vertex lying in its affine span, so a proposal is the
    /// maximal rank-`(width-2)` vertex set it spans, and deduplicated as such.
    /// These are **proposals, not certified faces** — a rank-`(width-2)`
    /// subset can span a hyperplane that cuts the polytope's interior. A
    /// proposal becomes a crossing only when [`execute_pivot`] lands on a
    /// certified hull facet that shares it, and the landing is what certifies
    /// the ridge retroactively: the shared face of two hull facets at the
    /// ridge's rank is a face of both, hence a ridge of the polytope.
    ///
    /// A simplex facet needs `max_drop = 1` and finds every ridge this way.
    /// The wider rungs' template facets are not simplices, and their ridges
    /// drop more vertices — the honest bound is whatever the measurement says,
    /// with the ADM's recursive descent (which gift-wraps the facet as its own
    /// polytope) as the general tool when the drops run past the cap.
    pub fn ridge_candidates(&self, max_drop: usize) -> Vec<Vec<usize>> {
        let rows = self.rows();
        let face = self.verts();
        let mut seen: std::collections::HashSet<Vec<usize>> = std::collections::HashSet::new();
        let mut out: Vec<Vec<usize>> = Vec::new();
        for k in 1..=max_drop.min(face.len().saturating_sub(1)) {
            // each combination of k dropped positions, in index order
            let mut drop: Vec<usize> = (0..k).collect();
            loop {
                let candidate: Vec<usize> = face
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !drop.contains(i))
                    .map(|(_, &v)| v)
                    .collect();
                if rows.rank_of(&candidate) == rows.width - 2 {
                    // close within the face: every face vertex in the
                    // candidate's affine span belongs to the same maximal
                    // rank-`(width-2)` set, and only the closed set can be a
                    // face — every vertex outside it is genuinely off the
                    // hyperplane, which is what the moving direction needs
                    let mut closed = candidate.clone();
                    for &u in face {
                        if !closed.contains(&u) {
                            let mut with = closed.clone();
                            with.push(u);
                            if rows.rank_of(&with) == rows.width - 2 {
                                closed = with;
                            }
                        }
                    }
                    if seen.insert(closed.clone()) {
                        out.push(closed);
                    }
                }
                // seek the next combination; the loop exits on the last one
                let mut next = false;
                for j in (0..k).rev() {
                    if drop[j] < face.len() - (k - j) {
                        drop[j] += 1;
                        for l in j + 1..k {
                            drop[l] = drop[l - 1] + 1;
                        }
                        next = true;
                        break;
                    }
                }
                if !next {
                    break;
                }
            }
        }
        out
    }
}

/// `h`: the face's exposing direction — it vanishes on the face and is strictly
/// positive at every vertex outside it. The only constructor certifies both
/// contracts against the geometry, and the sign is fixed by the geometry (a
/// positive outside dot), never by the caller. A face whose direction cannot be
/// certified is not a facet of the hull, and this is the only place that fact
/// is decided.
pub struct FaceDir {
    nums: Vec<i128>,
    den: i128,
}

impl FaceDir {
    /// Certify the face's exposing direction from its nullspace.
    pub fn certify(face: &Face<'_>) -> Result<Self, String> {
        let rows = face.rows();
        let (rank, work, _dens, pivots) = rows.subset_rank(face.verts());
        debug_assert_eq!(rank, rows.width - 1, "the face type carries the rank");
        let mut null_nums = vec![0i128; rows.width * rows.width];
        let mut null_dens = vec![1i128; rows.width];
        let nulls = integer_nulls(
            &work,
            rank,
            rows.width,
            &pivots[..rank],
            &mut null_nums,
            &mut null_dens,
        );
        // a facet-sized face has a one-dimensional nullspace over its width
        if nulls != 1 {
            return Err(format!(
                "the face's nullspace is {nulls}-dimensional, not a facet's 1"
            ));
        }
        let mut h = null_nums[..rows.width].to_vec();
        let den = null_dens[0];
        // the sign is fixed by the geometry: positive at the first outside vertex
        let v_out = (0..rows.count)
            .find(|v| !face.verts().contains(v))
            .ok_or("no outside vertex: the face fills the polytope")?;
        let at_out = dot_int(&h, rows.row(v_out));
        if at_out == 0 {
            return Err("degenerate: the nullspace vanishes outside too".to_string());
        }
        if at_out < 0 {
            for e in h.iter_mut() {
                *e = e.checked_neg().expect("a pivot vector overflowed");
            }
        }
        // the certification, checked once, here: vanishes on the face, strictly
        // positive at every outside vertex — the second half is what makes the
        // face a facet of the hull
        for &v in face.verts() {
            if dot_int(&h, rows.row(v)) != 0 {
                return Err("certify: does not vanish on the face".to_string());
            }
        }
        for v in 0..rows.count {
            if !face.verts().contains(&v) && dot_int(&h, rows.row(v)) <= 0 {
                return Err("certify: not positive outside — the face is not a facet".to_string());
            }
        }
        Ok(FaceDir { nums: h, den })
    }

    fn coords(&self) -> &[i128] {
        &self.nums
    }

    fn den(&self) -> i128 {
        self.den
    }
}

/// A ridge candidate: a proper sub-face of a face, containment certified once
/// at the boundary. Whether it is a ridge at all — a codimension-one face of the
/// facet — is certified by its direction; see [`RidgeDir::certify`].
pub struct Ridge<'f, 'p> {
    face: &'f Face<'p>,
    verts: Vec<usize>,
}

impl<'f, 'p> Ridge<'f, 'p> {
    /// A sub-mask of the face: nonempty, contained, proper.
    pub fn of(face: &'f Face<'p>, verts: Vec<usize>) -> Result<Self, String> {
        if verts.is_empty() {
            return Err("an empty ridge".to_string());
        }
        for &v in &verts {
            if !face.verts().contains(&v) {
                return Err("the ridge is not inside the face".to_string());
            }
        }
        if verts.len() == face.verts().len() {
            return Err("the ridge fills the face".to_string());
        }
        for i in 1..verts.len() {
            if verts[..i].contains(&verts[i]) {
                return Err(format!("vertex {} appears twice", verts[i]));
            }
        }
        Ok(Ridge { face, verts })
    }

    /// The ridge's vertices.
    pub fn verts(&self) -> &[usize] {
        &self.verts
    }

    /// The face the ridge lives in.
    pub fn face(&self) -> &Face<'p> {
        self.face
    }
}

/// `u`: the direction that moves the face along the ridge — it vanishes on the
/// ridge and is strictly nonzero at the face vertex outside the ridge. The
/// constructor takes the ridge's nullspace and picks the maximally-moving
/// vector, because spike 002's postmortem is a law here: `u` must move the face,
/// and a vector that could serve as `h` scores exactly zero at that vertex (it
/// vanishes on the whole face), so the collinear swing is unrepresentable — no
/// call produces it.
pub struct RidgeDir {
    nums: Vec<i128>,
    den: i128,
}

impl RidgeDir {
    /// Certify the ridge's moving direction.
    pub fn certify(ridge: &Ridge<'_, '_>) -> Result<Self, String> {
        let face = ridge.face();
        let rows = face.rows();
        // the face vertex outside the ridge: the vertex u must move
        let v_c = face
            .verts()
            .iter()
            .copied()
            .find(|v| !ridge.verts().contains(v))
            .ok_or("the ridge fills the face")?;
        let (rank, work, _dens, pivots) = rows.subset_rank(ridge.verts());
        // the ridge is a codimension-one face of the facet: rank two below the
        // polytope, one below the facet
        if rank != rows.width - 2 {
            return Err(format!(
                "not a ridge of the facet: rank {rank} over the required {}",
                rows.width - 2
            ));
        }
        let mut null_nums = vec![0i128; rows.width * rows.width];
        let mut null_dens = vec![1i128; rows.width];
        let nulls = integer_nulls(
            &work,
            rank,
            rows.width,
            &pivots[..rank],
            &mut null_nums,
            &mut null_dens,
        );
        // pick the vector that moves the face hardest; reject an all-zero fold
        let mut best: Option<(Vec<i128>, i128)> = None;
        let mut best_abs = 0i128;
        for idx in 0..nulls {
            let base = idx * rows.width;
            let moved = dot_int(&null_nums[base..base + rows.width], rows.row(v_c));
            if moved.abs() > best_abs {
                best_abs = moved.abs();
                best = Some((null_nums[base..base + rows.width].to_vec(), null_dens[idx]));
            }
        }
        let (mut u, den) = best.ok_or("the ridge's nullspace does not move the face")?;
        if dot_int(&u, rows.row(v_c)) < 0 {
            for e in u.iter_mut() {
                *e = e.checked_neg().expect("a pivot vector overflowed");
            }
        }
        // the certification, checked once, here
        for &v in ridge.verts() {
            if dot_int(&u, rows.row(v)) != 0 {
                return Err("certify: does not vanish on the ridge".to_string());
            }
        }
        if dot_int(&u, rows.row(v_c)) == 0 {
            return Err("certify: does not move the face".to_string());
        }
        Ok(RidgeDir { nums: u, den })
    }

    fn coords(&self) -> &[i128] {
        &self.nums
    }

    fn den(&self) -> i128 {
        self.den
    }
}

/// `lam*`: the contact step, as an unreduced exact rational pair. The only
/// constructor is the largest-step fold over the outside vertices, compared by
/// cross-multiplication — a minimized or otherwise-miscalculated step cannot be
/// handed to the swing, because there is no other way to make one. The
/// fraction-core min/max postmortem, made structural.
pub struct Step {
    num: i128,
    den: i128,
}

impl Step {
    /// The LARGEST contact step `-(u.p / h.p)` over the vertices outside the
    /// face. The sign of a rational dot is the sign of its integer numerator
    /// because every denominator is positive, so the fold spends no gcd at all.
    pub fn largest_between(h: &FaceDir, u: &RidgeDir, face: &Face<'_>) -> Result<Self, String> {
        let rows = face.rows();
        let mut best: Option<(i128, i128)> = None;
        for v in 0..rows.count {
            if face.verts().contains(&v) {
                continue;
            }
            let d_v = dot_int(h.coords(), rows.row(v));
            if d_v <= 0 {
                return Err("h is not positive outside: certification broken".to_string());
            }
            let e_v = dot_int(u.coords(), rows.row(v));
            let num = e_v
                .checked_mul(h.den())
                .and_then(|x| x.checked_neg())
                .expect("a pivot step overflowed");
            let den = u.den().checked_mul(d_v).expect("a pivot step overflowed");
            best = Some(match best {
                None => (num, den),
                Some((best_num, best_den)) => {
                    let left = num.checked_mul(best_den).expect("a pivot step overflowed");
                    let right = best_num.checked_mul(den).expect("a pivot step overflowed");
                    if left > right {
                        (num, den)
                    } else {
                        (best_num, best_den)
                    }
                }
            });
        }
        let (num, den) = best.ok_or("no outside vertices: the face fills the polytope")?;
        if den == 0 {
            return Err("degenerate step".to_string());
        }
        Ok(Step { num, den })
    }

    /// The step as an unreduced `(numerator, denominator)` pair.
    pub fn as_pair(&self) -> (i128, i128) {
        (self.num, self.den)
    }
}

/// The certificate of one executed pivot: the certified operands, and the
/// landing — itself a certified face.
pub struct PivotTrace<'p> {
    /// The face's exposing direction.
    pub h: FaceDir,
    /// The ridge's moving direction.
    pub u: RidgeDir,
    /// The largest contact step.
    pub step: Step,
    /// The neighbour the swing lands on: rank-certified, and its own direction
    /// certification will succeed — the landing is a facet of the hull.
    pub neighbour: Face<'p>,
}

/// Execute the extended instruction `PIVOT <face> <ridge>`: certify the face's
/// direction, the ridge's direction, and the contact step, then swing
/// `lam* . h + u` and certify the landing. Given certified operands the swing
/// cannot degenerate — `h` and `u` are linearly independent by construction
/// (`u` moves the face where `h` vanishes), and the common positive denominator
/// of the swing never changes a zero. Every step is certified: the instruction
/// has no unchecked state.
pub fn execute_pivot<'p>(face: &Face<'p>, ridge: &Ridge<'_, 'p>) -> Result<PivotTrace<'p>, String> {
    let rows = face.rows();
    let h = FaceDir::certify(face)?;
    let u = RidgeDir::certify(ridge)?;
    let step = Step::largest_between(&h, &u, face)?;
    // the swing: `lam* . h + u` over the common positive denominator, exact
    let mut swung = vec![0i128; rows.width];
    for j in 0..rows.width {
        let left = step
            .num
            .checked_mul(h.coords()[j])
            .and_then(|x| x.checked_mul(u.den()))
            .expect("a pivot direction overflowed");
        let right = step
            .den
            .checked_mul(h.den())
            .and_then(|x| x.checked_mul(u.coords()[j]))
            .expect("a pivot direction overflowed");
        swung[j] = left
            .checked_add(right)
            .expect("a pivot direction overflowed");
    }
    // the neighbour is everything the swung functional vanishes on
    let mut verts: Vec<usize> = Vec::new();
    for v in 0..rows.count {
        if dot_int(&swung, rows.row(v)) == 0 {
            verts.push(v);
        }
    }
    if verts.is_empty() || verts.len() == rows.count {
        return Err("the swing degenerated".to_string());
    }
    // the receipt: the ridge survives into the neighbour — the swing vanishes on
    // it by construction — and the landing is certified by the same rules as
    // the seed: rank first, then its own exposing direction, so an interior
    // cut's zero-set is refused here rather than passed off as a facet
    for &v in ridge.verts() {
        if !verts.contains(&v) {
            return Err("the ridge did not survive the swing".to_string());
        }
    }
    let neighbour = Face::certify(rows, verts)?;
    FaceDir::certify(&neighbour)?;
    Ok(PivotTrace {
        h,
        u,
        step,
        neighbour,
    })
}
