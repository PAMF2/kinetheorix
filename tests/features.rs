use std::process::{Command, Output};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
        .args(args)
        .output()
        .unwrap()
}
fn ok(args: &[&str]) -> String {
    let output = run(args);
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
#[test]
fn algebra_and_dynamics_share_powers() {
    assert!(ok(&["lean", "examples/spring.phy"]).contains(".fun_pow 2"));
    assert!(ok(&["derive", "examples/spring.phy"]).contains("dQ/dt = 0 [kg m^2 s^-3]"));
    assert!(ok(&["check", "examples/spring.phy"]).contains("proof not checked"));
}
#[test]
fn residuals_explain_failed_candidates() {
    assert!(ok(&["derive", "examples/anisotropic.phy"]).contains("-omega^2*x*y"));
    assert!(ok(&["derive", "examples/wrong_energy.phy"]).contains("-gravity*mass*speed"));
}
#[test]
fn autonomous_lagrangian() {
    let report = ok(&["derive", "examples/lagrange.phy"]);
    assert!(report.contains("p = mass*v"));
    assert!(report.contains("Euler-Lagrange residual = 0"));
    assert!(report.contains("dQ/dt = 0"));
    let lean = ok(&["lean", "examples/lagrange.phy"]);
    assert!(lean.contains("HasDerivAt") && !lean.contains("sorry"));
}
#[test]
fn trajectory_matches_exact_solution() {
    let csv = ok(&["simulate", "examples/lagrange.phy", "scenarios/spring.txt"]);
    assert_eq!(csv.lines().count(), 1002);
    for line in csv.lines().skip(1) {
        let row: Vec<f64> = line.split(',').map(|n| n.parse().unwrap()).collect();
        assert!((row[1] - row[0].cos()).abs() < 1e-9);
        assert!((row[2] + row[0].sin()).abs() < 1e-9);
        assert!((row[3] - 1.).abs() < 2e-11)
    }
}
#[test]
fn compact_syntax_compiles() {
    let code = ok(&["emit", "examples/compact.phy"]);
    assert!(code.contains(".sqrt()") && code.contains(".cos()"));
}

#[test]
fn multiple_theorems() {
    let lean = ok(&["lean", "examples/mechanics.phy"]);
    assert_eq!(lean.matches("#print axioms").count(), 2);
    assert!(lean.contains(":= ktx_difference"));
}
#[test]
fn real_measurements() {
    let out = ok(&["experiment", "examples/michelson.phy", "data/morley.csv"]);
    assert!(out.contains("observations = 100"));
    let mean: f64 = out
        .lines()
        .nth(1)
        .unwrap()
        .split_whitespace()
        .nth(2)
        .unwrap()
        .parse()
        .unwrap();
    assert!((mean - 299852400.).abs() < 0.00001);
}
#[test]
fn observations_are_not_proofs() {
    ok(&["check", "examples/cooling.phy"]);
    assert!(!run(&["lean", "examples/cooling.phy"]).status.success());
    let csv = ok(&["simulate", "examples/cooling.phy", "scenarios/cooling.txt"]);
    let final_t: f64 = csv
        .lines()
        .last()
        .unwrap()
        .split(',')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    assert!((final_t - (293.15 + 60. * (-6.0_f64).exp())).abs() < 1e-8)
}
#[test]
fn projectile_in_vacuum() {
    let csv = ok(&[
        "simulate",
        "examples/projectile.phy",
        "scenarios/vacuum.txt",
    ]);
    for line in csv.lines().skip(1) {
        let mut row = line.split(',').map(|x| x.parse::<f64>().unwrap());
        let t = row.next().unwrap();
        assert!((row.next().unwrap() - (30. * t - 4.905 * t * t)).abs() < 1e-9);
    }
}
