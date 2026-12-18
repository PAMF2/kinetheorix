//! The binary owns each statement. A submission supplies proof steps only.
use crate::{ast::lex, theorems};

pub const PROBLEMS: &[(&str, &str)] = &[
    ("gap", include_str!("../challenges/gap.phy")),
    ("asymmetry", include_str!("../challenges/asymmetry.phy")),
    ("recoil", include_str!("../challenges/recoil.phy")),
];

pub fn statement(name: &str) -> Result<String, String> {
    if name.ends_with(".phy") {
        return std::fs::read_to_string(name)
            .map(|s| s.trim_start_matches('\u{feff}').replace("\r\n", "\n"))
            .map_err(|e| e.to_string());
    }
    PROBLEMS
        .iter()
        .find(|(id, _)| *id == name)
        .map(|(_, text)| text.to_string())
        .ok_or_else(|| format!("unknown challenge {name}"))
}

pub fn compile(name: &str, submission: &str) -> Result<String, String> {
    render(name, Some(submission))
}

pub fn render(name: &str, solution: Option<&str>) -> Result<String, String> {
    let task = statement(name)?;
    let (context, goal) = task.rsplit_once("\ngoal ").ok_or("invalid challenge")?;
    if goal.trim().contains('\n') || goal.contains('#') || lex(goal).contains(&"by") {
        return Err("expected a single goal relation".into());
    }
    let mut source = format!("{context}\n");
    let Some(submission) = solution else {
        source.push_str(&format!("prove {} by grind\nend\n", goal.trim()));
        return theorems::render(&source, true);
    };
    let mut finished = false;
    for (i, line) in submission
        .trim_start_matches('\u{feff}')
        .lines()
        .enumerate()
    {
        let tokens = lex(line);
        if tokens.is_empty() {
            continue;
        }
        if finished {
            return Err("steps after finish".into());
        }
        match tokens.as_slice() {
            ["have" | "use", ..] => source.push_str(&format!("{line}\n")),
            ["finish", "by", tactic]
                if matches!(
                    *tactic,
                    "grind" | "ring" | "linarith" | "nlinarith" | "positivity"
                ) =>
            {
                source.push_str(&format!("prove {} by {tactic}\nend\n", goal.trim()));
                finished = true;
            }
            _ => {
                return Err(format!(
                    "submission line {}: expected have, use or finish by TACTIC",
                    i + 1
                ));
            }
        }
    }
    if !finished {
        return Err("missing finish by TACTIC".into());
    }
    theorems::translate(&source)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn goals_do_not_claim_proofs() {
        let s = render("gap", None).unwrap();
        assert!(s.contains("def ktx_separated : Prop"));
        assert!(!s.contains("theorem ktx_separated"));
    }
    #[test]
    fn rejects_statement_changes() {
        for bad in [
            "assume 1 == 0",
            "prove 1 == 1",
            "end",
            "finish by sorry",
            "finish by ring\nfinish by grind",
            "",
        ] {
            assert!(compile("gap", bad).is_err());
        }
        assert!(compile("unknown", "finish by ring").is_err());
    }
    #[test]
    fn conditional_use_checks_premises() {
        let lean = compile("gap", include_str!("../challenges/solutions/gap.phy")).unwrap();
        assert!(lean.contains("(by linarith) (by linarith)"));
    }
}
