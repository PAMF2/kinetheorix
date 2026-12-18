//! Named, reusable, real-valued lemmas. No user text is passed as tactics.
use crate::{
    Dim, Symbols,
    ast::{self, Mode},
    format_dim, symbols, valid_name,
};
use std::collections::HashMap;
fn relation(tokens: &[&str], vars: &Symbols) -> Result<String, String> {
    let mid = tokens
        .iter()
        .position(|t| matches!(*t, "==" | "<" | ">" | "<=" | ">="))
        .ok_or("expected ==, <, >, <= or >=")?;
    let (a, x) = ast::emit(&tokens[..mid], vars, Mode::Real)?;
    let (b, y) = ast::emit(&tokens[mid + 1..], vars, Mode::Real)?;
    if a != b {
        return Err(format!(
            "cannot equate {} and {}",
            format_dim(a),
            format_dim(b)
        ));
    }
    let op = if tokens[mid] == "==" {
        "="
    } else {
        tokens[mid]
    };
    Ok(format!("({x} : Real) {op} ({y} : Real)"))
}
#[derive(Default)]
struct Block {
    name: String,
    params: String,
    signature: Vec<Dim>,
    premises: usize,
    hypotheses: String,
    steps: String,
    goal: Option<(String, String)>,
}
pub fn translate(src: &str) -> Result<String, String> {
    render(src, false)
}

pub fn render(src: &str, statement_only: bool) -> Result<String, String> {
    let mut result = String::from(
        "import Mathlib.Analysis.Calculus.MeanValue\nimport Mathlib.Tactic.Ring\nimport Mathlib.Tactic.Linarith\nimport Mathlib.Tactic.Positivity\n\n",
    );
    let mut library: HashMap<String, (Vec<Dim>, usize)> = HashMap::new();
    let units = symbols("1");
    let mut vars = units.clone();
    let mut b = Block::default();
    let last = src.lines().count().saturating_sub(1);
    for (i, line) in src.lines().enumerate() {
        let tokens = ast::lex(line);
        let err = |s: String| format!("line {}: {s}", i + 1);
        if tokens.is_empty() {
            continue;
        }
        if b.name.is_empty() {
            if let ["theorem", name] = tokens.as_slice()
                && valid_name(name, &units)
                && !library.contains_key(*name)
            {
                b.name = name.to_string();
                continue;
            }
            return Err(err("expected a fresh theorem name".into()));
        }
        if b.goal.is_some() && tokens != ["end"] {
            return Err(err("expected end after prove".into()));
        }
        match tokens.as_slice() {
            ["symbol", name, "=", rhs @ ..] if b.steps.is_empty() && valid_name(name, &vars) => {
                let dim = ast::parse(rhs, &units, Mode::Unit).map_err(err)?.dim;
                b.signature.push(dim);
                b.params.push_str(&format!(" (q_{name} : Real)"));
                vars.insert(name.to_string(), (dim, format!("q_{name}")));
            }
            ["assume", rest @ ..] if b.steps.is_empty() => {
                let eq = relation(rest, &vars).map_err(err)?;
                b.premises += 1;
                b.hypotheses.push_str(&format!("\n    (h{i} : {eq})"))
            }
            ["use", name, args @ ..] => {
                let (dims, premises) = library
                    .get(*name)
                    .ok_or_else(|| err("only earlier theorems are available".into()))?;
                let (args, discharge) = match args {
                    [
                        rest @ ..,
                        "by",
                        t @ ("grind" | "linarith" | "nlinarith" | "ring" | "positivity"),
                    ] => (rest, Some(*t)),
                    _ => (args, None),
                };
                if dims.len() != args.len() {
                    return Err(err(format!("expected {} symbol arguments", dims.len())));
                }
                let mut call = format!("ktx_{name}");
                for (a, d) in args.iter().zip(dims) {
                    let (dim, id) = vars
                        .get(*a)
                        .ok_or_else(|| err(format!("unknown argument {a}")))?;
                    if dim != d {
                        return Err(err(format!("argument {a} requires {}", format_dim(*d))));
                    }
                    call.push_str(&format!(" ({id} : Real)"))
                }
                if let Some(t) = discharge {
                    if *premises == 0 {
                        return Err(err("lemma has no premises".into()));
                    }
                    for _ in 0..*premises {
                        call.push_str(&format!(" (by {t})"));
                    }
                }
                b.steps.push_str(&format!("  have lemma{i} := {call}\n"))
            }
            [keyword @ ("have" | "prove"), rest @ ..] => {
                let (expr, tac) = match rest {
                    [
                        expr @ ..,
                        "by",
                        t @ ("ring" | "grind" | "linarith" | "nlinarith" | "positivity"),
                    ] => (expr, *t),
                    _ => (rest, "grind"),
                };
                let eq = relation(expr, &vars).map_err(err)?;
                // Dimensioned zero is written as 0*unit. Normalize its real magnitude.
                let tac = if tac == "positivity" {
                    "(try simp only [zero_mul, mul_zero] at *); positivity"
                } else {
                    tac
                };
                if *keyword == "have" {
                    b.steps
                        .push_str(&format!("  have fact{i} : {eq} := by {tac}\n"))
                } else {
                    b.goal = Some((eq, tac.to_string()))
                }
            }
            ["end"] => {
                let (goal, tactic) = b.goal.take().ok_or_else(|| err("missing prove".into()))?;
                if statement_only && i == last {
                    if !b.steps.is_empty() {
                        return Err(err("put proof steps in a solution file".into()));
                    }
                    let binders = format!("{}{}", b.params, b.hypotheses);
                    let prefix = if binders.is_empty() {
                        String::new()
                    } else {
                        format!("∀{binders}, ")
                    };
                    result.push_str(&format!("def ktx_{} : Prop := {prefix}{goal}\n", b.name));
                } else {
                    result.push_str(&format!(
                        "theorem ktx_{}{}{} :\n    {} := by\n{}  {}\n\n#print axioms ktx_{}\n\n",
                        b.name, b.params, b.hypotheses, goal, b.steps, tactic, b.name
                    ));
                }
                library.insert(b.name, (b.signature, b.premises));
                b = Block::default();
                vars = units.clone();
            }
            _ => {
                return Err(err(
                    "expected symbol, assume, use, have, prove or end".into()
                ));
            }
        }
    }
    if !b.name.is_empty() || library.is_empty() {
        return Err("incomplete theorem block".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_circular_and_mistyped_calls() {
        let good = include_str!("../examples/mechanics.phy");
        for bad in [
            good.replace("use difference initial final", "use difference mass final"),
            good.replace("use difference", "use workEnergy"),
            good.replace("by ring", "by sorry"),
            good.replace("theorem workEnergy", "theorem difference"),
        ] {
            assert!(translate(&bad).is_err())
        }
    }
}
