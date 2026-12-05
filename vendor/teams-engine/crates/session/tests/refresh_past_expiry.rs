use std::process::Command;

#[test]
fn a_refresh_token_past_its_cached_expiry_still_renews_a_stale_access_token() {
    let script = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/refresh_past_expiry.mjs"
    );
    let output = Command::new("node")
        .arg(script)
        .output()
        .expect("node runs the acquire script");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
