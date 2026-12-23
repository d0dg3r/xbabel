//! A Matrix session prints without its access token (local-attack-surface 04, audit B10).

use xbabel_matrix::MatrixRestoreSession;

#[test]
fn a_matrix_restore_session_prints_without_its_access_token() {
    let session = MatrixRestoreSession {
        homeserver_url: "https://matrix.example.org".into(),
        user_id: "@alice:example.org".into(),
        device_id: "DEVICE".into(),
        access_token: "syt_secret_token".into(),
    };
    let shown = format!("{session:?}");
    assert!(!shown.contains("syt_secret_token"), "{shown}");
    assert!(shown.contains("@alice:example.org"), "{shown}");
}
