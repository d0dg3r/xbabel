//! Diagnostics keep code and host, and the Chromium key store is pinned (audit B9, B12).

use xbabel_core::diagnostics::{
    DiagnosticEvent, DiagnosticLevel, install_capture, record, redact_text,
};

#[test]
fn a_diagnostic_message_keeps_the_host_of_a_url_and_drops_path_and_query() {
    assert_eq!(
        redact_text(
            "GET https://graph.microsoft.com/v1.0/users?$filter=emailAddress eq 'x' failed"
        ),
        "GET https://graph.microsoft.com/… eq 'x' failed"
    );
    assert_eq!(
        redact_text("talk GET http://cloud.example.org:8080/ocs/v2.php/apps/spreed HTTP 500"),
        "talk GET http://cloud.example.org:8080/… HTTP 500"
    );
}

#[test]
fn a_diagnostic_message_masks_email_addresses() {
    assert_eq!(
        redact_text("no person for ada.lovelace@example.org in the directory"),
        "no person for <email> in the directory"
    );
}

#[test]
fn a_recorded_line_is_redacted() {
    let capture = install_capture();
    record(DiagnosticEvent {
        level: DiagnosticLevel::Warn,
        subsystem: "xbabel_teams",
        message: "fetch https://teams.cloud.microsoft/api/chats?user=ada@example.org broke"
            .to_string(),
        code: Some("fetch_break".to_string()),
        provider: None,
        account: None,
        host: None,
    });
    let lines = capture.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].ends_with("\"fetch https://teams.cloud.microsoft/… broke\" code=fetch_break"),
        "{}",
        lines[0]
    );
}

#[test]
fn the_log_bridge_passes_only_the_hubs_and_the_teams_engines_crates() {
    use xbabel_core::diagnostics::log_target_kept;
    for kept in [
        "xbabel_teams::session",
        "session",
        "chatsvc::poll",
        "calling",
    ] {
        assert!(log_target_kept(kept), "{kept}");
    }
    for dropped in [
        "hyper::client",
        "reqwest::connect",
        "rustls::conn",
        "matrix_sdk",
    ] {
        assert!(!log_target_kept(dropped), "{dropped}");
    }
}

#[test]
fn the_chromium_password_store_follows_the_desktop() {
    use xbabel_core::chromium_password_store;
    assert_eq!(chromium_password_store(Some("KDE"), Some("6")), "kwallet6");
    assert_eq!(chromium_password_store(Some("KDE"), Some("5")), "kwallet5");
    assert_eq!(
        chromium_password_store(Some("GNOME"), None),
        "gnome-libsecret"
    );
    assert_eq!(
        chromium_password_store(Some("sway"), None),
        "gnome-libsecret"
    );
    assert_eq!(chromium_password_store(None, None), "gnome-libsecret");
}
