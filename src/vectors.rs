//! Lower Cartesian vectors and rank-two tensors to real components before dimensional checking.
use crate::{symbols, valid_name};
use std::collections::{HashMap, HashSet};

pub fn lower(source: &str) -> Result<String, String> {
    let mut vectors: HashMap<&str, &[&str]> = HashMap::new();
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
                if !vectors.get(name).is_some_and(|axes| axes.contains(&axis)) {
                    return Err(error("unknown vector component"));
                }
                return Ok(component(name, axis));
            }
            if vectors.contains_key(token) {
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
            [
                kind @ ("vector2" | "vector3" | "tensor2" | "tensor3"),
                name,
                "=",
                unit @ ..,
            ] => {
                let axes: &[&str] = match *kind {
                    "vector2" => &["x", "y"],
                    "vector3" => &["x", "y", "z"],
                    "tensor2" => &["xx", "xy", "yx", "yy"],
                    _ => &["xx", "xy", "xz", "yx", "yy", "yz", "zx", "zy", "zz"],
                };
                if scalars.contains(name)
                    || !valid_name(name, &units)
                    || vectors.insert(*name, axes).is_some()
                {
                    return Err(error("invalid or duplicate vector"));
                }
                for axis in axes {
                    out.push_str(&format!(
                        "state {} = {}\n",
                        component(name, axis),
                        unit.join(" ")
                    ))
                }
            }
            [kind @ ("rate" | "symmetry"), name, "=", rhs @ ..] if vectors.contains_key(name) => {
                let axes = vectors[name];
                let parts: Vec<_> = rhs.split(|t| *t == ",").collect();
                if parts.len() != axes.len() {
                    return Err(error("component count must match the declared shape"));
                }
                for (axis, part) in axes.iter().zip(parts) {
                    out.push_str(&format!(
                        "{kind} {} = {}\n",
                        component(name, axis),
                        scalar(part)?
                    ));
                }
            }
            [
                verb @ ("conserve" | "observe"),
                op @ ("dot" | "det" | "contract"),
                a,
                b,
            ] => {
                let axes = vectors
                    .get(a)
                    .ok_or_else(|| error("expected a vector or tensor"))?;
                if vectors.get(b) != Some(axes) {
                    return Err(error("incompatible component shapes"));
                }
                let expr = match (*op, axes.len()) {
                    ("det", 2) => format!(
                        "{} * {} - {} * {}",
                        component(a, "x"),
                        component(b, "y"),
                        component(a, "y"),
                        component(b, "x")
                    ),
                    ("dot", 2 | 3) | ("contract", 4 | 9) => axes
                        .iter()
                        .map(|k| format!("{} * {}", component(a, k), component(b, k)))
                        .collect::<Vec<_>>()
                        .join(" + "),
                    _ => return Err(error("operation is not defined for this shape")),
                };
                out.push_str(&format!("{verb} {expr}\n"))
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
        if let Some((axis, k)) = name
            .strip_prefix("KtxInternal")
            .and_then(|n| n.split_once('_'))
        {
            result.push_str(k);
            result.push('.');
            result.push_str(axis)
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
