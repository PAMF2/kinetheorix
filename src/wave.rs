//! Lower a periodic nearest-neighbor lattice to ordinary scalar dynamics.
use std::fmt::Write;

pub fn expand(source: &str) -> Result<String, String> {
    let tokens: Vec<_> = source.lines().flat_map(crate::ast::lex).collect();
    let ["wave_ring", count] = tokens.as_slice() else {
        return Err("expected a standalone wave_ring N model".into());
    };
    let n = count
        .parse::<usize>()
        .ok()
        .filter(|n| (3..=8).contains(n))
        .ok_or("wave_ring requires 3 to 8 sites")?;
    let mut model = String::from("symbol mass = kg\nsymbol omega = Hz\n");
    let mut pairs = Vec::new();
    let mut terms = Vec::new();
    for i in 0..n {
        writeln!(model, "state q{i} = m\nstate v{i} = m/s").unwrap();
    }
    for i in 0..n {
        let left = (i + n - 1) % n;
        let right = (i + 1) % n;
        writeln!(
            model,
            "rate q{i} = v{i}\nrate v{i} = omega^2*(q{left}-2*q{i}+q{right})"
        )
        .unwrap();
        pairs.push(format!("q{i} v{i}"));
        terms.push(format!("v{i}^2-omega^2*(q{right}-q{i})^2"));
    }
    writeln!(
        model,
        "lagrangian {} = mass*({})/2",
        pairs.join(", "),
        terms.join("+")
    )
    .unwrap();
    Ok(model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_or_mixed_models() {
        for bad in ["wave_ring 2", "wave_ring 9", "wave_ring 4\nstate x = m"] {
            assert!(expand(bad).is_err());
        }
    }

    #[test]
    fn periodic_edges_close_once() {
        let model = expand("# ring\nwave_ring 4").unwrap();
        assert!(model.contains("q3-2*q0+q1"));
        assert!(model.contains("q2-2*q3+q0"));
        assert_eq!(model.matches("(q0-q3)^2").count(), 1);
        crate::dynamics::parse("wave_ring 8").unwrap();
    }
}
