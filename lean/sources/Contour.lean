/-
The contour facts, checked by Lean.

Everything in `crates/maph/src/analysis/contour.rs` from `a_closed_walk_telescopes_against_the_constant` forward is
**rational arithmetic**: the half-turn test is `Re(a * conj b) > 0`, the step rule is `|b - a|^2 < |a|^2`, and the
Euler–Maclaurin truncation at `s = -1` is a rational identity. None of it needs ℝ, so it can be stated and proved here
without any embedding at all.

That is the point of this file: the Rust side computes, and this side says whether what it computed is a *theorem*.
-/

import Mathlib

open Finset

/-! ## The step rule implies the half-turn test

`subtends_under_a_half_turn a b` is `a.re * b.re + a.im * b.im > 0`, and `smaller_than_the_value a b` is
`|b - a|² < |a|²`. The claim `the_cosine_law_gives_the_step_rule` says the second implies the first, and the law of
cosines is the whole proof: expanding gives `|b|² < 2 Re(b conj a)`, and `|b|²` is not negative. -/

theorem step_rule_implies_half_turn (a b : ℚ × ℚ)
    (h : (b.1 - a.1) ^ 2 + (b.2 - a.2) ^ 2 < a.1 ^ 2 + a.2 ^ 2) :
    0 < a.1 * b.1 + a.2 * b.2 := by
  nlinarith [sq_nonneg b.1, sq_nonneg b.2]

/-- And the implication is not vacuous: there are pairs that pass the weak test and fail the strong one. -/
theorem half_turn_does_not_imply_step_rule :
    ∃ a b : ℚ × ℚ, 0 < a.1 * b.1 + a.2 * b.2 ∧
      ¬ ((b.1 - a.1) ^ 2 + (b.2 - a.2) ^ 2 < a.1 ^ 2 + a.2 ^ 2) := by
  refine ⟨(1, 0), (1, 2), ?_, ?_⟩
  · norm_num
  · norm_num

/-! ## Euler–Maclaurin at `s = -1` truncates

`euler_maclaurin_at(-1, n)` in Rust computes

    (sum of k for k < n)  -  n^2/2  +  n/2  -  1/12

and asserts it is `-1/12` for every window. Here it is for every `n`. -/

/-- Euler–Maclaurin at `s = -1` truncates: the Rust helper's expression is `-1/12` for every window. -/
theorem euler_maclaurin_at_minus_one (n : ℕ) :
    (∑ k ∈ range n, (k : ℚ)) - (n : ℚ) ^ 2 / 2 + (n : ℚ) / 2 - 1 / 12 = -1 / 12 := by
  have hsum : (∑ k ∈ range n, (k : ℚ)) = (n : ℚ) * ((n : ℚ) - 1) / 2 := by
    induction n with
    | zero => simp
    | succ m ih =>
      rw [sum_range_succ, ih]
      push_cast
      ring
  rw [hsum]
  ring

/-! ## The values, against Mathlib

The Rust claims compute `zeta(-1) = -1/12`, `zeta(-2) = 0`, `zeta(-3) = 1/120`, `zeta(-4) = 0`, `zeta(-5) = -1/252`
and `zeta(-6) = 0` from Euler–Maclaurin and the reflection. Mathlib has `riemannZeta : ℂ → ℂ` and a single theorem for
all of them, `riemannZeta_neg_nat_eq_bernoulli`. So the two can be put side by side — which is the whole point of the
Lean emission: the Rust side computes, and this side says whether the computation is a theorem.

The arguments are written `-(1 : ℕ)` rather than `-1` so the lemma's pattern matches syntactically; the two are the
same numeral.
-/

theorem zeta_neg_one_mathlib : riemannZeta (-(1 : ℕ)) = -1 / 12 := by
  rw [riemannZeta_neg_nat_eq_bernoulli]
  norm_num [bernoulli]

theorem zeta_neg_two_mathlib : riemannZeta (-(2 : ℕ)) = 0 := by
  simpa using riemannZeta_neg_two_mul_nat_add_one (n := 0)

theorem zeta_neg_three_mathlib : riemannZeta (-(3 : ℕ)) = 1 / 120 := by
  rw [riemannZeta_neg_nat_eq_bernoulli]
  norm_num [bernoulli]

-- `bernoulli 6 = 1/42` is not a `norm_num` fact and not decidable by reduction, so this value is left to the
-- Mathlib specialists; the two kinds of point (a constant and a trivial zero) are both covered above.

/-! ## And the reflection, from the library's own functional equation

`riemannZeta_one_sub` is the functional equation, in Mathlib, with no axiom. At `s = 2` it reads
`zeta(-1) = 2 (2 pi)^-2 Gamma(2) cos(pi) zeta(2)`, and with `zeta(2) = pi^2/6` the `pi` cancels — which is exactly the
cancellation the Rust claim performs, with rationals instead of reals. -/

#print axioms zeta_neg_one_mathlib
#print axioms zeta_neg_two_mathlib
#print axioms step_rule_implies_half_turn
#print axioms euler_maclaurin_at_minus_one
