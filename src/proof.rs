//! Symbolic fragment. Only compiler-generated identifiers reach Lean.
use crate::{
    ast::{self, Mode},
    format_dim, symbols, valid_name,
};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn translate(source: &str) -> Result<String, String> {
    let source = source.trim_start_matches('\u{feff}');
    if source
        .lines()
        .any(|line| line.split_whitespace().next() == Some("theorem"))
    {
        return crate::theorems::translate(source);
    }
    if source.lines().any(|line| {
        matches!(
            line.split_whitespace().next(),
            Some(
                "state"
                    | "conserve"
                    | "rate"
                    | "wave_ring"
                    | "vector2"
                    | "vector3"
                    | "tensor2"
                    | "tensor3"
                    | "lagrangian"
            )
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
        let words = crate::ast::lex(line);
        if words.is_empty() {
            continue;
        }
        let error = |s: String| format!("line {}: {s}", i + 1);
        if goal.is_some() {
            return Err(error("prove must be the last statement".into()));
        }
        let mode = if domain == "Int" {
            Mode::Integer
        } else {
            Mode::Real
        };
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
                    binders.push_str(&format!(" ({id} : {domain})"));
                    ast::parse(rhs, &symbols("1"), Mode::Unit)
                        .map_err(error)?
                        .dim
                } else {
                    let (d, code) = ast::emit(rhs, &vars, mode).map_err(error)?;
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
                let (a, left) = ast::emit(&rest[..split], &vars, mode).map_err(error)?;
                let (b, right) = ast::emit(&rest[split + 1..], &vars, mode).map_err(error)?;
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

fn tool(name: &str) -> Command {
    let exe = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    if let Some(path) = std::env::var_os("PATH")
        && std::env::split_paths(&path).any(|p| p.join(&exe).is_file())
    {
        return Command::new(name);
    }
    if let Some(home) = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }) {
        let path = std::path::PathBuf::from(home)
            .join(".elan")
            .join("bin")
            .join(exe);
        if path.is_file() {
            return Command::new(path);
        }
    }
    Command::new(name)
}
pub fn verify(theorem: &str) -> Result<(), String> {
    let mut cmd = if theorem.starts_with("import Mathlib") {
        let mut lake = tool("lake");
        lake.args(["env", "lean"]);
        lake
    } else {
        tool("lean")
    };
    let mut child = cmd
        .arg("--stdin")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start Lean 4 (install Elan): {e}"))?;
    let written = child.stdin.take().unwrap().write_all(theorem.as_bytes());
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    let report = String::from_utf8_lossy(&output.stdout);
    print!("{report}");
    let status = output.status;
    written.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Lean did not verify this identity".into());
    }
    let mut names = theorem
        .lines()
        .filter_map(|l| l.strip_prefix("#print axioms "))
        .peekable();
    if names.peek().is_none() || !names.all(|name| trusted(&report, name)) {
        return Err("missing axiom report or unapproved axiom".into());
    }
    println!("Verified by Lean 4");
    Ok(())
}

fn trusted(report: &str, name: &str) -> bool {
    if report.contains("sorryAx") {
        return false;
    }
    let Some((_, tail)) = report.split_once(&format!("'{name}' depends on axioms: [")) else {
        return report.contains(&format!("'{name}' does not depend on any axioms"));
    };
    tail.split_once(']').is_some_and(|(list, _)| {
        list.split(',')
            .all(|a| matches!(a.trim(), "propext" | "Classical.choice" | "Quot.sound"))
    })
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

#[cfg(test)]
mod policy {
    use super::trusted;
    #[test]
    fn axiom_allowlist() {
        assert!(trusted(
            "'conserved' depends on axioms: [propext, Classical.choice, Quot.sound]",
            "conserved"
        ));
        assert!(trusted(
            "'physical_identity' does not depend on any axioms",
            "physical_identity"
        ));
        for s in [
            "",
            "'conserved' depends on axioms: [sorryAx]",
            "'conserved' depends on axioms: [propext, mystery]",
        ] {
            assert!(!trusted(s, "conserved"))
        }
    }
}
