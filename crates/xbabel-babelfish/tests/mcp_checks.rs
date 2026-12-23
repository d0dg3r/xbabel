//! MCP checks what an assistant sends (audit B7, B14, B11 framing).

use std::io::Cursor;

use serde_json::{Value, json};
use xbabel_babelfish::mcp::{McpServer, read_message, tool_names};
use xbabel_core::{
    AccountId, ContextKind, ConversationKind, ConversationSummary, ProviderKind, UnifiedEvent,
};
use xbabel_store::{AccountConfig, DraftStore, HubConfig, HubStore, SqliteHubStore};

fn config() -> HubConfig {
    HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("acc-work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::Matrix,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("acc-home".into()),
                display_name: "Home".into(),
                provider: ProviderKind::Matrix,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    }
}

fn conversation(id: &str, account: &str, context: ContextKind) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context,
        kind: ConversationKind::Direct,
        title: id.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn server() -> McpServer {
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&conversation("conv-work", "acc-work", ContextKind::Work))
        .expect("work");
    store
        .upsert_conversation(&conversation(
            "conv-home",
            "acc-home",
            ContextKind::Personal,
        ))
        .expect("home");
    McpServer::new(config(), store)
}

fn chat_reply(account: &str, context: &str, conversation: Option<&str>) -> Value {
    let mut args = json!({
        "kind": "ChatReply",
        "account_id": account,
        "context_id": context,
        "body": "Passt 10 Uhr?",
    });
    if let Some(conversation) = conversation {
        args["conversation_id"] = json!(conversation);
    }
    args
}

fn refused(server: &mut McpServer, args: Value, message: &str) {
    let err = server
        .call_tool("create_draft", &args)
        .expect_err("refused");
    assert_eq!(err.to_string(), message, "{args}");
    assert!(
        server
            .draft_store()
            .list_drafts_by_context(ContextKind::Work)
            .expect("list")
            .is_empty()
            && server
                .draft_store()
                .list_drafts_by_context(ContextKind::Personal)
                .expect("list")
                .is_empty(),
        "a refused draft must not be stored"
    );
}

#[test]
fn create_draft_refuses_an_account_context_or_conversation_that_does_not_fit() {
    let mut server = server();
    refused(
        &mut server,
        chat_reply("acc-unknown", "Work", Some("conv-work")),
        "unknown account_id acc-unknown",
    );
    refused(
        &mut server,
        chat_reply("acc-work", "Personal", Some("conv-work")),
        "account_id acc-work is not in context Personal",
    );
    refused(
        &mut server,
        chat_reply("acc-work", "Work", Some("conv-home")),
        "conversation_id conv-home is not a conversation of acc-work",
    );
    refused(
        &mut server,
        chat_reply("acc-work", "Work", Some("conv-nowhere")),
        "conversation_id conv-nowhere is not a conversation of acc-work",
    );
}

#[test]
fn create_draft_refuses_a_chat_reply_without_conversation_and_an_unknown_event() {
    let mut server = server();
    refused(
        &mut server,
        chat_reply("acc-work", "Work", None),
        "conversation_id required for ChatReply",
    );
    refused(
        &mut server,
        json!({
            "kind": "CalendarUpdate",
            "account_id": "acc-work",
            "context_id": "Work",
            "event_id": "evt-nowhere",
            "body": "Später",
        }),
        "unknown event_id evt-nowhere",
    );
}

#[test]
fn create_draft_accepts_a_reply_into_its_own_accounts_conversation_and_a_known_event() {
    let mut server = server();
    server
        .call_tool(
            "create_draft",
            &chat_reply("acc-work", "Work", Some("conv-work")),
        )
        .expect("own conversation");
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    HubStore::upsert_unified_event(
        &mut store,
        &UnifiedEvent {
            id: "evt-1".into(),
            title: "Sync".into(),
            start_epoch_secs: 1_000,
            end_epoch_secs: 2_000,
            source_accounts: vec![AccountId("acc-work".into())],
            ..UnifiedEvent::default()
        },
    )
    .expect("event");
    let mut with_event = McpServer::new(config(), store);
    with_event
        .call_tool(
            "create_draft",
            &json!({
                "kind": "CalendarUpdate",
                "account_id": "acc-work",
                "context_id": "Work",
                "event_id": "evt-1",
                "body": "Später",
            }),
        )
        .expect("known event");
}

#[test]
fn a_tool_that_is_not_offered_is_refused_before_dispatch() {
    let mut server = server();
    let err = server
        .call_tool("drop_all_drafts", &json!({}))
        .expect_err("not offered");
    assert_eq!(err.to_string(), "tool drop_all_drafts is not offered");
    let listed = server
        .handle_rpc(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}))
        .expect("rpc")
        .expect("answer");
    let names: Vec<String> = listed["result"]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .map(|tool| tool["name"].as_str().expect("name").to_string())
        .collect();
    assert_eq!(names, tool_names());
}

#[test]
fn a_frame_over_eight_mib_is_refused_before_it_is_read() {
    let announced = format!("Content-Length: {}\r\n\r\n{{}}", 8 * 1024 * 1024 + 1);
    let err = read_message(&mut Cursor::new(announced.into_bytes())).expect_err("too large");
    assert_eq!(err.to_string(), "MCP frame over 8 MiB");
}

#[test]
fn a_header_line_over_eight_kib_is_refused() {
    let header = format!("X-Padding: {}\r\n\r\n", "x".repeat(9 * 1024));
    let err = read_message(&mut Cursor::new(header.into_bytes())).expect_err("too long");
    assert_eq!(err.to_string(), "MCP header line over 8 KiB");
}
