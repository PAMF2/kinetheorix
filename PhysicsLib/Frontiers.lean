import Mathlib.Analysis.Calculus.ContDiff.Basic
import Mathlib.Analysis.Calculus.Deriv.Mul
import Mathlib.Tactic.Linarith

/-! Research targets are definitions. Only auxiliary theorems are proved. -/
namespace Kinetheorix.Frontiers
open scoped ContDiff

abbrev Space := Fin 3 → ℝ
abbrev Velocity := Space → ℝ → Space

def periodic {α : Type} (f : Space → α) : Prop :=
  ∀ x (k : Fin 3 → ℤ), f (fun i => x i + k i) = f x

noncomputable def dx (f : Space → ℝ) (x : Space) (j : Fin 3) : ℝ :=
  deriv (fun r => f (Function.update x j r)) (x j)

def incompressible (u : Space → Space) : Prop :=
  ∀ x, ∑ i, dx (fun y => u y i) x i = 0

def smoothForward (f : Space → ℝ → ℝ) : Prop :=
  ContDiffOn ℝ ∞ (fun z : Space × ℝ => f z.1 z.2) {z | 0 ≤ z.2}

def flow (ν : ℝ) (initial : Space → Space) (u : Velocity) (p : Space → ℝ → ℝ) : Prop :=
  (∀ i, smoothForward (fun x t => u x t i)) ∧ smoothForward p ∧
  (∀ x, u x 0 = initial x) ∧
  ∀ t : ℝ, 0 ≤ t →
    periodic (fun x => u x t) ∧ incompressible (fun x => u x t) ∧
    ∀ x i, derivWithin (fun s => u x s i) (Set.Ici 0) t +
      (∑ j, u x t j * dx (fun y => u y t i) x j) =
      ν * (∑ j, dx (fun y => dx (fun z => u z t i) y j) x j) -
        dx (fun y => p y t) x i

/-- Unforced periodic global existence, with one-sided time derivatives at zero. -/
def unforcedGlobal : Prop :=
  ∀ ν : ℝ, 0 < ν → ∀ initial : Space → Space,
    ContDiff ℝ ∞ initial → periodic initial → incompressible initial →
    ∃ u p, flow ν initial u p

/-- Spectral criterion only. A Yang-Mills application must supply the actual spectrum. -/
def gap (spectrum : Set ℝ) : Prop :=
  ∃ δ : ℝ, 0 < δ ∧ ∀ E ∈ spectrum, 0 < E → δ ≤ E

theorem gap_iff (S : Set ℝ) :
    gap S ↔ ∃ δ : ℝ, 0 < δ ∧ Disjoint S (Set.Ioo 0 δ) := by
  constructor
  · rintro ⟨δ, hδ, h⟩
    exact ⟨δ, hδ, Set.disjoint_left.mpr fun {_} hE hi => (not_lt_of_ge (h _ hE hi.1)) hi.2⟩
  · rintro ⟨δ, hδ, h⟩
    exact ⟨δ, hδ, fun _ hE hp => le_of_not_gt fun hl =>
      Set.disjoint_left.mp h hE ⟨hp, hl⟩⟩

theorem no_gap_of_soft_modes (S : Set ℝ)
    (h : ∀ ε : ℝ, 0 < ε → ∃ E ∈ S, 0 < E ∧ E < ε) : ¬ gap S := by
  rintro ⟨δ, hd, bound⟩
  obtain ⟨E, hE, hp, hl⟩ := h δ hd
  exact (not_lt_of_ge (bound E hE hp)) hl

/-- A constant velocity and zero pressure solve the flow equations. -/
theorem constantFlow (ν : ℝ) (c : Space) :
    flow ν (fun _ => c) (fun _ _ => c) (fun _ _ => 0) := by
  refine ⟨fun _ => contDiffOn_const, contDiffOn_const, fun _ => rfl, ?_⟩
  intro t _
  refine ⟨fun _ _ => rfl, ?_, ?_⟩
  · intro x
    simp [dx]
  · intro x i
    simp [dx]

namespace SpinTwo
abbrev Config (n : ℕ) := Fin n → Fin 5
abbrev State (n : ℕ) := Config n → ℝ

/-- The local level k represents magnetic quantum number k − 2.
    Evaluate the raising/lowering contribution by reading the neighboring configuration. -/
noncomputable def exchange {n : ℕ} (ψ : State n) (a : Config n) (i j : Fin n) : ℝ :=
  if hi : (a i).val < 4 then
    if hj : 0 < (a j).val then
      let k : ℝ := (a i).val
      let l : ℝ := (a j).val
      Real.sqrt ((4-k)*(k+1)*l*(5-l)) *
        ψ (Function.update (Function.update a i ⟨(a i).val+1, by omega⟩)
          j ⟨(a j).val-1, by omega⟩) / 2
    else 0
  else 0

/-- Periodic nearest-neighbor antiferromagnet in units J = 1, used for n ≥ 4. -/
noncomputable def H {n : ℕ} (ψ : State n) (a : Config n) : ℝ :=
  ∑ i : Fin n, let j : Fin n := ⟨(i.val+1) % n, Nat.mod_lt _ (Nat.zero_lt_of_lt i.isLt)⟩
               ((a i).val - 2 : ℝ) * ((a j).val - 2 : ℝ) * ψ a +
                 exchange ψ a i j + exchange ψ a j i

def level (n : ℕ) (E : ℝ) : Prop :=
  ∃ ψ : State n, ψ ≠ 0 ∧ ∀ a, H ψ a = E * ψ a

/-- Uniform separation above the ground eigenspace along large even rings. -/
def uniformGap : Prop :=
  ∃ δ : ℝ, 0 < δ ∧ ∃ N : ℕ, 4 ≤ N ∧ ∀ n ≥ N, Even n →
    ∃ E₀ : ℝ, level n E₀ ∧ ∀ E, level n E → E = E₀ ∨ E₀ + δ ≤ E

end SpinTwo

end Kinetheorix.Frontiers
