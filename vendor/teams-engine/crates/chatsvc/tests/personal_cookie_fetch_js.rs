//! assets/personal_cookie_fetch.js run in node on a made-up Personal page
//! (see tests/personal_cookie_fetch.test.mjs).
use std::process::Command;

#[test]
fn the_personal_page_script_picks_the_token_and_keeps_the_limit() {
    let path = format!(
        "{}/tests/personal_cookie_fetch.test.mjs",
        env!("CARGO_MANIFEST_DIR")
    );
    let output = Command::new("node")
        .args(["--test", &path])
        .output()
        .expect("node runs the personal page script tests");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
