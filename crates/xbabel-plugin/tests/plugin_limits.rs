//! Plugins run with a minimal environment and limits (audit B11).

use serde_json::json;
use xbabel_core::{AccountId, ChatProvider, ContextKind};
use xbabel_plugin::{
    FakePluginTransport, IpcChatProvider, PluginTransport, StdioPluginTransport,
    spawn_stdio_transport,
};

fn sh(script: &str) -> Vec<String> {
    vec!["-c".to_string(), script.to_string()]
}

#[test]
fn a_plugin_sees_no_session_bus_but_keeps_its_path() {
    // SAFETY: this test binary sets the variable once before it spawns anything.
    unsafe { std::env::set_var("DBUS_SESSION_BUS_ADDRESS", "unix:path=/run/user/1000/bus") };
    let mut transport = spawn_stdio_transport(
        "/bin/sh",
        &sh(r#"read line; printf '{"jsonrpc":"2.0","id":1,"result":{"bus":"%s","path":"%s"}}\n' "$DBUS_SESSION_BUS_ADDRESS" "$PATH""#),
    )
    .expect("spawn");
    let seen = transport.call("env", json!({})).expect("answer");
    assert_eq!(seen["bus"], "", "the keyring's session bus must stay out");
    assert_ne!(seen["path"], "", "PATH is kept");
}

#[test]
fn a_reply_line_over_one_mib_fails() {
    let line = format!("{}\n", "a".repeat(1024 * 1024 + 16));
    let mut transport = StdioPluginTransport::new(std::io::Cursor::new(line), Vec::new());
    let err = transport
        .call("chat.list_conversations", json!({}))
        .expect_err("too long");
    assert_eq!(err.to_string(), "plugin rpc line over 1 MiB");
}

#[test]
fn dropping_the_transport_ends_the_plugin() {
    let dir = tempfile::tempdir().expect("dir");
    let pid_file = dir.path().join("pid");
    let transport = spawn_stdio_transport(
        "/bin/sh",
        &sh(&format!("echo $$ > {}; exec sleep 30", pid_file.display())),
    )
    .expect("spawn");
    let mut pid = String::new();
    for _ in 0..200 {
        pid = std::fs::read_to_string(&pid_file).unwrap_or_default();
        if pid.ends_with('\n') {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let proc_dir = std::path::PathBuf::from(format!("/proc/{}", pid.trim()));
    assert!(proc_dir.exists(), "plugin runs");
    drop(transport);
    assert!(
        !proc_dir.exists(),
        "the plugin is killed and reaped on drop"
    );
}

#[test]
fn a_plugin_conversation_takes_the_accounts_context_whatever_the_wire_says() {
    let mut transport = FakePluginTransport::default();
    transport.script(
        "chat.list_conversations",
        Ok(json!([{ "id": "c1", "title": "Ada", "context": "personal" }])),
    );
    let provider = IpcChatProvider::new(
        AccountId("plugin-1".into()),
        ContextKind::Work,
        Box::new(transport),
    );
    let listed = provider.list_conversations().expect("list");
    assert_eq!(listed[0].context, ContextKind::Work);
}
