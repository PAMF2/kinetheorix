import PhysLean.Units.Dimension
import Mathlib.Tactic.Ring

namespace Kinetheorix
/-- SI exponents in the order kg, m, s, A, K, mol, cd. PhysLean's charge
basis replaces current. Keep the two additional SI axes explicitly. -/
abbrev SI := ℚ × ℚ × ℚ × ℚ × ℚ × ℚ × ℚ

def toPhys : SI → Dimension × ℚ × ℚ
  | (m,l,t,i,k,n,j) => (⟨l,t-i,m,i,k⟩,n,j)

def fromPhys : Dimension × ℚ × ℚ → SI
  | (d,n,j) => (d.mass,d.length,d.time+d.charge,d.charge,d.temperature,n,j)

theorem siRoundtrip (x : SI) : fromPhys (toPhys x) = x := by
  rcases x with ⟨m,l,t,i,k,n,j⟩
  simp [toPhys, fromPhys]

theorem chargeDimension :
    (toPhys (0,0,1,1,0,0,0)).1 = Dimension.C𝓭 := by
  simp [toPhys, Dimension.C𝓭]
end Kinetheorix
