import Mathlib.Analysis.Calculus.Deriv.Mul
import Mathlib.Analysis.Calculus.Deriv.Pow
import Mathlib.Analysis.Calculus.Deriv.Add
import Mathlib.Tactic.Ring

namespace Kinetheorix

/-- Local energy balance for a uniform string. Velocity v and strain e satisfy
    ρ v_t = T e_x and e_t = v_x. Derivatives are required only at (x,t). -/
theorem waveBalance (ρ T : ℝ) (v e : ℝ → ℝ → ℝ) (x t vt et vx ex : ℝ)
    (hv : HasDerivAt (v x) vt t) (he : HasDerivAt (e x) et t)
    (hx : HasDerivAt (fun y => v y t) vx x)
    (hs : HasDerivAt (fun y => e y t) ex x)
    (motion : ρ * vt = T * ex) (compat : et = vx) :
    deriv (fun s => ρ * (v x s)^2 / 2 + T * (e x s)^2 / 2) t +
    deriv (fun y => -T * v y t * e y t) x = 0 := by
  rw [((((hv.fun_pow 2).const_mul ρ).div_const 2).fun_add
    (((he.fun_pow 2).const_mul T).div_const 2)).deriv,
    ((hx.const_mul (-T)).fun_mul hs).deriv, compat]
  calc
    _ = v x t * (ρ * vt - T * ex) := by ring
    _ = 0 := by rw [motion, sub_self, mul_zero]

end Kinetheorix
