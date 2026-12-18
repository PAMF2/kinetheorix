//! Numerical observations, deliberately separate from theorem premises.
use crate::{
    Dim,
    ast::{self, Expr, Mode},
    format_dim, symbols, valid_name,
};
use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
};
pub struct Experiment {
    fields: Vec<String>,
    constraints: HashMap<String, bool>,
    bindings: Vec<(String, Expr)>,
    observation: Expr,
    reference: Option<f64>,
}
fn units() -> HashMap<String, f64> {
    symbols("1").into_keys().map(|k| (k, 1.)).collect()
}
pub fn parse(src: &str) -> Result<Experiment, String> {
    let base = symbols("1");
    let mut vars = base.clone();
    let mut fields = vec![];
    let mut constraints = HashMap::new();
    let mut bindings = vec![];
    let mut obs: Option<Expr> = None;
    let mut reference = None;
    for (i, line) in src.trim_start_matches('\u{feff}').lines().enumerate() {
        let tokens = ast::lex(line);
        let err = |s: String| format!("line {}: {s}", i + 1);
        match tokens.as_slice() {
            [] => continue,
            [kind @ ("input" | "let"), name, "=", rhs @ ..]
                if obs.is_none() && valid_name(name, &vars) =>
            {
                let dim: Dim = if *kind == "input" {
                    fields.push(name.to_string());
                    ast::parse(rhs, &base, Mode::Unit).map_err(err)?.dim
                } else {
                    let e = ast::parse(rhs, &vars, Mode::Numeric).map_err(err)?;
                    let dim = e.dim;
                    bindings.push((name.to_string(), e));
                    dim
                };
                vars.insert(name.to_string(), (dim, String::new()));
            }
            [kind @ ("positive" | "count"), key]
                if obs.is_none()
                    && fields.iter().any(|k| k == key)
                    && !constraints.contains_key(*key) =>
            {
                if *kind == "count" && vars[*key].0 != [0; 7] {
                    return Err(err("count requires a dimensionless input".into()));
                }
                constraints.insert(key.to_string(), *kind == "count");
            }
            ["measure", rhs @ ..] if obs.is_none() => {
                obs = Some(ast::parse(rhs, &vars, Mode::Numeric).map_err(err)?)
            }
            ["reference", rhs @ ..] if reference.is_none() => {
                let expected = obs
                    .as_ref()
                    .ok_or_else(|| err("measure must precede reference".into()))?;
                let e = ast::parse(rhs, &base, Mode::Numeric).map_err(err)?;
                if e.dim != expected.dim {
                    return Err(err(format!(
                        "reference must have dimensions {}",
                        format_dim(expected.dim)
                    )));
                }
                reference = Some(e.eval(&units()).map_err(err)?)
            }
            _ => return Err(err("expected input, let, measure or reference".into())),
        }
    }
    if fields.is_empty() {
        return Err("expected input columns".into());
    }
    Ok(Experiment {
        fields,
        constraints,
        bindings,
        observation: obs.ok_or("missing measure")?,
        reference,
    })
}
impl Experiment {
    pub fn analyze(&self, input: impl BufRead) -> Result<String, String> {
        let mut rows = input.lines();
        let header = rows
            .next()
            .ok_or("empty data file")?
            .map_err(|e| e.to_string())?;
        let names: Vec<_> = header
            .trim_start_matches('\u{feff}')
            .split(',')
            .map(str::trim)
            .collect();
        if names.iter().collect::<HashSet<_>>().len() != names.len() || names.contains(&"") {
            return Err("duplicate or empty header".into());
        }
        let mut indices = Vec::new();
        for key in &self.fields {
            indices.push(
                names
                    .iter()
                    .position(|s| s == key)
                    .ok_or_else(|| format!("missing column {key}"))?,
            )
        }
        let mut values = units();
        let (mut n, mut mean, mut m2) = (0u64, 0.0f64, 0.0f64);
        let (mut min, mut max) = (f64::INFINITY, f64::NEG_INFINITY);
        for (i, row) in rows.enumerate() {
            let row = row.map_err(|e| e.to_string())?;
            let err = |s: String| format!("CSV row {}: {s}", i + 2);
            let cols: Vec<_> = row.split(',').map(str::trim).collect();
            if cols.len() != names.len() {
                return Err(err("column count changed".into()));
            }
            for (k, j) in self.fields.iter().zip(&indices) {
                let x = cols[*j]
                    .parse::<f64>()
                    .ok()
                    .filter(|x| x.is_finite())
                    .ok_or_else(|| err(format!("invalid value for {k}")))?;
                if let Some(count) = self.constraints.get(k)
                    && (x <= 0. || (*count && (x.fract() != 0. || x > 9007199254740991.)))
                {
                    return Err(err(format!("invalid positive value or count for {k}")));
                }
                values.insert(k.clone(), x);
            }
            for (k, e) in &self.bindings {
                let x = e.eval(&values).map_err(err)?;
                values.insert(k.clone(), x);
            }
            let x = self.observation.eval(&values).map_err(err)?;
            n += 1;
            let diff = x - mean;
            mean += diff / n as f64;
            m2 += diff * (x - mean);
            if !m2.is_finite() || !mean.is_finite() {
                return Err(err("statistical overflow".into()));
            }
            min = min.min(x);
            max = max.max(x)
        }
        if n == 0 {
            return Err("no measurements".into());
        }
        let unit = format_dim(self.observation.dim);
        let mut out = format!(
            "observations = {n}\nmean = {mean:.9} {unit}\nmin = {min:.9} {unit}\nmax = {max:.9} {unit}\n"
        );
        if n > 1 {
            let sd = (m2 / (n - 1) as f64).sqrt();
            out.push_str(&format!("sample_sd = {sd:.9} {unit}\n"))
        }
        if let Some(r) = self.reference {
            let d = mean - r;
            if !d.is_finite() {
                return Err("difference overflow".into());
            }
            out.push_str(&format!(
                "reference = {r:.9} {unit}\nmean_minus_reference = {d:.9} {unit}\n"
            ))
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_rows() {
        let m = parse(include_str!("../examples/pendulum.phy")).unwrap();
        for row in ["-1,2,1", "1,0,1", "1,2,0.5", "NaN,2,1", "1,2", "1,2,0"] {
            assert!(
                m.analyze(format!("length,elapsed,cycles\n{row}").as_bytes())
                    .is_err(),
                "{row}"
            );
        }
        assert!(
            m.analyze("cycles,elapsed,length\n10,20,1".as_bytes())
                .unwrap()
                .contains("9.869604")
        );
    }
    #[test]
    fn dimension_mismatch() {
        assert!(parse("input x = m\nmeasure x\nreference 1*s").is_err())
    }
}
