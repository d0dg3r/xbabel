//! A live Slack **Account** runs behind the blocking-Provider worker on every attach path
//! (ADR-0038).

use super::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A mock Slack Web API: one direct **Conversation**, `slow` paths answer after `delay`.
struct MockSlack {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
}

fn mock_slack(slow: &'static str, delay: Duration) -> MockSlack {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let seen = Arc::clone(&seen);
            thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let read = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..read]).into_owned();
                let path = request.split_whitespace().nth(1).unwrap_or("").to_string();
                seen.lock().expect("requests").push(path.clone());
                if !slow.is_empty() && path.contains(slow) {
                    thread::sleep(delay);
                }
                let payload = mock_payload(&path);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                    payload.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            });
        }
    });
    MockSlack { base, requests }
}

fn mock_payload(path: &str) -> &'static str {
    if path.contains("/auth.test") {
        r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
    } else if path.contains("/users.conversations") {
        r#"{"ok":true,"channels":[{"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000}],"response_metadata":{"next_cursor":""}}"#
    } else if path.contains("/users.list") {
        r#"{"ok":true,"members":[{"id":"UADA","profile":{"display_name":"Ada"}}],"response_metadata":{"next_cursor":""}}"#
    } else if path.contains("/conversations.info") {
        r#"{"ok":true,"channel":{"id":"D1","unread_count_display":3,"latest":{"ts":"1700000002.000100","text":"hi","user":"UADA"}}}"#
    } else if path.contains("/conversations.history") {
        r#"{"ok":true,"messages":[{"ts":"1700000002.000100","user":"UADA","text":"hi"}]}"#
    } else if path.contains("/conversations.mark") || path.contains("/chat.postMessage") {
        r#"{"ok":true}"#
    } else {
        r#"{"ok":false,"error":"unknown_method"}"#
    }
}

fn tick_until(hub: &mut HubController, what: &str, done: impl Fn(&HubController) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        hub.take_slack_boot_probes();
        hub.refresh_stream(12);
        hub.poll_chat_actions();
        hub.poll_open_history();
        if done(hub) {
            return;
        }
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Boot restore of the stored classic token, as after a restart.
fn restored_hub(server: &MockSlack) -> (HubController, AccountId) {
    let (mut hub, account_id) = boot_slack_hub(ContextKind::Work);
    hub.set_slack_api_base(&server.base);
    hub.restore_persisted_slack_accounts().expect("restore");
    tick_until(&mut hub, "boot probe", |hub| {
        hub.slack_boot_probes.is_empty()
    });
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    (hub, account_id)
}

fn open_bodies(hub: &HubController) -> Vec<String> {
    hub.open_thread()
        .map(|thread| thread.lines.iter().map(|line| line.body.clone()).collect())
        .unwrap_or_default()
}

fn posted(server: &MockSlack) -> bool {
    let requests = server.requests.lock().expect("requests");
    requests
        .iter()
        .any(|path| path.contains("chat.postMessage"))
}

#[test]
fn a_restored_slack_account_sends_through_its_worker() {
    let server = mock_slack("", Duration::ZERO);
    let (mut hub, _) = restored_hub(&server);
    hub.open_conversation("D1").expect("open");
    tick_until(&mut hub, "history", |hub| !open_bodies(hub).is_empty());

    hub.send_conversation_text("D1", "pong").expect("send");
    tick_until(&mut hub, "post", |_| posted(&server));

    let line = hub.open_thread().expect("open").lines.last().expect("line");
    assert!(!hub.pending_message_offers_retry(&line.id));
}

#[test]
fn a_send_goes_out_while_slack_inbox_enrichment_still_hangs() {
    let server = mock_slack("conversations.info", Duration::from_secs(3));
    let (mut hub, _) = restored_hub(&server);
    hub.refresh_live_inbox_at(12);
    tick_until(&mut hub, "memberships", |hub| {
        !hub.visible_conversations().is_empty()
    });
    hub.open_conversation("D1").expect("open");
    tick_until(&mut hub, "history", |hub| !open_bodies(hub).is_empty());
    tick_until(&mut hub, "enrichment", |_| {
        let requests = server.requests.lock().expect("requests");
        requests
            .iter()
            .any(|path| path.contains("conversations.info"))
    });

    let sent_at = Instant::now();
    hub.send_conversation_text("D1", "pong").expect("send");
    tick_until(&mut hub, "post", |_| posted(&server));

    assert!(sent_at.elapsed() < Duration::from_millis(1500));
}
