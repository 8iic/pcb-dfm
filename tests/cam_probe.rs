use std::{fs, path::PathBuf, process::Command, time::{SystemTime, UNIX_EPOCH}};
#[test]
fn simple_gerber_probe_never_claims_analysis() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let result = Command::new(env!("CARGO_BIN_EXE_pcb-dfm")).arg("probe").arg(root.join("fixtures/minimal-cam")).output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let value: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(value["analysis_status"], "not_run");
    assert_eq!(value["input_files"], 1);
    assert_eq!(value["parsed_layers"], 1);
}
#[test]
fn unrecognized_or_empty_directory_fails() {
    let dir = std::env::temp_dir().join(format!("dfm-probe-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    let bin = env!("CARGO_BIN_EXE_pcb-dfm");
    assert_eq!(Command::new(bin).arg("probe").arg(&dir).status().unwrap().code(), Some(3));
    fs::write(dir.join("ignored.txt"), "unknown").unwrap();
    assert_eq!(Command::new(bin).arg("probe").arg(&dir).status().unwrap().code(), Some(3));
    fs::remove_dir_all(dir).unwrap();
}
