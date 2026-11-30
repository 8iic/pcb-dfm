use std::{path::PathBuf, process::Command};
fn run(name:&str)->std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_pcb-dfm")).arg("polygonize").arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(name)).output().unwrap()
}
#[test]
fn real_gerber_rect_flash_area_and_location(){
    let out=run("minimal-cam");
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    let j:serde_json::Value=serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(j["analysis_status"],"not_run");
    assert_eq!(j["layers"][0]["twice_area_nm2"],"1200000000000");
    let vertices=j["layers"][0]["contours_nm"][0].as_array().unwrap();
    assert!(vertices.contains(&serde_json::json!([500000,700000])));
    assert!(vertices.contains(&serde_json::json!([1500000,1300000])));
}
#[test]
fn gerber_dark_clear_dark_area(){
    let out=run("polarity-cam");
    assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));
    let j:serde_json::Value=serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(j["layers"][0]["twice_area_nm2"],"26000000000000");
    assert_eq!(j["layers"][0]["exposures"],3);
    assert_eq!(j["layers"][0]["contours_nm"].as_array().unwrap().len(),3);
}
#[test]
fn unsupported_stroke_fails_without_report(){
    let out=run("unsupported-cam");
    assert_eq!(out.status.code(),Some(3));
    assert!(out.stdout.is_empty());
}
