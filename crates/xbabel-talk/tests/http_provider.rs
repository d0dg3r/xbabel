use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;
use xbabel_core::{AccountId, ChatProvider, ConversationKind, MessagePart, SessionHealth};
use xbabel_talk::TalkHttpChatProvider;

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
fn http_provider_session_health_uses_room_list() {
    let base = serve_once(r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[]}}"#);
    let provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");
    assert_eq!(provider.session_health(), SessionHealth::Connected);
}

#[test]
fn http_provider_list_keeps_type_1_and_2_drops_public() {
    let base = serve_once(
        r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
          {"token":"tok1","name":"Ada","type":1,"unreadMessages":2,"lastMessage":{"message":"hi"}},
          {"token":"tok2","name":"Ops","type":2,"unreadMessages":0,"lastMessage":{"message":"deployed"}},
          {"token":"tok3","name":"Public Lobby","type":3,"unreadMessages":0},
          {"token":"tok4","name":"Changelog","type":4,"unreadMessages":0}
        ]}}"#,
    );
    let provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");
    let list = provider.list_conversations().expect("list");
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].kind, ConversationKind::Direct);
    assert_eq!(list[0].id, "tok1");
    assert_eq!(list[1].kind, ConversationKind::Group);
    assert!(list.iter().all(|c| c.id != "tok3" && c.id != "tok4"));
}

#[test]
fn http_provider_latest_messages_maps_chat_history() {
    let base = serve_once(
        r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
          {"id":42,"message":"newer","actorDisplayName":"Ada"},
          {"id":41,"message":"older","actorDisplayName":"Bob"}
        ]}}"#,
    );
    let provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");
    let lines = provider.latest_messages("tok1").expect("history");
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].body, "older");
    assert_eq!(lines[0].id, "41");
    assert_eq!(lines[1].body, "newer");
}

#[test]
fn http_provider_send_text_posts_message() {
    let base = serve_once(r#"{"ocs":{"meta":{"status":"ok","statuscode":201},"data":{}}}"#);
    let mut provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");
    provider.send_text("tok1", "hello hub").expect("send");
}

#[test]
fn http_provider_mark_read_posts_read_marker() {
    let base = serve_once(r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[]}}"#);
    let mut provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");
    provider.mark_read("tok1").expect("mark read");
}

#[test]
fn fenced_body_on_talk_conversation_arrives_as_code_block() {
    let base = serve_once(
        r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
          {"id":7,"message":"Look\n```rust\nfn main() {}\n```\nnow"}
        ]}}"#,
    );
    let provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");

    let lines = provider.latest_messages("tok1").expect("history");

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
fn plain_body_on_talk_conversation_gains_no_code_block() {
    let base = serve_once(
        r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
          {"id":8,"message":"use `let` here"}
        ]}}"#,
    );
    let provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");

    let lines = provider.latest_messages("tok1").expect("history");

    assert_eq!(lines[0].body, "use `let` here");
    assert!(lines[0].parts.is_empty());
}

#[test]
fn talk_sends_its_app_password_only_over_https_or_to_this_machine() {
    use xbabel_core::ChatProvider;
    let provider = xbabel_talk::TalkHttpChatProvider::new(
        xbabel_core::AccountId("talk-1".into()),
        "http://cloud.example.org",
        "joe",
        "app-password",
    );
    let err = provider.list_conversations().expect_err("refused");
    assert_eq!(
        err.message,
        xbabel_core::web_credentials::PLAIN_HTTP_REFUSED
    );
}

#[test]
fn a_room_that_mentions_the_user_is_named_and_a_mention_of_everybody_is_not() {
    let base = serve_once(
        r#"{"ocs":{"meta":{"status":"ok","statuscode":200},"data":[
          {"token":"me","name":"A","type":2,"unreadMessages":2,"unreadMention":true,"unreadMentionDirect":true},
          {"token":"all","name":"B","type":2,"unreadMessages":2,"unreadMention":true,"unreadMentionDirect":false},
          {"token":"old","name":"C","type":2,"unreadMessages":2,"unreadMention":true},
          {"token":"none","name":"D","type":2,"unreadMessages":2}
        ]}}"#,
    );
    let provider =
        TalkHttpChatProvider::new(AccountId("talk-1".into()), base, "joe", "app-password");
    // The fake server answers once: the names come from the list itself.
    provider.list_conversations().expect("list");
    assert_eq!(provider.mentioned_rows(), ["me", "old"]);
}
