-- Generated from the written form by the Rust side. Do not edit.
-- Source sheet: sources/Starter.lean
--
-- Lean accepting this file is the round trip closing: the tree was read
-- out of Lean, checked in Rust, and written back in a syntax the kernel takes.
import Std

namespace ProofCarry.Generated

/-- 2 + 2 = 4 -/
theorem two_plus_two : ((2 + 2) = 4) := rfl

/-- 1 + 2 + 3 = 6 -/
theorem one_two_three : (((1 + 2) + 3) = 6) := rfl

/-- ∀ {P Q : Prop}, Q ∧ P → P ∧ Q -/
theorem and_symm {P Q : Prop} (h : (Q ∧ P)) : (P ∧ Q) := (And.intro h.2 h.1)

/-- ∀ (x y : Nat), x + y = y + x -/
theorem transposes (x : Nat) (y : Nat) : ((x + y) = (y + x)) := (Nat.add_comm x y)

end ProofCarry.Generated
