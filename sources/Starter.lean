import Std

/-!
The claims we want receipts for.

Nothing here is clever. The point is that the Rust compiler, not Lean, ends up
holding the proof.
-/

namespace Claim

/-- The smallest thing there is. -/
theorem two_plus_two : 2 + 2 = 4 := rfl

/-- Not flat: the node is a sum of a sum. -/
theorem one_two_three : (1 + 2) + 3 = 6 := rfl

/-- Swapping the two halves of a pair. -/
theorem and_symm {P Q : Prop} (h : Q ∧ P) : P ∧ Q := ⟨h.2, h.1⟩

/-- About every number, which is more than one receipt can hold. -/
theorem transposes (x y : Nat) : x + y = y + x := Nat.add_comm x y

/-- Not finished, so nothing is carried for it. -/
theorem four_plus_four : 4 + 4 = 8 := by
  sorry

end Claim
