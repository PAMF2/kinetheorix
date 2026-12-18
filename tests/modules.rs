use std::{fs, process::Command};

#[test]
fn imported_bounds_have_typed_parameters_and_axiom_reports() {
    let out = Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
        .args(["lean", "examples/total_energy.phy"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let src = String::from_utf8(out.stdout).unwrap();
    assert_eq!(src.matches("#print axioms ").count(), 2);
    assert!(src.contains("q_velocity : Real"));
    assert!(src.contains(":= ktx_kineticNonnegative"));
    assert!(src.contains("linarith"));
}
#[test]
fn imported_modules_are_deduplicated_and_cycles_fail() {
    let dir = std::env::temp_dir().join(format!("ktx-modules-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let run = |text: &str| {
        fs::write(dir.join("root.phy"), text).unwrap();
        Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
            .arg("lean")
            .arg(dir.join("root.phy"))
            .output()
            .unwrap()
    };
    let body = "theorem reflexive\nsymbol x=m\nprove x==x\nend\n";
    fs::write(dir.join("base.phy"), body).unwrap();
    let ok = run(
        "import base\nimport base\ntheorem child\nsymbol x=m\nuse reflexive x\nprove x==x\nend",
    );
    assert!(ok.status.success());
    assert_eq!(
        String::from_utf8(ok.stdout)
            .unwrap()
            .matches("theorem ktx_reflexive ")
            .count(),
        1
    );
    for bad in [
        "import ../base",
        "import missing",
        "import base\ntheorem child\nsymbol t=s\nuse reflexive t\nprove t==t\nend",
        "theorem bad\nsymbol x=m\nprove x<=1*s\nend",
        "theorem bad\nsymbol x=m\nprove x==x by sorry\nend",
    ] {
        let output = run(bad);
        assert!(
            !output.status.success() && output.stdout.is_empty(),
            "{bad}"
        );
    }
    fs::write(dir.join("base.phy"), format!("import root\n{body}")).unwrap();
    let cycle = run("import base\ntheorem child\nprove 1==1\nend");
    assert!(
        String::from_utf8(cycle.stderr)
            .unwrap()
            .contains("cyclic import")
    );
    fs::remove_dir_all(dir).unwrap()
}
