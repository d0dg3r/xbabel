//! Sorting the Chats list reads the Slack activity time the Provider already holds.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use xbabel_core::{AccountId, ChatProvider};
use xbabel_slack::SlackHttpChatProvider;

/// Fixture Slack Web API: answers `users.conversations` with `list_body` and counts
/// `conversations.history` requests.
struct FixtureServer {
    base: String,
    history_requests: Arc<AtomicUsize>,
}

fn fixture_server(list_body: &str) -> FixtureServer {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let history_requests = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&history_requests);
    let list_body = list_body.to_string();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = if request.contains("/conversations.history") {
                counter.fetch_add(1, Ordering::SeqCst);
                r#"{"ok":true,"messages":[{"ts":"1700000000.000100","text":"hi"}]}"#.to_string()
            } else if request.contains("/users.conversations") {
                list_body.clone()
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[],"response_metadata":{"next_cursor":""}}"#.into()
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#.to_string()
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    FixtureServer {
        base,
        history_requests,
    }
}

fn provider(server: &FixtureServer) -> SlackHttpChatProvider {
    SlackHttpChatProvider::new(
        AccountId("slack-1".into()),
        "xoxp-test".into(),
        server.base.clone(),
    )
}

#[test]
fn sorting_a_listed_slack_account_sends_no_history_request() {
    let server = fixture_server(
        r#"{"ok":true,"channels":[
          {"id":"D1","name":"ada","is_im":true,"is_private":true,"user":"UADA","updated":1678229664302},
          {"id":"G1","name":"ops","is_private":true}
        ]}"#,
    );
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");
    for conversation in &listed {
        let _ = provider.latest_message_epoch_secs(&conversation.id);
    }

    assert_eq!(server.history_requests.load(Ordering::SeqCst), 0);
}

#[test]
fn slack_list_row_update_time_is_the_conversation_activity_time() {
    // Slack's conversation object carries `updated` in epoch milliseconds.
    let server = fixture_server(
        r#"{"ok":true,"channels":[
          {"id":"D1","name":"ada","is_im":true,"is_private":true,"user":"UADA","updated":1678229664302}
        ]}"#,
    );
    let provider = provider(&server);

    provider.list_conversations().expect("list");

    assert_eq!(
        provider.latest_message_epoch_secs("D1"),
        Some(1_678_229_664)
    );
}

#[test]
fn slack_conversation_with_no_known_time_has_none_and_stays_listed() {
    let server = fixture_server(
        r#"{"ok":true,"channels":[
          {"id":"G1","name":"ops","is_private":true}
        ]}"#,
    );
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");

    assert_eq!(provider.latest_message_epoch_secs("G1"), None);
    assert!(listed.iter().any(|c| c.id == "G1"));
}
