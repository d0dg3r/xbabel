use serde_json::json;
use xbabel_core::{AccountId, ChatProvider, SessionHealth};
use xbabel_plugin::{FakePluginTransport, IpcChatProvider};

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

    let provider = IpcChatProvider::new(AccountId("plugin-1".into()), Box::new(transport));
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

    let mut provider = IpcChatProvider::new(AccountId("plugin-1".into()), Box::new(transport));
    let lines = provider.latest_messages("p1").expect("messages");
    assert_eq!(lines[0].body, "hello");
    provider.mark_read("p1").expect("mark");
    provider.send_text("p1", "pong").expect("send");
}
