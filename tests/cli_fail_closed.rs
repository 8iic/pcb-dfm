use std::{fs, path::PathBuf, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn unfinished_commands_never_succeed_or_overwrite_report() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("pcb-dfm-test-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    let output = dir.join("report.json");
    fs::write(&output, "existing").unwrap();
    let binary = env!("CARGO_BIN_EXE_pcb-dfm");
    let check = Command::new(binary).arg("check").arg(&dir)
        .arg("--rules").arg(root.join("rules/default.toml"))
        .arg("--output").arg(&output).output().unwrap();
    assert_eq!(check.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&check.stderr).contains("NOT_IMPLEMENTED"));
    assert_eq!(fs::read_to_string(&output).unwrap(), "existing");
    for cmd in ["smt", "info"] {
        let result = Command::new(binary).arg(cmd).arg(&dir).output().unwrap();
        assert_eq!(result.status.code(), Some(4));
    }
    let bad = Command::new(binary).arg("check").arg(dir.join("missing")).output().unwrap();
    assert_eq!(bad.status.code(), Some(3));
    fs::remove_dir_all(dir).unwrap();
}
