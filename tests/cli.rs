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
    std::fs::remove_dir(dir).unwrap();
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
        "line 3: incompatible dimensions [0, 1, 0] and [0, 0, 1] [kg,m,s]"
    );
}
