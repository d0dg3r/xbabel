use xbabel_matrix::prepare_restore_session;

#[test]
fn prepare_restore_session_requires_mxid_device_and_token() {
    let ok = prepare_restore_session(
        "https://matrix.example.test",
        "@joe:example.test",
        "XBABELDEV1",
        "syt_token",
    )
    .expect("ok");
    assert_eq!(ok.user_id, "@joe:example.test");
    assert_eq!(ok.device_id, "XBABELDEV1");

    let err = prepare_restore_session(
        "https://matrix.example.test",
        "joe",
        "XBABELDEV1",
        "syt_token",
    )
    .expect_err("bad mxid");
    assert!(err.contains("MXID"), "{err}");
}

#[test]
fn a_matrix_homeserver_takes_plain_http_only_on_this_machine() {
    let err = prepare_restore_session(
        "http://matrix.example.test",
        "@joe:example.test",
        "XBABELDEV1",
        "syt_token",
    )
    .expect_err("plain http to another machine");
    assert_eq!(err, xbabel_core::web_credentials::PLAIN_HTTP_REFUSED);
    prepare_restore_session("http://127.0.0.1:8008", "@joe:example.test", "DEV", "syt")
        .expect("loopback");
}
