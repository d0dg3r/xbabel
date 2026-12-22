//! Slack open-stream history: sender names, own lines, bots, and file placeholders.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use xbabel_core::{AccountId, ChatProvider};
use xbabel_slack::SlackHttpChatProvider;

struct MockSlack {
    base: String,
    requests: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

fn mock_slack(handler: impl Fn(&str) -> String + Send + 'static) -> MockSlack {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = std::sync::Arc::clone(&requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]).into_owned();
            seen.lock().expect("requests").push(request.clone());
            let payload = handler(&request);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    MockSlack { base, requests }
}

fn provider(server: &MockSlack) -> SlackHttpChatProvider {
    SlackHttpChatProvider::new(
        AccountId("slack-1".into()),
        "xoxp-test".into(),
        server.base.clone(),
    )
}

fn auth_ok() -> String {
    r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#.into()
}

fn users_list_ada_and_self() -> String {
    r#"{"ok":true,"members":[
      {"id":"UADA","profile":{"display_name":"Ada"}},
      {"id":"USELF","profile":{"display_name":"Self"}}
    ],"response_metadata":{"next_cursor":""}}"#
        .into()
}

fn im_list() -> String {
    r#"{"ok":true,"channels":[
      {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
    ],"response_metadata":{"next_cursor":""}}"#
        .into()
}

fn history_from_ada() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"2.0","user":"UADA","text":"hello"}
    ]}"#
    .into()
}

fn serve_listed_history(history: fn() -> String) -> MockSlack {
    mock_slack(move |request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            im_list()
        } else if request.contains("/users.list") {
            users_list_ada_and_self()
        } else if request.contains("/conversations.history") {
            history()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    })
}

#[test]
fn history_maps_user_to_the_cached_display_name() {
    let server = serve_listed_history(history_from_ada);
    let provider = provider(&server);
    provider.list_conversations().expect("list");

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines[0].sender_name.as_deref(), Some("Ada"));
}

fn history_from_self() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"3.0","user":"USELF","text":"mine"}
    ]}"#
    .into()
}

#[test]
fn history_sets_from_self_when_user_equals_the_stored_slack_user_id() {
    let server = serve_listed_history(history_from_self);
    let provider = provider(&server);
    provider.list_conversations().expect("list");

    let lines = provider.latest_messages("D1").expect("history");

    assert!(lines[0].from_self);
}

fn history_from_named_bot() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"4.0","username":"Ops Bot","text":"build green","bot_id":"B1"}
    ]}"#
    .into()
}

#[test]
fn history_uses_message_username_when_there_is_no_user() {
    let server = serve_listed_history(history_from_named_bot);
    let provider = provider(&server);
    provider.list_conversations().expect("list");

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines[0].sender_name.as_deref(), Some("Ops Bot"));
}

fn history_from_unnamed_bot() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"5.0","text":"webhook","bot_id":"B2"}
    ]}"#
    .into()
}

#[test]
fn history_uses_bot_when_there_is_no_user_and_no_username() {
    let server = serve_listed_history(history_from_unnamed_bot);
    let provider = provider(&server);
    provider.list_conversations().expect("list");

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines[0].sender_name.as_deref(), Some("Bot"));
}

fn history_file_without_text() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"6.0","user":"UADA","text":"","files":[{"id":"F1","name":"notes.pdf"}]}
    ]}"#
    .into()
}

#[test]
fn history_file_without_text_uses_the_stable_file_placeholder() {
    let server = serve_listed_history(history_file_without_text);
    let provider = provider(&server);
    provider.list_conversations().expect("list");

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines[0].body, xbabel_slack::SLACK_FILE_LATEST_LINE);
}

#[test]
fn mark_read_posts_conversations_mark() {
    let server = mock_slack(|request| {
        if request.contains("/conversations.mark") {
            r#"{"ok":true}"#.into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let mut provider = provider(&server);

    provider.mark_read("D1").expect("mark");

    let requests = server.requests.lock().expect("requests").clone();
    assert!(
        requests.iter().any(
            |request| request.contains("/conversations.mark") && request.contains("channel=D1")
        ),
        "mark-read must post conversations.mark for the Conversation"
    );
}
