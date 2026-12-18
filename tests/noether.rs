use std::{fs, process::Command};
fn run(mode: &str, name: &str) -> String {
    let result = Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
        .args([mode, name])
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
#[test]
fn point_symmetries_generate_charges_and_apply_the_library() {
    for (file, charge) in [
        ("examples/noether_rotation.phy", "-mass*vx*y + mass*vy*x"),
        ("examples/noether_translation.phy", "mass*vx + mass*vy"),
    ] {
        let s = run("derive", file);
        assert!(s.contains("delta L = 0") && s.contains(charge) && s.contains("dQ/dt = 0"));
        let lean = run("lean", file);
        assert!(
            lean.contains("Kinetheorix.noether")
                && lean.contains("have symmetry")
                && !lean.contains("sorry")
        );
    }
}
#[test]
fn unequal_stiffness_breaks_rotation_before_proof_generation() {
    let out = Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
        .args(["lean", "benchmarks/broken_rotation.phy"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("broken symmetry: delta L = -mass*omega^2*x*y")
    )
}
#[test]
fn reject_malformed_variations() {
    let path = std::env::temp_dir().join(format!("ktx-bad-symmetry-{}.phy", std::process::id()));
    let src = include_str!("../examples/noether_rotation.phy");
    for bad in [
        src.replace("symmetry x = -y", "symmetry x = vx"),
        src.replace("symmetry y = x", "symmetry y = 1"),
        src.replace("x vx, y vy", "x vx, y vx"),
        src.replace("x vx, y vy", "x vx"),
        src.replace("symmetry x", "symmetry vx"),
        src.replace("rate vx = -", "rate vx = "),
    ] {
        fs::write(&path, bad).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
            .arg("check")
            .arg(&path)
            .output()
            .unwrap();
        assert!(!out.status.success());
    }
    fs::remove_file(path).unwrap()
}
#[test]
fn tensor_and_vector_contractions() {
    for model in ["examples/rotating_tensor.phy", "examples/precession.phy"] {
        let result = run("derive", model);
        assert!(result.contains("dQ/dt = 0") && !result.contains("KtxInternal"));
    }
}
#[test]
fn export_si_order() {
    let text = run("physlean", "examples/noether_rotation.phy");
    assert!(text.contains("si_result : SI := (1, 2, -1, 0, 0, 0, 0)"));
    assert!(text.contains("import PhysicsLib.Units"));
}
#[test]
fn coupled_system_keeps_energy() {
    assert!(run("derive", "examples/coupled_energy.phy").contains("dQ/dt = 0 [kg m^2 s^-3]"));
}
