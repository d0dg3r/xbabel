use serde_json::json;
use xbabel_core::{AccountId, ChatProvider, ContextKind, MessagePart, SessionHealth};
use xbabel_plugin::{FakePluginTransport, IpcChatProvider};

#[test]
fn fake_transport_load_more_stays_empty_when_there_is_no_older_page() {
    let transport = FakePluginTransport::default();
    let provider = IpcChatProvider::new(
        AccountId("plugin-1".into()),
        ContextKind::Work,
        Box::new(transport),
    );

    let more = provider
        .load_more_conversations()
        .expect("one-shot load-more");

    assert!(more.is_empty());
}

#[test]
fn fake_transport_health_and_list_round_trip() {
    let mut transport = FakePluginTransport::default();
    transport.script("session.health", Ok(json!({ "status": "connected" })));
    transport.script(
        "chat.list_conversations",
        Ok(json!([{
            "id": "p1",
            "title": "Plugin Ada",
            "kind": "direct",
            "unread_count": 1,
            "latest_line": "hi",
            "context": "work"
        }])),
    );

    let provider = IpcChatProvider::new(
        AccountId("plugin-1".into()),
        ContextKind::Work,
        Box::new(transport),
    );
    assert_eq!(provider.session_health(), SessionHealth::Connected);
    let list = provider.list_conversations().expect("list");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].title, "Plugin Ada");
    assert_eq!(list[0].unread_count, 1);
}

#[test]
fn fake_transport_messages_send_and_mark_read() {
    let mut transport = FakePluginTransport::default();
    transport.script(
        "chat.latest_messages",
        Ok(json!([{ "id": "m1", "body": "hello" }])),
    );
    transport.script("chat.mark_read", Ok(json!({})));
    transport.script("chat.send_text", Ok(json!({})));

    let mut provider = IpcChatProvider::new(
        AccountId("plugin-1".into()),
        ContextKind::Work,
        Box::new(transport),
    );
    let lines = provider.latest_messages("p1").expect("messages");
    assert_eq!(lines[0].body, "hello");
    provider.mark_read("p1").expect("mark");
    provider.send_text("p1", "pong").expect("send");
}

#[test]
fn fenced_body_on_plugin_conversation_arrives_as_code_block() {
    let mut transport = FakePluginTransport::default();
    transport.script(
        "chat.latest_messages",
        Ok(json!([{
            "id": "m1",
            "body": "Look\n```rust\nfn main() {}\n```\nnow"
        }])),
    );

    let provider = IpcChatProvider::new(
        AccountId("plugin-1".into()),
        ContextKind::Work,
        Box::new(transport),
    );
    let lines = provider.latest_messages("p1").expect("messages");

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
fn plain_body_on_plugin_conversation_gains_no_code_block() {
    let mut transport = FakePluginTransport::default();
    transport.script(
        "chat.latest_messages",
        Ok(json!([{ "id": "m2", "body": "use `let` here" }])),
    );

    let provider = IpcChatProvider::new(
        AccountId("plugin-1".into()),
        ContextKind::Work,
        Box::new(transport),
    );
    let lines = provider.latest_messages("p1").expect("messages");

    assert_eq!(lines[0].body, "use `let` here");
    assert!(lines[0].parts.is_empty());
}

#[test]
fn a_plugin_row_may_name_a_mention_and_a_missing_field_means_none() {
    let mut transport = FakePluginTransport::default();
    transport.script(
        "chat.list_conversations",
        Ok(json!([
            { "id": "asked", "title": "A", "kind": "group", "unread_count": 1, "mentioned": true },
            { "id": "plain", "title": "B", "kind": "group", "unread_count": 1 }
        ])),
    );
    let provider = IpcChatProvider::new(
        AccountId("plugin-1".into()),
        ContextKind::Work,
        Box::new(transport),
    );
    provider.list_conversations().expect("list");
    assert_eq!(provider.mentioned_rows(), ["asked"]);
}
