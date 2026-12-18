import Mathlib.Analysis.Calculus.MeanValue
import Mathlib.Tactic.Linarith

namespace Kinetheorix
/-- Rank-two components in an orthonormal frame. -/
abbrev Tensor2 (n : ℕ) := Fin n → Fin n → ℝ

def contract {n : ℕ} (A B : Tensor2 n) : ℝ :=
  ∑ i, ∑ j, A i j * B i j

/-- A symmetric stress has zero contraction with a skew rotation rate. -/
theorem symmetricSkew {n : ℕ} (A B : Tensor2 n)
    (ha : ∀ i j, A i j = A j i) (hb : ∀ i j, B i j = -B j i) :
    contract A B = 0 := by
  have h : contract A B = -contract A B := by
    unfold contract
    conv_lhs => rw [Finset.sum_comm]
    rw [← Finset.sum_neg_distrib]
    apply Finset.sum_congr rfl
    intro i _
    rw [← Finset.sum_neg_distrib]
    apply Finset.sum_congr rfl
    intro j _
    rw [ha j i, hb j i, mul_neg]
  linarith
end Kinetheorix
