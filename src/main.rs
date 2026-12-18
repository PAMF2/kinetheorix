use std::{collections::HashMap, env, fs, process::ExitCode};

mod units;
use units::{BASE, DERIVED, Dim, format_dim};
type Symbols = HashMap<String, Quantity>;

mod algebra;
mod ast;
mod challenge;
mod experiment;
mod modules;
mod noether;
mod simulation;
mod theorems;
type Quantity = (Dim, String);
mod dynamics;
mod physlean;
mod proof;
mod vectors;
mod wave;
fn symbols(one: &str) -> Symbols {
    let mut vars = Symbols::new();
    for (i, name) in BASE.iter().enumerate() {
        let mut d = [0; 7];
        d[i] = 1;
        vars.insert(name.to_string(), (d, one.into()));
    }
    for &(name, d) in DERIVED {
        vars.insert(name.into(), (d, one.into()));
    }
    vars
}
fn valid_name(name: &str, vars: &Symbols) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && !matches!(name, "let" | "print" | "symbol" | "prove")
        && !vars.contains_key(name)
        && name.parse::<f64>().is_err()
}
fn compile(source: &str) -> Result<String, String> {
    let mut vars = symbols("1.0f64");
    let mut out = String::from("#![allow(unused_parens,unused_variables)]\nfn main(){\n");
    for (i, line) in source.trim_start_matches('\u{feff}').lines().enumerate() {
        let words = crate::ast::lex(line);
        let error = |msg: String| format!("line {}: {msg}", i + 1);
        match words.as_slice() {
            [] => continue,
            ["let", name, "=", rhs @ ..] => {
                let name = *name;
                if !valid_name(name, &vars) {
                    return Err(error(format!("invalid or duplicate name {name}")));
                }
                let (d, code) = ast::emit(rhs, &vars, ast::Mode::Numeric).map_err(error)?;
                out.push_str(&format!("let v{i}: f64 = {code};\nassert!(v{i}.is_finite(), \"non-finite value at line {}\");\n",i+1));
                vars.insert(name.into(), (d, format!("v{i}")));
            }
            ["print", name] => {
                let (d, v) = vars
                    .get(*name)
                    .ok_or_else(|| error(format!("unknown quantity {name}")))?;
                let units = format_dim(*d);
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
    if args.len() == 2 && matches!(args[1].as_str(), "--help" | "-h") {
        println!(
            "Kinetheorix {}\n\nchallenge [ID [SOLUTION.phy]]   List, inspect or prove a fixed goal\ncheck FILE.phy                  Check dimensions only\nemit FILE.phy                   Generate Rust\nlean FILE.phy                   Inspect Lean source\nphyslean FILE.phy               Export model dimensions to PhysLean\nprove FILE.phy                  Check with Lean 4\nderive FILE.phy                 Differentiate along the flow\nsimulate FILE.phy SCENARIO.txt  Write a numerical trajectory as CSV\nexperiment FILE.phy DATA.csv    Analyze measurements (- reads stdin)\n\nExamples:\n  kinetheorix experiment examples/michelson.phy data/morley.csv\n  kinetheorix simulate examples/projectile.phy scenarios/air.txt\n  kinetheorix prove examples/mechanics.phy",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }
    if args.get(1).is_some_and(|arg| arg == "challenge") {
        match &args[2..] {
            [] => {
                for (id, _) in challenge::PROBLEMS {
                    println!("{id}");
                }
            }
            [id] => print!("{}", challenge::statement(id)?),
            [id, flag] if flag == "--lean" => print!("{}", challenge::render(id, None)?),
            [id, file] | [id, file, _] => {
                let proof = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                let lean = challenge::compile(id, &proof)?;
                match args.get(4).map(String::as_str) {
                    Some("--lean") => print!("{lean}"),
                    None => return proof::verify(&lean),
                    _ => return Err("expected --lean".into()),
                }
            }
            _ => return Err("usage: challenge [ID [SOLUTION.phy]]".into()),
        }
        return Ok(());
    }
    if let [_, mode, path, data] = args.as_slice()
        && mode == "experiment"
    {
        let src = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let lab = experiment::parse(&src)?;
        let summary = if data == "-" {
            lab.analyze(std::io::stdin().lock())?
        } else {
            let f = fs::File::open(data).map_err(|e| format!("{data}: {e}"))?;
            lab.analyze(std::io::BufReader::new(f))?
        };
        print!("{summary}");
        return Ok(());
    }
    if let [_, mode, path, scenario] = args.as_slice()
        && mode == "simulate"
    {
        let source = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let text = fs::read_to_string(scenario).map_err(|e| format!("{scenario}: {e}"))?;
        let model = dynamics::parse(source.trim_start_matches('\u{feff}'))?;
        return simulation::run(
            &model,
            &text,
            &mut std::io::BufWriter::new(std::io::stdout().lock()),
        );
    }
    let [_, mode, path] = args.as_slice() else {
        return Err("usage: kinetheorix check|emit|derive|lean|physlean|prove FILE.phy or simulate FILE.phy SCENARIO.txt or experiment FILE.phy DATA.csv".into());
    };
    let source = modules::load(path)?;
    if mode == "check"
        && source
            .trim_start_matches('\u{feff}')
            .lines()
            .any(|s| s.split_whitespace().next() == Some("input"))
    {
        experiment::parse(&source)?;
        println!("experiment dimensions OK");
        return Ok(());
    }
    if mode == "physlean" {
        let model = dynamics::parse(&source)?;
        print!("{}", physlean::export(&model));
        return Ok(());
    }
    if mode == "derive" {
        let model = dynamics::parse(&source)?;
        print!("{}{}", model.derivation, algebra::derive(&model)?);
        return Ok(());
    }
    if matches!(mode.as_str(), "lean" | "prove") {
        let theorem = proof::translate(&source)?;
        if mode == "lean" {
            print!("{theorem}");
            return Ok(());
        }
        return proof::verify(&theorem);
    }
    if mode == "check"
        && source.trim_start_matches('\u{feff}').lines().any(|l| {
            matches!(
                l.split_whitespace().next(),
                Some(
                    "theorem"
                        | "state"
                        | "symbol"
                        | "wave_ring"
                        | "vector2"
                        | "vector3"
                        | "tensor2"
                        | "tensor3"
                        | "real"
                        | "prove"
                        | "assume"
                        | "conserve"
                )
            )
        })
    {
        if source
            .lines()
            .any(|l| l.split_whitespace().next() == Some("observe"))
        {
            dynamics::parse(&source)?;
        } else {
            proof::translate(&source)?;
        }
        println!("dimensions OK (proof not checked)");
        return Ok(());
    }
    let code = compile(&source)?;
    match mode.as_str() {
        "check" => println!("dimensions OK"),
        "emit" => print!("{code}"),
        _ => return Err("expected check, emit, derive, simulate, lean or prove".into()),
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
    fn derived_units() {
        for (unit, formula) in [
            ("Hz", "1 / s"),
            ("N", "kg * m / s / s"),
            ("Pa", "N / m / m"),
            ("J", "N * m"),
            ("W", "J / s"),
            ("C", "A * s"),
            ("V", "W / A"),
            ("ohm", "V / A"),
            ("T", "N / A / m"),
            ("F", "C / V"),
        ] {
            compile(&format!("let result = {unit} + {formula}")).unwrap();
        }
        assert!(compile("let x = mol + cd").is_err());
    }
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
