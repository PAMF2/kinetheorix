//! Emit a real-valued conservation theorem from first-order equations.
use crate::{Quantity, Symbols, expr, format_dim, symbols, valid_name};
use std::collections::HashMap;

fn expression(words: &[&str], vars: &Symbols) -> Result<Quantity, String> {
    let mut scope = vars.clone();
    for (i, &token) in words.iter().enumerate() {
        if i % 2 == 1 {
            continue;
        }
        if i > 0 && words[i - 1] == "/" && !matches!(token.parse::<u64>(), Ok(1..)) {
            return Err("division requires a positive integer literal".into());
        }
        if !vars.contains_key(token) {
            let n = token
                .parse::<i64>()
                .map_err(|_| format!("unknown quantity or invalid integer {token}"))?;
            scope.insert(token.into(), ([0; 7], format!("({n} : Real)")));
        }
    }
    expr(words, &scope)
}

// Input has already passed expression validation. Split at the last
// lowest-precedence operator to preserve the compiler's left association.
fn derivative(
    words: &[&str],
    vars: &Symbols,
    rates: &HashMap<String, String>,
) -> Result<String, String> {
    if let [atom] = words {
        if let Some(h) = rates.get(*atom) {
            return Ok(format!("({h} t)"));
        }
        let code = expression(words, vars)?.1;
        return Ok(format!("(hasDerivAt_const t ({code} : Real))"));
    }
    let i = words
        .iter()
        .rposition(|&s| matches!(s, "+" | "-"))
        .unwrap_or(words.len() - 2);
    let left = derivative(&words[..i], vars, rates)?;
    if words[i] == "/" {
        let n = words[i + 1].parse::<u64>().map_err(|_| "invalid divisor")?;
        return Ok(format!("({left}.div_const ({n} : Real))"));
    }
    let method = match words[i] {
        "+" => "add",
        "-" => "sub",
        "*" => "mul",
        _ => return Err("invalid operator".into()),
    };
    let right = derivative(&words[i + 1..], vars, rates)?;
    Ok(format!("({left}.{method} {right})"))
}

pub fn translate(source: &str) -> Result<String, String> {
    let units = symbols("1");
    let mut vars = units.clone();
    let mut states = HashMap::new();
    let mut rates = HashMap::new();
    let mut params = String::new();
    let mut goal = None;
    for (i, line) in source.lines().enumerate() {
        let words: Vec<_> = line.split('#').next().unwrap().split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let err = |s: String| format!("line {}: {s}", i + 1);
        if goal.is_some() {
            return Err(err("conserve must be last".into()));
        }
        match words.as_slice() {
            [kind @ ("state" | "symbol"), name, "=", rhs @ ..] if valid_name(name, &vars) => {
                if rhs.iter().enumerate().any(|(j, t)| {
                    if j % 2 == 0 {
                        !units.contains_key(*t) && *t != "1"
                    } else {
                        !matches!(*t, "*" | "/")
                    }
                }) {
                    return Err(err("expected SI units".into()));
                }
                let dim = expr(rhs, &units).map_err(err)?.0;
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
                expected[2] -= 1;
                let (dim, code) = expression(rhs, &vars).map_err(err)?;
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
            ["conserve", rhs @ ..] => {
                if states.is_empty() || states.len() != rates.len() {
                    return Err(err("provide one rate per state".into()));
                }
                if !rhs.iter().any(|s| states.contains_key(*s)) {
                    return Err(err("expected a state-dependent quantity".into()));
                }
                let (_, value) = expression(rhs, &vars).map_err(err)?;
                goal = Some((value, derivative(rhs, &vars, &rates).map_err(err)?));
            }
            _ => return Err(err("expected symbol, state, rate or conserve".into())),
        }
    }
    let (value, proof) = goal.ok_or("missing conservation claim")?;
    Ok(format!(
        "import Mathlib.Analysis.Calculus.MeanValue
import Mathlib.Analysis.Calculus.Deriv.Mul
import Mathlib.Tactic.Ring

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
