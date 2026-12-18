//! Lower planar vectors to two real states before dimensional checking.
use crate::{symbols, valid_name};
use std::collections::HashSet;

pub fn lower(source: &str) -> Result<String, String> {
    let mut vectors = HashSet::new();
    let mut scalars = HashSet::new();
    let mut out = String::new();
    let units = symbols("1");
    for (i, line) in source.lines().enumerate() {
        let words = crate::ast::lex(line);
        let error = |msg: &str| format!("line {}: {msg}", i + 1);
        // Reserve internal names so scalar declarations cannot alias components.
        if words.iter().any(|w| w.starts_with("KtxInternal")) {
            return Err(error("reserved component name"));
        }
        let component = |name: &str, axis: &str| format!("KtxInternal{axis}_{name}");
        let resolve = |token: &str| -> Result<String, String> {
            if let Some((name, axis)) = token.split_once('.') {
                if !vectors.contains(name) || !matches!(axis, "x" | "y") {
                    return Err(error("unknown vector component"));
                }
                return Ok(component(name, axis));
            }
            if vectors.contains(token) {
                return Err(error("expected a scalar or vector component"));
            }
            Ok(token.to_owned())
        };
        let scalar = |tokens: &[&str]| -> Result<String, String> {
            Ok(tokens
                .iter()
                .map(|s| resolve(s))
                .collect::<Result<Vec<_>, _>>()?
                .join(" "))
        };
        if let ["state" | "symbol", name, ..] = words.as_slice() {
            scalars.insert(*name);
        }
        match words.as_slice() {
            ["vector2", name, "=", unit @ ..] => {
                if scalars.contains(name) || !valid_name(name, &units) || !vectors.insert(*name) {
                    return Err(error("invalid or duplicate vector"));
                }
                for axis in ["x", "y"] {
                    out.push_str(&format!(
                        "state {} = {}\n",
                        component(name, axis),
                        unit.join(" ")
                    ))
                }
            }
            ["rate", name, "=", rhs @ ..] if vectors.contains(name) => {
                let parts: Vec<_> = rhs.split(|t| *t == ",").collect();
                if parts.len() != 2 {
                    return Err(error("expected two rates separated by a comma"));
                }
                for (axis, part) in ["x", "y"].into_iter().zip(parts) {
                    out.push_str(&format!(
                        "rate {} = {}\n",
                        component(name, axis),
                        scalar(part)?
                    ));
                }
            }
            ["conserve", op @ ("dot" | "det"), a, b] => {
                if !vectors.contains(a) || !vectors.contains(b) {
                    return Err(error("expected two declared vectors"));
                }
                let (first, sign, second) = if *op == "dot" {
                    ("x", "+", "y")
                } else {
                    ("y", "-", "x")
                };
                out.push_str(&format!(
                    "conserve {} * {} {sign} {} * {}\n",
                    component(a, "x"),
                    component(b, first),
                    component(a, "y"),
                    component(b, second)
                ));
            }
            _ => {
                out.push_str(&scalar(&words)?);
                out.push('\n')
            }
        }
    }
    Ok(out)
}

pub fn readable(text: &str) -> String {
    let mut result = String::new();
    let mut name = String::new();
    for ch in text.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            name.push(ch);
            continue;
        }
        if let Some(k) = name.strip_prefix("KtxInternalx_") {
            result.push_str(k);
            result.push_str(".x")
        } else if let Some(k) = name.strip_prefix("KtxInternaly_") {
            result.push_str(k);
            result.push_str(".y")
        } else {
            result.push_str(&name)
        }
        name.clear();
        result.push(ch)
    }
    result.pop();
    result
}
#[cfg(test)]
mod tests {
    use crate::proof::translate;
    #[test]
    fn planar_cases() {
        for model in [
            include_str!("../examples/quantum.phy"),
            include_str!("../examples/angular.phy"),
        ] {
            let lean = translate(model).unwrap();
            assert!(lean.contains("is_const_of_deriv_eq_zero"));
            assert!(!lean.contains("KtxInternal"));
        }
    }
    #[test]
    fn bad_vectors() {
        let src = include_str!("../examples/quantum.phy");
        for bad in [
            src.replace("psi.y", "psi.z"),
            src.replace(" , ", " "),
            src.replace("omega * psi.y", "psi.y"),
            src.replace("vector2 psi", "symbol psi = 1\nvector2 psi"),
            src.replace("dot psi psi", "dot omega psi"),
        ] {
            assert!(translate(&bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn real_domain_is_explicit() {
        let src = include_str!("../examples/boost.phy");
        assert!(translate(src).unwrap().contains(": Real"));
        assert!(translate("prove 1 == 1").unwrap().contains(": Int"));
        assert!(translate("symbol x = m\nreal\nprove x == x").is_err());
    }
}
