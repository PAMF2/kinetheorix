use std::process::Command;

#[test]
fn fall_compiles_to_a_working_native_program() {
    let compiler = env!("CARGO_BIN_EXE_kinetheorix");
    let emitted = Command::new(compiler)
        .args(["emit", "examples/fall.phy"])
        .output()
        .unwrap();
    assert!(
        emitted.status.success(),
        "{}",
        String::from_utf8_lossy(&emitted.stderr)
    );

    let dir = std::env::temp_dir().join(format!("kinetheorix-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let source = dir.join("fall.rs");
    let binary = dir.join(format!("fall{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&source, emitted.stdout).unwrap();
    let status = Command::new("rustc")
        .arg(&source)
        .arg("-o")
        .arg(&binary)
        .status()
        .unwrap();
    assert!(status.success());
    let run = Command::new(&binary).output().unwrap();
    std::fs::remove_file(&binary).unwrap();
    std::fs::remove_file(&source).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
    assert!(run.status.success());
    assert_eq!(
        String::from_utf8(run.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "speed = 29.43 m s^-1",
            "force = 19.62 kg m s^-2",
            "energy = 866.1249 kg m^2 s^-2"
        ]
    );
}

#[test]
fn invalid_input_never_emits_partial_code() {
    let result = Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
        .args(["emit", "examples/invalid.phy"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert_eq!(
        String::from_utf8(result.stderr).unwrap().trim(),
        "line 3: incompatible dimensions m and s"
    );
}
#[test]
fn physics_examples_match_reference_values() {
    let cases: &[(&str, &str, f64, &str)] = &[
        ("circuits", "power", 48_f64, "kg m^2 s^-3"),
        ("gas", "pressure", 249420_f64, "kg m^-1 s^-2"),
        ("waves", "wavelength", 0.686_f64, "m"),
        ("fluid", "pressure", 98100_f64, "kg m^-1 s^-2"),
        ("photon", "energy", 3.313035075e-19_f64, "kg m^2 s^-2"),
        ("gravity", "acceleration", 9.819973426224687_f64, "m s^-2"),
        ("light", "illuminance", 25_f64, "m^-2 cd"),
        ("heat", "heat", 41840_f64, "kg m^2 s^-2"),
    ];
    let dir = std::env::temp_dir().join(format!("physics-suite-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let mut suite = String::from("fn main(){\n");
    for &(id, _, _, _) in cases {
        let result = Command::new(env!("CARGO_BIN_EXE_kinetheorix"))
            .arg("emit")
            .arg(format!("examples/{id}.phy"))
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{id}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        std::fs::write(dir.join(format!("{id}.rs")), result.stdout).unwrap();
        suite.push_str(&format!("{id}::run();\n"));
    }
    suite.push_str("}\n");
    for &(id, _, _, _) in cases {
        suite.push_str(&format!("mod {id};\n"));
        let path = dir.join(format!("{id}.rs"));
        use std::io::Write;
        writeln!(
            std::fs::OpenOptions::new().append(true).open(path).unwrap(),
            "pub fn run(){{main()}}"
        )
        .unwrap();
    }
    std::fs::write(dir.join("suite.rs"), suite).unwrap();
    let binary = dir.join(format!("suite{}", std::env::consts::EXE_SUFFIX));
    assert!(
        Command::new("rustc")
            .arg(dir.join("suite.rs"))
            .arg("-o")
            .arg(&binary)
            .status()
            .unwrap()
            .success()
    );
    let run = Command::new(binary).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap();
    assert_eq!(stdout.lines().count(), cases.len());
    for (line, &(id, name, expected, unit)) in stdout.lines().zip(cases) {
        let value = line
            .strip_prefix(&format!("{name} = "))
            .unwrap()
            .strip_suffix(&format!(" {unit}"))
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert!((value / expected - 1.0).abs() < 1e-10, "{id}: {value}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
