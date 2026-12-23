//! Who wrote a Talk line and when, from recorded Spreed answers.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use xbabel_core::{AccountId, ChatLine, ChatProvider};
use xbabel_talk::TalkHttpChatProvider;

/// A recorded chat page, newest first as Spreed sends it.
const CHAT: &str = r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
  {"id":43,"actorType":"users","actorId":"ben","actorDisplayName":"","timestamp":1793788470,"message":"third"},
  {"id":42,"actorType":"users","actorId":"joe","actorDisplayName":"Joe Example","timestamp":1793788410,"message":"second"},
  {"id":41,"actorType":"users","actorId":"ada","actorDisplayName":"Ada Example","timestamp":1793788350,"message":"first"}
]}}"#;

const SIGNED_IN: &str = r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":{"id":"joe"}}}"#;

/// A bridged guest whose nick equals the signed-in user's id.
const BRIDGED: &str = r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
  {"id":44,"actorType":"bridged","actorId":"joe","actorDisplayName":"joe","message":"relayed"}
]}}"#;

fn history() -> Vec<ChatLine> {
    history_of(CHAT)
}

/// The history of one **Conversation**, oldest first, for the user who signs in as `joe@example.test`.
fn history_of(chat: &'static str) -> Vec<ChatLine> {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 8192];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = if request.starts_with("GET /ocs/v2.php/cloud/user") {
                SIGNED_IN
            } else {
                chat
            };
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
        }
    });
    TalkHttpChatProvider::new(
        AccountId("talk-1".into()),
        base,
        "joe@example.test",
        "app-password",
    )
    .latest_messages("tok1")
    .expect("history")
}

#[test]
fn a_talk_line_carries_the_actor_id_and_display_name() {
    let lines = history();

    assert_eq!(lines[0].sender_id.as_deref(), Some("ada"));
    assert_eq!(lines[0].sender_name.as_deref(), Some("Ada Example"));
}

#[test]
fn a_talk_actor_without_a_display_name_is_named_by_id() {
    assert_eq!(history()[2].sender_name.as_deref(), Some("ben"));
}

#[test]
fn only_the_signed_in_actors_talk_line_is_marked_own() {
    let own: Vec<bool> = history().iter().map(|line| line.from_self).collect();

    assert_eq!(own, [false, true, false]);
}

#[test]
fn a_talk_line_carries_the_stored_timestamp() {
    assert_eq!(history()[0].sent_epoch_secs, Some(1_793_788_350));
}

#[test]
fn an_actor_that_is_no_user_never_counts_as_own() {
    assert!(!history_of(BRIDGED)[0].from_self);
}
