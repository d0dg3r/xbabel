//! Slack open Conversation: background latest-page refresh.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};
use xbabel_core::{AccountId, ChatProvider};
use xbabel_slack::SlackHttpChatProvider;

struct MockSlack {
    base: String,
}

fn mock_slack(handler: impl Fn(&str) -> String + Send + 'static) -> MockSlack {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]).into_owned();
            let payload = handler(&request);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    MockSlack { base }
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

fn users_list_ada() -> String {
    r#"{"ok":true,"members":[
      {"id":"UADA","profile":{"display_name":"Ada"}},
      {"id":"USELF","profile":{"display_name":"Self"}}
    ],"response_metadata":{"next_cursor":""}}"#
        .into()
}

fn fifty_newest_first() -> String {
    let mut messages = Vec::new();
    for n in (1..=50).rev() {
        messages.push(format!(
            r#"{{"ts":"17000000{n:02}.000100","user":"UADA","text":"line-{n}"}}"#
        ));
    }
    format!(r#"{{"ok":true,"messages":[{}]}}"#, messages.join(","))
}

fn delayed_history_server() -> MockSlack {
    mock_slack(|request| {
        if request.contains("/conversations.history") {
            thread::sleep(Duration::from_millis(150));
            r#"{"ok":true,"messages":[
              {"ts":"2.0","user":"UADA","text":"hello"}
            ]}"#
            .into()
        } else if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.list") {
            users_list_ada()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    })
}

fn fifty_line_history_server() -> MockSlack {
    mock_slack(|request| {
        if request.contains("/conversations.history") {
            fifty_newest_first()
        } else if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.list") {
            users_list_ada()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    })
}

#[test]
fn begin_background_latest_messages_returns_before_history_finishes() {
    let server = delayed_history_server();
    let provider = provider(&server);

    let started = Instant::now();
    assert!(provider.begin_background_latest_messages("D1"));
    assert!(
        started.elapsed() < Duration::from_millis(100),
        "begin must return before Slack history finishes"
    );
}

#[test]
fn take_background_latest_messages_returns_the_newest_fifty_lines() {
    let server = fifty_line_history_server();
    let provider = provider(&server);

    assert!(provider.begin_background_latest_messages("D1"));
    let deadline = Instant::now() + Duration::from_secs(5);
    let (conversation_id, loaded) = loop {
        if let Some(result) = provider.take_background_latest_messages() {
            break result;
        }
        if Instant::now() > deadline {
            panic!("background latest-page refresh did not finish");
        }
        thread::sleep(Duration::from_millis(10));
    };
    let lines = loaded.expect("history");
    assert_eq!(conversation_id, "D1");
    assert_eq!(lines.len(), 50);
    assert_eq!(lines[0].body, "line-1");
    assert_eq!(lines[49].body, "line-50");
}
