//! Slack markup read as text on the **Hub**: the latest line in the list and the open stream.

use super::*;

const SENT: &str = "<@UADA>: <https://example.com/a|the notes> &amp; more";

fn serve_slack(text: &'static str) -> String {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = payload(&request, text).to_string();
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    base
}

/// One Direct, whose latest line comes from `conversations.info`, and one Group, whose latest
/// line comes from history.
fn payload(request: &str, text: &str) -> serde_json::Value {
    use serde_json::json;
    let message = json!({ "ts": "1700000001.000100", "user": "UADA", "text": text });
    if request.contains("/auth.test") {
        json!({ "ok": true, "team": "Example", "team_id": "T1", "user_id": "USELF" })
    } else if request.contains("/users.conversations") {
        json!({ "ok": true, "channels": [
            { "id": "D1", "name": "ada", "is_im": true, "is_private": true, "user": "UADA",
              "updated": 1_700_000_002_000_i64 },
            { "id": "G1", "name": "ops", "is_private": true, "updated": 1_700_000_001_000_i64 },
        ] })
    } else if request.contains("/users.list") {
        json!({ "ok": true, "members": [{ "id": "UADA", "profile": { "display_name": "Ada" } }] })
    } else if request.contains("/conversations.info") && request.contains("channel=D1") {
        json!({ "ok": true, "channel": { "unread_count_display": 1, "latest": message } })
    } else if request.contains("/conversations.info") {
        json!({ "ok": true, "channel": { "last_read": "1700000000.000100" } })
    } else if request.contains("/conversations.history") {
        json!({ "ok": true, "messages": [message] })
    } else {
        json!({ "ok": true })
    }
}

fn slack_hub_serving(text: &'static str) -> HubController {
    let (mut hub, account_id) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack(text);
    hub.set_slack_api_base(&api_base);
    hub.attach_blocking_chat_provider(Box::new(xbabel_slack::SlackHttpChatProvider::with_context(
        account_id,
        "xoxp-token".into(),
        api_base,
        ContextKind::Work,
    )));
    hub.refresh_live_inbox_at(12);
    wait_until(&mut hub, |hub| {
        hub.apply_background_inbox_refresh(12);
        [HubSection::Chats, HubSection::Groups]
            .iter()
            .all(|&section| !preview(hub, section).is_empty())
    });
    hub
}

fn wait_until(hub: &mut HubController, mut done: impl FnMut(&mut HubController) -> bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while !done(hub) {
        assert!(std::time::Instant::now() < deadline, "Slack did not answer");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// The latest line of the one Slack row in `section`, empty until it has one.
fn preview(hub: &HubController, section: HubSection) -> String {
    let rows = match section {
        HubSection::Groups => hub.group_list_rows(),
        _ => hub.chat_list_rows(),
    };
    rows.first()
        .map_or_else(String::new, |row| row.preview.clone())
}

#[test]
fn a_slack_direct_latest_line_reads_as_text_with_the_link_label_only() {
    let hub = slack_hub_serving(SENT);

    assert_eq!(preview(&hub, HubSection::Chats), "@Ada: the notes & more");
}

#[test]
fn a_slack_group_latest_line_reads_as_text_with_the_link_label_only() {
    let hub = slack_hub_serving(SENT);

    assert_eq!(preview(&hub, HubSection::Groups), "@Ada: the notes & more");
}

#[test]
fn a_typed_code_tag_stays_visible_in_the_slack_latest_line() {
    let hub = slack_hub_serving("write &lt;code&gt;x&lt;/code&gt; here");

    assert_eq!(
        preview(&hub, HubSection::Chats),
        "write <code>x</code> here"
    );
}

#[test]
fn opening_a_slack_conversation_shows_the_text_read() {
    let mut hub = slack_hub_serving(SENT);
    hub.set_section(HubSection::Chats);

    hub.open_conversation("D1").expect("open");
    wait_until(&mut hub, |hub| {
        hub.refresh_stream(12);
        hub.poll_open_history();
        hub.open_thread().is_some_and(|open| !open.lines.is_empty())
    });

    let stream = hub.prepared_stream().expect("prepared stream");
    let message = &stream.messages[0];
    assert_eq!(message.body, "@Ada: the notes & more");
    assert_eq!(&message.body[message.links[0].range.clone()], "the notes");
    assert_eq!(message.links[0].target, "https://example.com/a");
}

#[test]
fn a_sent_code_tag_shows_as_text_in_the_slack_stream_at_once() {
    let mut hub = slack_hub_serving(SENT);
    hub.set_section(HubSection::Chats);
    hub.open_conversation("D1").expect("open");
    wait_until(&mut hub, |hub| {
        hub.refresh_stream(12);
        hub.poll_open_history();
        hub.open_thread().is_some_and(|open| !open.lines.is_empty())
    });

    hub.send_open_text("D1", "<code>x</code>").expect("send");

    let sent = hub
        .open_thread()
        .and_then(|open| open.lines.last())
        .expect("sent line");
    assert_eq!(sent.body, "<code>x</code>");
    assert!(sent.parts.is_empty());
}

#[test]
fn a_sent_code_tag_stays_text_when_the_slack_provider_sends_at_once() {
    let (mut hub, account_id) = boot_slack_hub(ContextKind::Work);
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: account_id.clone(),
        health: SessionHealth::Connected,
        conversations: Ok(vec![ConversationSummary {
            id: "D1".into(),
            account_id,
            context: ContextKind::Work,
            kind: xbabel_core::ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation("D1").expect("open");

    hub.send_open_text("D1", "<code>x</code>").expect("send");

    let sent = hub
        .open_thread()
        .and_then(|open| open.lines.last())
        .expect("sent line");
    assert_eq!(sent.body, "<code>x</code>");
    assert!(sent.parts.is_empty());
}
