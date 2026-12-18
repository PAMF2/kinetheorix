//! Emit a real-valued conservation theorem from first-order equations.
use crate::{
    Symbols,
    ast::{self, Expr, Mode},
    format_dim, symbols, valid_name,
};
use std::collections::HashMap;

pub struct Model {
    pub vars: Symbols,
    pub inputs: Vec<String>,
    pub equations: Vec<(String, Expr)>,
    pub invariant: Expr,
    params: String,
    pub derivation: String,
    pub observed: bool,
    pub(crate) rates: HashMap<String, String>,
}

pub fn translate(source: &str) -> Result<String, String> {
    parse(source)?.lean()
}

pub fn parse(source: &str) -> Result<Model, String> {
    let normalized;
    let source = source.trim_start_matches('\u{feff}');
    let source = if source
        .lines()
        .any(|l| l.split_whitespace().next() == Some("vector2"))
    {
        normalized = crate::vectors::lower(source)?;
        &normalized
    } else {
        source
    };
    let mut lagrangian = None;
    let mut inputs = Vec::new();
    let mut equations = Vec::new();
    let units = symbols("1");
    let mut vars = units.clone();
    let mut states = HashMap::new();
    let mut rates = HashMap::new();
    let mut params = String::new();
    let mut goal = None;
    let mut observed = false;
    for (i, line) in source.lines().enumerate() {
        let words = crate::ast::lex(line);
        if words.is_empty() {
            continue;
        }
        let err = |s: String| format!("line {}: {s}", i + 1);
        if goal.is_some() {
            return Err(err("the measurement or claim must be last".into()));
        }
        match words.as_slice() {
            [kind @ ("state" | "symbol"), name, "=", rhs @ ..] if valid_name(name, &vars) => {
                let dim = ast::parse(rhs, &units, Mode::Unit).map_err(err)?.dim;
                inputs.push(name.to_string());
                let id = format!("x{i}");
                let code = if *kind == "state" {
                    states.insert(name.to_string(), id.clone());
                    params.push_str(&format!("\n    ({id} : Real -> Real)"));
                    format!("({id} t)")
                } else {
                    params.push_str(&format!("\n    ({id} : Real)"));
                    id
                };
                vars.insert(name.to_string(), (dim, code));
            }
            ["rate", name, "=", rhs @ ..] => {
                let id = states
                    .get(*name)
                    .ok_or_else(|| err("rate requires a declared state".into()))?;
                let mut expected = vars[*name].0;
                expected[2] = expected[2].checked_sub(1).ok_or("dimension overflow")?;
                let tree = ast::parse(rhs, &vars, Mode::Real).map_err(err)?;
                let dim = tree.dim;
                let code = tree.code(Mode::Real);
                equations.push((name.to_string(), tree));
                if dim != expected {
                    return Err(err(format!(
                        "rate of {name} requires {}, got {}",
                        format_dim(expected),
                        format_dim(dim)
                    )));
                }
                let h = format!("h{i}");
                if rates.insert(name.to_string(), h.clone()).is_some() {
                    return Err(err("duplicate rate".into()));
                }
                params.push_str(&format!(
                    "\n    ({h} : forall t : Real, HasDerivAt {id} {code} t)"
                ));
            }
            ["observe", ..] | ["conserve", ..] | ["lagrangian", ..] => {
                let rhs = match words.as_slice() {
                    ["conserve", rhs @ ..] => rhs,
                    ["observe", rhs @ ..] => {
                        observed = true;
                        rhs
                    }
                    ["lagrangian", q, v, "=", rhs @ ..] => {
                        lagrangian = Some((*q, *v));
                        rhs
                    }
                    _ => return Err(err("expected lagrangian POSITION VELOCITY = EXPR".into())),
                };
                if states.is_empty() || states.len() != rates.len() {
                    return Err(err("provide one rate per state".into()));
                }
                if !rhs.iter().any(|s| states.contains_key(*s)) {
                    return Err(err("expected a state-dependent quantity".into()));
                }
                goal = Some(ast::parse(rhs, &vars, Mode::Real).map_err(err)?);
            }
            _ => return Err(err("expected symbol, state, rate or conserve".into())),
        }
    }
    let invariant = goal.ok_or("expected observe, conserve or lagrangian")?;
    let mut model = Model {
        derivation: String::new(),
        observed,
        vars,
        inputs,
        equations,
        invariant,
        params,
        rates,
    };
    if let Some((q, v)) = lagrangian {
        let (p, e) = crate::algebra::energy(&model, q, v)?;
        model.derivation = format!("p = {p}\nEuler-Lagrange residual = 0\nE = {e}\n");
        model.invariant = ast::parse(&ast::lex(&e), &model.vars, Mode::Real)?;
        if model.invariant.dim != [1, 2, -2, 0, 0, 0, 0] {
            return Err("degenerate energy expression".into());
        }
    }
    Ok(model)
}
impl Model {
    pub fn lean(&self) -> Result<String, String> {
        if self.observed {
            return Err("observe is a measurement, not a proof claim".into());
        }
        let params = &self.params;
        let value = self.invariant.code(Mode::Real);
        let proof = self.invariant.proof(&self.rates);
        let pow = if value.contains(" ^ ") {
            "import Mathlib.Analysis.Calculus.Deriv.Pow"
        } else {
            ""
        };
        Ok(format!(
            "import Mathlib.Analysis.Calculus.MeanValue
import Mathlib.Analysis.Calculus.Deriv.Mul
import Mathlib.Tactic.Ring
{pow}

theorem conserved{params}
    (a b : Real) :
    (fun t : Real => {value}) a = (fun t : Real => {value}) b := by
  have hz : forall t : Real, HasDerivAt (fun t : Real => {value}) 0 t := by
    intro t
    convert {proof} using 1
    all_goals first | ring1 | (simp only [Pi.mul_apply]; ring)
  exact is_const_of_deriv_eq_zero (fun t => (hz t).differentiableAt) (fun t => (hz t).deriv) a b

#print axioms conserved
"
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_rates() {
        let src = include_str!("../examples/oscillator.phy");
        assert!(
            translate(src)
                .unwrap()
                .contains("is_const_of_deriv_eq_zero")
        );
        for bad in [
            src.replace("rate position = velocity", "rate position = position"),
            src.replace("/ 2", "/ 0"),
            src.replace("rate position = velocity", ""),
            src.replace(
                "rate position = velocity",
                "rate position = velocity\nrate position = velocity",
            ),
        ] {
            assert!(translate(&bad).is_err())
        }
    }
}
