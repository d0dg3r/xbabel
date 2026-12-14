use super::*;

#[test]
fn add_plugin_account_attaches_ipc_chat_provider_and_merges_inbox() {
    use serde_json::json;
    use xbabel_core::{ContextFilter, ProviderKind};
    use xbabel_plugin::FakePluginTransport;
    use xbabel_store::{InMemorySecretStore, load_config};

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let mut transport = FakePluginTransport::default();
    transport.script("session.health", Ok(json!({ "status": "connected" })));
    transport.script(
        "chat.list_conversations",
        Ok(json!([{
            "id": "plug-1",
            "title": "Plugin Ada",
            "kind": "direct",
            "unread_count": 2,
            "latest_line": "yo",
            "context": "work"
        }])),
    );
    transport.script(
        "chat.latest_messages",
        Ok(json!([{ "id": "m1", "body": "from plugin" }])),
    );
    transport.script("chat.mark_read", Ok(json!({})));
    transport.script("chat.send_text", Ok(json!({})));

    let plugin_id = hub
        .add_plugin_account(
            "Work Bridge",
            "/opt/xbabel/plugins/fake-chat",
            &[],
            ContextKind::Work,
            Some(Box::new(transport)),
        )
        .expect("add plugin");

    let saved = std::fs::read_to_string(&cfg_path).expect("read");
    assert!(!saved.to_ascii_lowercase().contains("token"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.plugin_accounts.len(), 1);
    assert_eq!(reloaded.plugin_accounts[0].id, plugin_id);
    assert_eq!(
        reloaded.plugin_accounts[0].command,
        "/opt/xbabel/plugins/fake-chat"
    );
    assert!(
        reloaded
            .accounts
            .iter()
            .any(|a| matches!(a.provider, ProviderKind::ExternalPlugin(_)))
    );

    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Plugin Ada");
    hub.open_conversation("plug-1").expect("open");
    hub.settle_open_history();
    assert_eq!(hub.open_thread().unwrap().lines[0].body, "from plugin");
    assert_eq!(hub.visible_conversations()[0].unread_count, 0);
    hub.send_conversation_text("plug-1", "pong").expect("send");
    assert_eq!(
        hub.open_thread().unwrap().lines.last().unwrap().body,
        "pong"
    );

    hub.set_context_filter(ContextFilter::Personal);
    assert!(hub.visible_conversations().is_empty());
}

#[test]
fn plugin_list_error_leaves_cached_conversations_intact() {
    use serde_json::{Value, json};
    use std::cell::Cell;
    use xbabel_core::ProviderError;
    use xbabel_plugin::PluginTransport;
    use xbabel_store::InMemorySecretStore;

    struct ListThenFail {
        lists: Cell<u32>,
    }

    impl PluginTransport for ListThenFail {
        fn call(&mut self, method: &str, _params: Value) -> Result<Value, ProviderError> {
            match method {
                "session.health" => Ok(json!({ "status": "connected" })),
                "chat.list_conversations" => {
                    let n = self.lists.get();
                    self.lists.set(n + 1);
                    if n == 0 {
                        Ok(json!([{
                            "id": "keep-me",
                            "title": "Keep Me",
                            "kind": "direct",
                            "unread_count": 1,
                            "latest_line": "ok",
                            "context": "work"
                        }]))
                    } else {
                        Err(ProviderError::new("plugin list down"))
                    }
                }
                other => Err(ProviderError::new(format!("unexpected {other}"))),
            }
        }
    }

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_plugin_account(
        "Bridge",
        "/opt/xbabel/plugins/fake-chat",
        &[],
        ContextKind::Work,
        Some(Box::new(ListThenFail {
            lists: Cell::new(0),
        })),
    )
    .expect("add");
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
    hub.refresh_live_inbox();
    assert_eq!(hub.chat_error(), Some("plugin list down"));
    assert_eq!(hub.visible_conversations()[0].title, "Keep Me");
}

#[test]
fn plugin_send_failure_marks_the_message_not_sent_and_keeps_list() {
    use serde_json::{Value, json};
    use xbabel_core::ProviderError;
    use xbabel_plugin::PluginTransport;
    use xbabel_store::InMemorySecretStore;

    struct SendFailTransport;

    impl PluginTransport for SendFailTransport {
        fn call(&mut self, method: &str, _params: Value) -> Result<Value, ProviderError> {
            match method {
                "session.health" => Ok(json!({ "status": "connected" })),
                "chat.list_conversations" => Ok(json!([{
                    "id": "c1",
                    "title": "Ada",
                    "kind": "direct",
                    "unread_count": 0,
                    "latest_line": "hi",
                    "context": "work"
                }])),
                "chat.latest_messages" => Ok(json!([{ "id": "m1", "body": "hi" }])),
                "chat.mark_read" => Ok(json!({})),
                "chat.send_text" => Err(ProviderError::new("plugin send down")),
                other => Err(ProviderError::new(format!("unexpected {other}"))),
            }
        }
    }

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_plugin_account(
        "Bridge",
        "/opt/xbabel/plugins/fake-chat",
        &[],
        ContextKind::Work,
        Some(Box::new(SendFailTransport)),
    )
    .expect("add");
    hub.refresh_live_inbox();
    hub.open_conversation("c1").expect("open");
    hub.settle_open_history();
    hub.send_conversation_text("c1", "nope")
        .expect("send starts on the worker");
    for _ in 0..2500 {
        if hub.poll_chat_actions() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let lines = hub.open_thread().unwrap().lines.clone();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].body, "nope");
    assert_eq!(
        hub.pending_mark(&lines[1].id),
        Some(crate::controller::chats::PendingMark::NotSent)
    );
    assert_eq!(hub.visible_conversations()[0].title, "Ada");
}

#[test]
fn add_plugin_account_without_transport_spawns_stdio_from_command() {
    use xbabel_store::InMemorySecretStore;

    let script = r#"
import json, sys
while True:
    line = sys.stdin.readline()
    if not line:
        break
    req = json.loads(line)
    method = req["method"]
    if method == "session.health":
        result = {"status": "connected"}
    elif method == "chat.list_conversations":
        result = [{
            "id": "stdio-1",
            "title": "Stdio Ada",
            "kind": "direct",
            "unread_count": 0,
            "latest_line": "hi",
            "context": "work"
        }]
    else:
        result = {}
    sys.stdout.write(json.dumps({"jsonrpc":"2.0","id":req["id"],"result":result})+"\n")
    sys.stdout.flush()
"#;
    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_plugin_account(
        "Stdio Bridge",
        "python3",
        &["-c".to_string(), script.to_string()],
        ContextKind::Work,
        None,
    )
    .expect("add");
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Stdio Ada");
}

#[test]
fn add_plugin_account_spawn_failure_returns_error() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let err = hub
        .add_plugin_account(
            "Missing",
            "/no/such/xbabel-plugin-binary",
            &[],
            ContextKind::Work,
            None,
        )
        .expect_err("spawn must fail");
    assert!(
        err.to_string().contains("plugin spawn") || err.to_string().contains("No such"),
        "unexpected error: {err}"
    );
}

#[test]
fn set_plugin_account_enabled_persists_toggle() {
    use xbabel_plugin::FakePluginTransport;
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let plugin_id = hub
        .add_plugin_account(
            "Bridge",
            "/opt/xbabel/plugins/fake-chat",
            &[],
            ContextKind::Work,
            Some(Box::new(FakePluginTransport::default())),
        )
        .expect("add");
    hub.set_plugin_account_enabled(&plugin_id, false)
        .expect("disable");
    assert!(!hub.config().plugin_accounts[0].enabled);
    let reloaded = xbabel_store::load_config(&cfg_path).expect("reload");
    assert!(!reloaded.plugin_accounts[0].enabled);
    hub.set_plugin_account_enabled(&plugin_id, true)
        .expect("enable");
    assert!(hub.config().plugin_accounts[0].enabled);
}
