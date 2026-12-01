use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;
use xbabel_slack::{SlackOauthPkce, exchange_slack_oauth_code};

#[test]
fn slack_oauth_authorize_url_includes_user_scope_and_pkce_challenge() {
    let pkce = SlackOauthPkce::generate("client-abc", "http://127.0.0.1:9/callback");
    let url = pkce.authorize_url();
    assert!(url.contains("client_id=client-abc"));
    assert!(url.contains("user_scope="));
    assert!(url.contains("im%3Aread") || url.contains("im:read"));
    assert!(url.contains("code_challenge="));
    assert!(url.contains("code_challenge_method=S256"));
    assert!(url.contains("redirect_uri="));
    assert!(!pkce.verifier.is_empty());
    assert!(!pkce.state.is_empty());
}

#[test]
fn exchange_slack_oauth_code_reads_authed_user_token() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let body = r#"{"ok":true,"authed_user":{"id":"U1","access_token":"xoxp-user"},"team":{"id":"T1","name":"Example"}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    let tokens = exchange_slack_oauth_code(
        &format!("http://127.0.0.1:{port}/oauth.v2.access"),
        "cid",
        "csecret",
        "code-1",
        "http://127.0.0.1:9/callback",
        "verifier",
    )
    .expect("exchange");
    assert_eq!(tokens.access_token, "xoxp-user");
    assert_eq!(tokens.team_id, "T1");
    assert_eq!(tokens.user_id, "U1");
}
