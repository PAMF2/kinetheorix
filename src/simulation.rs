//! Fixed-step classical Runge-Kutta. Parameters and initial conditions are
//! separate from the universally quantified conservation theorem.
use crate::{
    ast::{self, Mode},
    dynamics::Model,
    format_dim, symbols,
};
use std::{collections::HashMap, io::Write};
type Values = HashMap<String, f64>;

fn slopes(m: &Model, y: &Values) -> Result<Vec<f64>, String> {
    m.equations.iter().map(|(_, e)| e.eval(y)).collect()
}
fn shift(m: &Model, y: &Values, k: &[f64], dt: f64) -> Result<Values, String> {
    let mut next = y.clone();
    for ((name, _), slope) in m.equations.iter().zip(k) {
        let value = y[name] + dt * slope;
        if !value.is_finite() {
            return Err(format!("non-finite state {name}"));
        }
        next.insert(name.clone(), value);
    }
    Ok(next)
}
fn step(m: &Model, y: &Values, h: f64) -> Result<Values, String> {
    let k1 = slopes(m, y)?;
    let k2 = slopes(m, &shift(m, y, &k1, h / 2.)?)?;
    let k3 = slopes(m, &shift(m, y, &k2, h / 2.)?)?;
    let k4 = slopes(m, &shift(m, y, &k3, h)?)?;
    let k: Vec<_> = (0..k1.len())
        .map(|i| (k1[i] + 2. * k2[i] + 2. * k3[i] + k4[i]) / 6.)
        .collect();
    shift(m, y, &k, h)
}

fn settings(m: &Model, text: &str) -> Result<(Values, f64, usize), String> {
    let units = symbols("1");
    let mut values: Values = units.keys().map(|k| (k.clone(), 1.)).collect();
    let mut dt = None;
    let mut count = None;
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let words = ast::lex(line);
        let err = |s: String| format!("scenario line {}: {s}", i + 1);
        let (name, rhs, dim) = match words.as_slice() {
            [] => continue,
            ["steps", n] if count.is_none() => {
                count = Some(
                    n.parse::<usize>()
                        .ok()
                        .filter(|x| (1..=1_000_000).contains(x))
                        .ok_or_else(|| err("steps must be 1..1000000".into()))?,
                );
                continue;
            }
            ["step", rest @ ..] if dt.is_none() => (None, rest, units["s"].0),
            ["set", key, "=", rest @ ..]
                if m.inputs
                    .iter()
                    .any(|s| crate::vectors::readable(s) == *key && !values.contains_key(s)) =>
            {
                let id = m
                    .inputs
                    .iter()
                    .find(|s| crate::vectors::readable(s) == *key)
                    .unwrap();
                (Some(id.as_str()), rest, m.vars[id].0)
            }
            _ => return Err(err(
                "unknown or duplicate input, expected set NAME = VALUE, step TIME or steps COUNT"
                    .into(),
            )),
        };
        let tree = ast::parse(rhs, &units, Mode::Numeric).map_err(err)?;
        if tree.dim != dim {
            return Err(err(format!(
                "expected {}, got {}",
                format_dim(dim),
                format_dim(tree.dim)
            )));
        }
        let x = tree.eval(&values).map_err(err)?;
        if let Some(k) = name {
            values.insert(k.into(), x);
        } else if x > 0. {
            dt = Some(x)
        } else {
            return Err(err("time step must be positive".into()));
        }
    }
    for key in &m.inputs {
        if !values.contains_key(key) {
            return Err(format!("missing scenario value for {key}"));
        }
    }
    let h = dt.ok_or("missing step")?;
    let n = count.ok_or("missing steps")?;
    if !(h * n as f64).is_finite() {
        return Err("time overflow".into());
    }
    Ok((values, h, n))
}

pub fn run(m: &Model, text: &str, out: &mut impl Write) -> Result<(), String> {
    let (mut y, h, n) = settings(m, text)?;
    let init = m.invariant.eval(&y)?;
    let header = m
        .equations
        .iter()
        .map(|(k, _)| {
            format!(
                "{} [{}]",
                crate::vectors::readable(k),
                format_dim(m.vars[k].0)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let label = if m.observed {
        "observation"
    } else {
        "candidate"
    };
    let io = |e: std::io::Error| e.to_string();
    writeln!(
        out,
        "time [s],{header},{label} [{}],change",
        format_dim(m.invariant.dim)
    )
    .map_err(io)?;
    for i in 0..=n {
        if i > 0 {
            y = step(m, &y, h).map_err(|s| format!("step {i}: {s}"))?;
        }
        let val = m.invariant.eval(&y)?;
        let change = val - init;
        if !change.is_finite() {
            return Err("non-finite change".into());
        }
        write!(out, "{}", i as f64 * h).map_err(io)?;
        for (key, _) in &m.equations {
            write!(out, ",{}", y[key]).map_err(io)?
        }
        writeln!(out, ",{val},{change}").map_err(io)?;
    }
    out.flush().map_err(io)
}

#[cfg(test)]
mod validation {
    use super::*;
    #[test]
    fn scenario_rejections() {
        let m = crate::dynamics::parse(include_str!("../examples/spring.phy")).unwrap();
        let src = include_str!("../scenarios/spring.txt");
        for bad in [
            src.replace("2*kg", "2*m"),
            src.replace("0.01*s", "-1*s"),
            src.replace("steps 1000", "steps 0"),
            src.replace("set x=1*m", ""),
            src.replace("set v", "set x"),
            src.replace("step 0.01*s", "step 1/0*s"),
        ] {
            assert!(settings(&m, &bad).is_err(), "{bad}")
        }
    }
}
