//! A mock Slack Web API for the integration tests.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use xbabel_core::AccountId;
use xbabel_slack::SlackHttpChatProvider;

/// A Slack Web API that answers each request from `answer` and keeps what it was asked.
pub fn serve(
    answer: impl Fn(&str) -> String + Send + 'static,
) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]).into_owned();
            let payload = answer(&request);
            seen.lock().expect("requests").push(request);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    (base, requests)
}

pub fn provider(base: String) -> SlackHttpChatProvider {
    SlackHttpChatProvider::new(AccountId("slack-1".into()), "xoxp-test".into(), base)
}
