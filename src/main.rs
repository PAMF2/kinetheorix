use std::{collections::HashMap, env, fs, process::ExitCode};

type Dim = [i32; 3];
type Symbols = HashMap<String, Quantity>;

fn atom(s: &str, vars: &Symbols) -> Result<Quantity, String> {
    if let Some(v) = vars.get(s) {
        return Ok(v.clone());
    }
    match s.parse::<f64>() {
        Ok(x) if x.is_finite() => Ok(([0; 3], format!("{x:?}f64"))),
        _ => Err(format!("unknown quantity or invalid number: {s}")),
    }
}

type Quantity = (Dim, String);

fn combine(
    (mut dim, left): Quantity,
    op: &str,
    (rhs, right): Quantity,
) -> Result<Quantity, String> {
    match op {
        "+" | "-" if dim != rhs => {
            return Err(format!(
                "incompatible dimensions {dim:?} and {rhs:?} [kg,m,s]"
            ));
        }
        "+" | "-" => {}
        "*" | "/" => {
            for (u, v) in dim.iter_mut().zip(rhs) {
                *u = if op == "*" {
                    u.checked_add(v)
                } else {
                    u.checked_sub(v)
                }
                .ok_or("dimension overflow")?;
            }
        }
        _ => return Err(format!("expected operator, found {op}")),
    }
    Ok((dim, format!("({left} {op} {right})")))
}

// Parse products before sums. Each precedence level folds left to right.
fn product(tokens: &mut std::slice::Iter<'_, &str>, vars: &Symbols) -> Result<Quantity, String> {
    let mut value = atom(tokens.next().ok_or("expected a quantity")?, vars)?;
    while let Some(&op) = tokens.as_slice().first() {
        if matches!(op, "+" | "-") {
            break;
        }
        tokens.next();
        let operand = tokens.next().ok_or("expected a quantity")?;
        value = combine(value, op, atom(operand, vars)?)?;
    }
    Ok(value)
}

fn expr(words: &[&str], vars: &Symbols) -> Result<Quantity, String> {
    let mut tokens = words.iter();
    let mut value = product(&mut tokens, vars)?;
    while let Some(&op) = tokens.next() {
        value = combine(value, op, product(&mut tokens, vars)?)?;
    }
    Ok(value)
}

fn compile(source: &str) -> Result<String, String> {
    let mut vars = Symbols::new();
    for (name, d) in [("kg", [1, 0, 0]), ("m", [0, 1, 0]), ("s", [0, 0, 1])] {
        vars.insert(name.into(), (d, "1.0f64".into()));
    }
    let mut out = String::from("#![allow(unused_parens,unused_variables)]\nfn main(){\n");
    for (i, line) in source.lines().enumerate() {
        let words: Vec<_> = line.split('#').next().unwrap().split_whitespace().collect();
        let error = |msg: String| format!("line {}: {msg}", i + 1);
        match words.as_slice() {
            [] => continue,
            ["let", name, "=", rhs @ ..] => {
                let name = *name;
                if !name.starts_with(|c: char| c.is_ascii_alphabetic())
                    || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                    || matches!(name, "let" | "print")
                    || vars.contains_key(name)
                    || name.parse::<f64>().is_ok()
                {
                    return Err(error(format!("invalid or duplicate name {name}")));
                }
                let (d, code) = expr(rhs, &vars).map_err(error)?;
                out.push_str(&format!("let v{i}: f64 = {code};\nassert!(v{i}.is_finite(), \"non-finite value at line {}\");\n",i+1));
                vars.insert(name.into(), (d, format!("v{i}")));
            }
            ["print", name] => {
                let (d, v) = vars
                    .get(*name)
                    .ok_or_else(|| error(format!("unknown quantity {name}")))?;
                let units = ["kg", "m", "s"]
                    .iter()
                    .zip(d)
                    .filter(|(_, n)| **n != 0)
                    .map(|(u, n)| {
                        if *n == 1 {
                            u.to_string()
                        } else {
                            format!("{u}^{n}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                out.push_str(&format!("println!(\"{name} = {{}} {units}\", {v});\n"));
            }
            _ => return Err(error("expected let NAME = EXPR or print NAME".into())),
        }
    }
    out.push_str("}\n");
    Ok(out)
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    let [_, mode, path] = args.as_slice() else {
        return Err("usage: kinetheorix check|emit FILE.phy".into());
    };
    let code = compile(&fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?)?;
    match mode.as_str() {
        "check" => println!("dimensions OK"),
        "emit" => print!("{code}"),
        _ => return Err("expected check or emit".into()),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fall() {
        let r = compile(include_str!("../examples/fall.phy")).unwrap();
        assert!(r.contains("kg m^2 s^-2"));
        assert!(r.contains("kg m s^-2"))
    }
    #[test]
    fn precedence() {
        assert!(compile("let x = m + m / s * s").is_ok());
        assert!(compile("let x = m + m * s").is_err())
    }
    #[test]
    fn diagnostics() {
        assert!(
            compile("# bad\nlet x = m + s")
                .unwrap_err()
                .starts_with("line 2: incompatible")
        )
    }
    #[test]
    fn invalid() {
        for s in [
            "let m = 1",
            "let x =",
            "let x = 1 *",
            "print missing",
            "let x = NaN",
            "let x = m s",
            "let x = 2\nlet x = 3",
        ] {
            assert!(compile(s).is_err(), "{s}")
        }
    }
}
