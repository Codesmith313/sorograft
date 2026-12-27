//! End-to-end: the binary on the committed example fixtures.

use std::process::Command;

fn sorograft(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_sorograft"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn safe_upgrade_exits_0() {
    let (code, out) = sorograft(&[
        "check",
        "fixtures/vault-v1.wasm",
        "fixtures/vault-v2-safe.wasm",
    ]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("compatible"), "{out}");
}

#[test]
fn breaking_upgrade_exits_1_and_names_the_field() {
    let (code, out) = sorograft(&[
        "check",
        "fixtures/vault-v1.wasm",
        "fixtures/vault-v2-breaking.wasm",
        "-f",
        "json",
    ]);
    assert_eq!(code, 1);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["verdict"], "breaking");
    assert!(v["findings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["rule"] == "SG102" && f["subject"] == "Config.cap"));
}

#[test]
fn missing_file_exits_2() {
    let (code, _) = sorograft(&["check", "nope.wasm", "fixtures/vault-v1.wasm"]);
    assert_eq!(code, 2);
}
