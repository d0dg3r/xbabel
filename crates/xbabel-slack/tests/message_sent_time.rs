//! The sent time of a Slack line is the whole seconds of its `ts`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use xbabel_core::{AccountId, ChatProvider};
use xbabel_slack::SlackHttpChatProvider;

fn serve_history(history: &'static str) -> SlackHttpChatProvider {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = if request.contains("/conversations.history") {
                history
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base)
}

#[test]
fn a_line_carries_the_time_of_its_ts() {
    let provider = serve_history(
        r#"{"ok":true,"messages":[{"ts":"1793788350.000100","username":"Ada","text":"hi"}]}"#,
    );

    let lines = provider.latest_messages("D1").expect("history");

    assert_eq!(lines[0].sent_epoch_secs, Some(1_793_788_350));
}
