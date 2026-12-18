//! Generate a specialization of Kinetheorix.noether for an explicit point symmetry.
use crate::{
    ast::{Expr, Mode},
    dynamics::Model,
};

pub struct Component {
    pub momentum: Expr,
    pub force: Expr,
    pub generator: Expr,
    pub rate: Expr,
}

pub fn specialize(m: &Model, params: &str, components: &[Component]) -> String {
    let size = components.len();
    let value = m.invariant.code(Mode::Real);
    let mut out = format!(
        "import Mathlib.Tactic.FinCases
import Mathlib.Analysis.Calculus.Deriv.Pow
import Mathlib.Algebra.BigOperators.Fin
import Mathlib.Data.Fin.VecNotation
import PhysicsLib.Noether

theorem conserved{params}
    (a b : Real) :
    (fun t : Real => {value}) a = (fun t : Real => {value}) b := by
"
    );
    for (i, name) in ["mom", "force", "xi", "dxi"].iter().enumerate() {
        let fields = components
            .iter()
            .map(|part| {
                let item = [&part.momentum, &part.force, &part.generator, &part.rate][i];
                format!("(fun t : Real => {})", item.code(Mode::Real))
            })
            .collect::<Vec<_>>()
            .join(", ");
        out.push_str(&format!(
            "  let {name} : Fin {size} -> Real -> Real := ![{fields}]\n"
        ));
    }
    for (name, field, slope) in [("euler", "mom", "force"), ("variation", "xi", "dxi")] {
        out.push_str(&format!("  have {name} : forall i t, HasDerivAt ({field} i) ({slope} i t) t := by\n    intro i t\n    fin_cases i\n"));
        for part in components {
            let item = if field == "mom" {
                &part.momentum
            } else {
                &part.generator
            };
            out.push_str(&format!("    · dsimp [{field}, {slope}]\n      convert {} using 1\n      all_goals first | ring1 | (simp [Pi.mul_apply, Pi.add_apply, Pi.sub_apply]; ring)\n",item.proof(&m.rates)))
        }
    }
    out.push_str(
        "  have symmetry : forall t, (∑ i, (force i t * xi i t + mom i t * dxi i t)) = 0 := by
    intro t
    simp [Fin.sum_univ_succ, force, xi, mom, dxi] <;> ring
  have result := Kinetheorix.noether mom force xi dxi (fun _ => 0) (fun _ => 0)
    euler variation (fun t => hasDerivAt_const t (0 : Real)) symmetry a b
  convert result using 1 <;> simp [Fin.sum_univ_succ, mom, xi] <;> ring

#print axioms conserved
",
    );
    out
}
