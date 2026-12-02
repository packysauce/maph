import Std

/-!
The claims we want receipts for.

Nothing here is clever. The point is that the Rust compiler, not Lean, ends up
holding the proof.
-/

namespace Claim

/-- The dumb one: both sides already compute to the same number. -/
theorem two_plus_two : 2 + 2 = 4 := rfl

/-- Swapping the two halves of a pair. -/
theorem and_symm {P Q : Prop} (h : Q ∧ P) : P ∧ Q := ⟨h.2, h.1⟩

/-- The one that is not finished: the climb from zero has not been written. -/
theorem add_comm (a b : Nat) : a + b = b + a := by
  sorry

end Claim
