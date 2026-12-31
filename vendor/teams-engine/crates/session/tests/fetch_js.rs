//! assets/fetch.js run in node against a made-up Teams web page (see tests/fetch_js/).
use std::process::Command;

fn passes(script: &str) {
    let path = format!("{}/tests/fetch_js/{script}", env!("CARGO_MANIFEST_DIR"));
    let output = Command::new("node")
        .arg(path)
        .output()
        .expect("node runs the acquire script");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn teams_web_asking_to_sign_in_again_is_answered_as_a_sign_in_request() {
    passes("teams_asks_to_sign_in.mjs");
}

#[test]
fn teams_web_interaction_required_is_answered_as_a_sign_in_request() {
    passes("teams_interaction_required.mjs");
}

#[test]
fn interaction_required_says_microsoft_wants_the_user() {
    passes("interaction_required_wants_the_user.mjs");
}

#[test]
fn login_error_does_not_say_microsoft_wants_the_user() {
    passes("login_error_does_not_want_the_user.mjs");
}

#[test]
fn microsofts_refusal_keeps_its_reason_when_teams_web_also_asks_to_sign_in() {
    passes("refusal_keeps_its_words.mjs");
}

#[test]
fn a_refresh_token_teams_web_dropped_still_ends_in_a_sign_in_request() {
    passes("teams_dropped_its_refresh_token.mjs");
}

#[test]
fn a_signed_in_user_without_a_refresh_token_waits_for_teams_web() {
    passes("teams_renews_its_tokens_itself.mjs");
}
