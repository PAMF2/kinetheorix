//! Symbolic fragment. Only compiler-generated identifiers reach Lean.
use crate::{Quantity, Symbols, expr, format_dim, symbols, valid_name};
use std::io::Write;
use std::process::{Command, Stdio};

fn polynomial(words: &[&str], vars: &Symbols) -> Result<Quantity, String> {
    let mut scope = vars.clone();
    for &token in words {
        if matches!(token, "+" | "-" | "*") || vars.contains_key(token) {
            continue;
        }
        if token.bytes().all(|c| c.is_ascii_digit()) {
            let n = token
                .parse::<u64>()
                .map_err(|_| "integer literal out of range")?;
            scope.insert(token.into(), ([0; 7], n.to_string()));
        } else {
            return Err(format!(
                "unsupported proof token '{token}' (expected symbols, units, integers or + - *)"
            ));
        }
    }
    expr(words, &scope)
}

pub fn translate(source: &str) -> Result<String, String> {
    let source = source.trim_start_matches('\u{feff}');
    if source
        .lines()
        .any(|l| l.split_whitespace().next() == Some("vector2"))
    {
        return crate::dynamics::translate(&crate::vectors::lower(source)?);
    }
    if source.lines().any(|line| {
        matches!(
            line.split_whitespace().next(),
            Some("state" | "conserve" | "rate")
        )
    }) {
        return crate::dynamics::translate(source);
    }
    let mut domain = "Int";
    let mut imports = "Std";
    let mut vars = symbols("1");
    let mut binders = String::new();
    let mut definitions = String::new();
    let mut premises = String::new();
    let mut goal = None;
    for (i, line) in source.trim_start_matches('\u{feff}').lines().enumerate() {
        let words: Vec<_> = line.split('#').next().unwrap().split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let error = |s: String| format!("line {}: {s}", i + 1);
        if goal.is_some() {
            return Err(error("prove must be the last statement".into()));
        }
        match words.as_slice() {
            ["real"]
                if domain == "Int"
                    && binders.is_empty()
                    && definitions.is_empty()
                    && premises.is_empty() =>
            {
                domain = "Real";
                imports = "Mathlib.Analysis.Calculus.MeanValue";
            }
            [kind, name, "=", rhs @ ..]
                if matches!(*kind, "symbol" | "let") && valid_name(name, &vars) =>
            {
                let id = format!("x{i}");
                let dim = if *kind == "symbol" {
                    if rhs.is_empty()
                        || rhs.iter().enumerate().any(|(j, t)| {
                            if j % 2 == 0 {
                                !symbols("1").contains_key(*t) && *t != "1"
                            } else {
                                !matches!(*t, "*" | "/")
                            }
                        })
                    {
                        return Err(error("expected a product or quotient of SI units".into()));
                    }
                    binders.push_str(&format!(" ({id} : {domain})"));
                    expr(rhs, &vars).map_err(error)?.0
                } else {
                    let (d, code) = polynomial(rhs, &vars).map_err(error)?;
                    definitions.push_str(&format!("  let {id} : {domain} := {code}\n"));
                    d
                };
                vars.insert(name.to_string(), (dim, id));
            }
            [keyword @ ("assume" | "prove"), rest @ ..] => {
                let split = rest
                    .iter()
                    .position(|&s| s == "==")
                    .ok_or_else(|| error("expected ==".into()))?;
                let (a, left) = polynomial(&rest[..split], &vars).map_err(error)?;
                let (b, right) = polynomial(&rest[split + 1..], &vars).map_err(error)?;
                if a != b {
                    return Err(error(format!(
                        "cannot equate {} and {}",
                        format_dim(a),
                        format_dim(b)
                    )));
                }
                let equality = format!("({left} : {domain}) = ({right} : {domain})");
                if *keyword == "assume" {
                    premises.push_str(&format!("  {equality} ->\n"));
                } else {
                    goal = Some(equality);
                }
            }
            _ => {
                return Err(error(
                    "expected a fresh symbol, let binding, assumption or prove statement".into(),
                ));
            }
        }
    }
    let goal = goal.ok_or("missing prove statement")?;
    Ok(format!(
        "import {imports}\n\ntheorem physical_identity{binders} :\n{definitions}{premises}  {goal} := by\n  grind\n\n#print axioms physical_identity\n"
    ))
}

pub fn verify(theorem: &str) -> Result<(), String> {
    let mut cmd = if theorem.starts_with("import Mathlib") {
        let mut lake = Command::new("lake");
        lake.args(["env", "lean"]);
        lake
    } else {
        Command::new("lean")
    };
    let mut child = cmd
        .arg("--stdin")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start Lean 4 (install Elan): {e}"))?;
    let written = child.stdin.take().unwrap().write_all(theorem.as_bytes());
    let status = child.wait().map_err(|e| e.to_string())?;
    written.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Lean did not verify this identity".into());
    }
    println!("Verified by Lean 4");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dimension_mismatch() {
        assert!(
            translate("prove m == s")
                .unwrap_err()
                .contains("cannot equate")
        );
    }
    #[test]
    fn reject_unsupported_terms() {
        for s in [
            "prove 1 / 2 == 0",
            "prove 0.1 == 0",
            "prove sorry == sorry",
            "prove 1 == 1\nprove 2 == 3",
            "symbol x = kg",
        ] {
            assert!(translate(s).is_err(), "{s}")
        }
    }
    #[test]
    fn assumptions_are_checked_and_preserved() {
        let code = translate(include_str!("../examples/impulse.phy")).unwrap();
        assert_eq!(code.matches("->").count(), 2);
        assert!(translate("assume m == s\nprove m == m").is_err());
        assert!(translate("assume m == m").is_err());
    }
    #[test]
    fn symbolic_work() {
        let code = translate(include_str!("../examples/work.phy")).unwrap();
        assert!(code.contains("theorem physical_identity"));
        assert!(!code.contains("f64"));
    }
}
