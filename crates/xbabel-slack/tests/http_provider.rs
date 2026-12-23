use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;
use xbabel_core::{AccountId, ChatProvider, MessagePart, SessionHealth};
use xbabel_slack::SlackHttpChatProvider;

fn serve_once(body: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let payload = body.to_string();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    format!("http://127.0.0.1:{port}")
}

#[test]
fn http_provider_session_health_uses_auth_test() {
    let base =
        serve_once(r#"{"ok":true,"team":"Example","user":"joe","team_id":"T1","user_id":"U1"}"#);
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);
    assert_eq!(provider.session_health(), SessionHealth::Connected);
}

#[test]
fn http_provider_auth_test_ok_without_user_id_is_offline() {
    let base = serve_once(r#"{"ok":true,"team":"Example","user":"joe","team_id":"T1"}"#);
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);
    assert_eq!(provider.session_health(), SessionHealth::Offline);
}

#[test]
fn http_provider_auth_identity_keeps_slack_missing_scope_code() {
    let base = serve_once(r#"{"ok":false,"error":"missing_scope"}"#);
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);
    let err = provider
        .auth_identity()
        .expect_err("missing_scope must fail identity");
    assert_eq!(err.message, "missing_scope");
    assert_ne!(err.message, "auth.test failed");
}

#[test]
fn http_provider_list_keeps_im_and_private_drops_public() {
    use xbabel_core::ConversationKind;
    let base = serve_list_then_users(
        r#"{"ok":true,"channels":[
          {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","unread_count_display":1},
          {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true,"unread_count_display":0},
          {"id":"C9","name":"general","is_im":false,"is_mpim":false,"is_private":false}
        ]}"#,
    );
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);
    let list = provider.list_conversations().expect("list");
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].kind, ConversationKind::Direct);
    assert_eq!(list[1].kind, ConversationKind::Group);
    assert!(list.iter().all(|c| c.id != "C9"));
}

#[test]
fn fenced_body_on_slack_conversation_arrives_as_code_block() {
    let base = serve_once(
        r#"{"ok":true,"messages":[{"ts":"1.0","text":"Look\n```rust\nfn main() {}\n```\nnow"}]}"#,
    );
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines[0].body, "Look\nnow");
    assert_eq!(
        lines[0].parts,
        vec![MessagePart::CodeBlock {
            source: "fn main() {}".into(),
            language: Some("rust".into()),
        }]
    );
}

#[test]
fn plain_body_on_slack_conversation_gains_no_code_block() {
    let base = serve_once(r#"{"ok":true,"messages":[{"ts":"2.0","text":"use `let` here"}]}"#);
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines[0].body, "use `let` here");
    assert!(lines[0].parts.is_empty());
}

fn serve_list_then_users(list_body: &str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let list_body = list_body.to_string();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = if request.contains("/users.list") {
                r#"{"ok":true,"members":[],"response_metadata":{"next_cursor":""}}"#.to_string()
            } else {
                list_body.clone()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    format!("http://127.0.0.1:{port}")
}

fn serve_counting(body: &str) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let hits = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    let payload = body.to_string();
    let hits_thread = hits.clone();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            hits_thread.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    (format!("http://127.0.0.1:{port}"), hits)
}

#[test]
fn http_provider_refuses_app_level_token_before_list_call() {
    let (base, hits) = serve_counting(
        r#"{"ok":true,"channels":[{"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","unread_count_display":0}]}"#,
    );
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xapp-level".into(), base);
    let err = provider
        .list_conversations()
        .expect_err("app-level token must be refused");
    assert!(!err.message.is_empty());
    thread::sleep(Duration::from_millis(40));
    assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[test]
fn http_provider_refuses_bot_token_before_list_call() {
    let (base, hits) = serve_counting(
        r#"{"ok":true,"channels":[{"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","unread_count_display":0}]}"#,
    );
    let provider = SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxb-bot".into(), base);
    let err = provider
        .list_conversations()
        .expect_err("bot token must be refused");
    assert!(!err.message.is_empty());
    thread::sleep(Duration::from_millis(40));
    assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[test]
fn http_provider_refuses_rotated_token_before_list_call() {
    let (base, hits) = serve_counting(
        r#"{"ok":true,"channels":[{"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","unread_count_display":0}]}"#,
    );
    let provider = SlackHttpChatProvider::new(
        AccountId("slack-1".into()),
        "xoxe.xoxp-rotated".into(),
        base,
    );
    let err = provider
        .list_conversations()
        .expect_err("rotated token must be refused");
    assert!(!err.message.is_empty());
    thread::sleep(Duration::from_millis(40));
    assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 0);
}

#[test]
fn slack_history_reports_the_message_ts_as_epoch_seconds() {
    let base = serve_once(r#"{"ok":true,"messages":[{"ts":"2.0","text":"use `let` here"}]}"#);
    let provider =
        SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base);
    provider.latest_messages("D1").expect("history");

    assert_eq!(provider.latest_message_epoch_secs("D1"), Some(2));
}
