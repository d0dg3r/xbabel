//! assets/trouter.js run in node against a made-up registrar (see tests/trouter.test.mjs).
use std::process::Command;

#[test]
fn trouter_reconnects_only_when_registration_renewal_fails() {
    let path = format!("{}/tests/trouter.test.mjs", env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("node")
        .args(["--test", &path])
        .output()
        .expect("node runs the trouter worker tests");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
