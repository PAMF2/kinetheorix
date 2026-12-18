import Mathlib.Analysis.Calculus.MeanValue
import Mathlib.Analysis.Calculus.Deriv.Mul
import Mathlib.Tactic.Ring

namespace Kinetheorix

/-- Infinitesimal Noether theorem along a trajectory, allowing a boundary term.
p is canonical momentum, force is the position partial of L, and xi is the
generator evaluated along the trajectory. The first variation is a total
derivative. No existence or regularity of solutions is presumed implicitly. -/
theorem noether {ι : Type} [Fintype ι]
    (p force xi dxi : ι → ℝ → ℝ) (boundary flux : ℝ → ℝ)
    (euler : ∀ i t, HasDerivAt (p i) (force i t) t)
    (variation : ∀ i t, HasDerivAt (xi i) (dxi i t) t)
    (gauge : ∀ t, HasDerivAt boundary (flux t) t)
    (symmetry : ∀ t, ∑ i, (force i t * xi i t + p i t * dxi i t) = flux t)
    (a b : ℝ) :
    (∑ i, p i a * xi i a) - boundary a = (∑ i, p i b * xi i b) - boundary b := by
  let charge := fun t => (∑ i, p i t * xi i t) - boundary t
  have hz (t : ℝ) : HasDerivAt charge 0 t := by
    have hd : HasDerivAt (fun s => ∑ i, p i s * xi i s)
        (∑ i, (force i t * xi i t + p i t * dxi i t)) t :=
      HasDerivAt.fun_sum (A := fun i s => p i s * xi i s)
        (A' := fun i => force i t * xi i t + p i t * dxi i t)
        (fun i _ => (euler i t).mul (variation i t))
    rw [symmetry t] at hd
    simpa only [charge, sub_self] using hd.sub (gauge t)
  exact is_const_of_deriv_eq_zero (fun t => (hz t).differentiableAt)
    (fun t => (hz t).deriv) a b

/-- Time translation: the autonomous chain rule and Euler-Lagrange give
constant Legendre energy. No division by a mass or Hessian is needed. -/
theorem autonomousEnergy {ι : Type} [Fintype ι]
    (p force v acc : ι → ℝ → ℝ) (L : ℝ → ℝ)
    (euler : ∀ i t, HasDerivAt (p i) (force i t) t)
    (motion : ∀ i t, HasDerivAt (v i) (acc i t) t)
    (chain : ∀ t, HasDerivAt L (∑ i, (force i t * v i t + p i t * acc i t)) t)
    (a b : ℝ) :
    (∑ i, p i a * v i a) - L a = (∑ i, p i b * v i b) - L b :=
  noether p force v acc L _ euler motion chain (fun _ => rfl) a b

end Kinetheorix
