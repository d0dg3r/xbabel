//! Seam: MCP create_draft → DraftStore persists a DraftProposal.

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_core::{ContextKind, DraftProposalKind};
use xbabel_store::{DraftStore, HubConfig, SqliteHubStore};

#[test]
fn create_draft_persists_chat_reply_in_draft_store() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let result = server
        .call_tool(
            "create_draft",
            &json!({
                "kind": "ChatReply",
                "account_id": "acc-matrix",
                "conversation_id": "conv-1",
                "context_id": "Work",
                "body": "How about 10:00 Europe/Zurich?"
            }),
        )
        .expect("create_draft succeeds");

    assert_eq!(result["kind"], "ChatReply");
    assert_eq!(result["body"], "How about 10:00 Europe/Zurich?");
    assert_eq!(result["account_id"], "acc-matrix");
    assert!(result.get("token").is_none());
    assert!(result.get("refresh_token").is_none());
    assert!(result.get("secret").is_none());

    let listed = server
        .draft_store()
        .list_drafts_by_context(ContextKind::Work)
        .expect("list drafts");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, DraftProposalKind::ChatReply);
    assert_eq!(listed[0].body, "How about 10:00 Europe/Zurich?");
    assert_eq!(listed[0].conversation_id.as_deref(), Some("conv-1"));
}

#[test]
fn create_draft_ids_are_unique_uuids_not_restarting_seq() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let first = server
        .call_tool(
            "create_draft",
            &json!({
                "kind": "ChatReply",
                "account_id": "acc-1",
                "context_id": "Work",
                "body": "one"
            }),
        )
        .expect("first draft");
    let second = server
        .call_tool(
            "create_draft",
            &json!({
                "kind": "ChatReply",
                "account_id": "acc-1",
                "context_id": "Work",
                "body": "two"
            }),
        )
        .expect("second draft");

    let id1 = first["id"].as_str().expect("id1");
    let id2 = second["id"].as_str().expect("id2");
    assert_ne!(id1, id2);
    assert_ne!(id1, "draft-1");
    assert_ne!(id2, "draft-2");
    assert!(
        uuid::Uuid::parse_str(id1.strip_prefix("draft-").unwrap_or(id1)).is_ok()
            || uuid::Uuid::parse_str(id1).is_ok(),
        "expected UUID-shaped id, got {id1}"
    );
}

#[test]
fn create_draft_persists_calendar_create_fields() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let result = server
        .call_tool(
            "create_draft",
            &json!({
                "kind": "CalendarCreate",
                "account_id": "acc-cal",
                "context_id": "Work",
                "body": "Kickoff notes",
                "title": "Kickoff",
                "start_epoch_secs": 1_700_001_000_i64,
                "end_epoch_secs": 1_700_004_600_i64,
                "location": "Zurich",
                "description": "Agenda"
            }),
        )
        .expect("create_draft calendar");

    assert_eq!(result["kind"], "CalendarCreate");
    assert_eq!(result["title"], "Kickoff");
    assert_eq!(result["start_epoch_secs"], 1_700_001_000_i64);
    assert_eq!(result["end_epoch_secs"], 1_700_004_600_i64);
    assert_eq!(result["location"], "Zurich");
    assert_eq!(result["description"], "Agenda");

    let listed = server
        .draft_store()
        .list_drafts_by_context(ContextKind::Work)
        .expect("list drafts");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, DraftProposalKind::CalendarCreate);
    assert_eq!(listed[0].title.as_deref(), Some("Kickoff"));
    assert_eq!(listed[0].start_epoch_secs, Some(1_700_001_000));
    assert_eq!(listed[0].end_epoch_secs, Some(1_700_004_600));
    assert_eq!(listed[0].location.as_deref(), Some("Zurich"));
    assert_eq!(listed[0].description.as_deref(), Some("Agenda"));
    assert!(listed[0].event_id.is_none());
}

#[test]
fn create_draft_persists_calendar_update_event_id() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut server = McpServer::new(HubConfig::default(), store);

    let result = server
        .call_tool(
            "create_draft",
            &json!({
                "kind": "CalendarUpdate",
                "account_id": "acc-cal",
                "context_id": "Work",
                "body": "Move meeting",
                "event_id": "ev-42",
                "title": "Moved Kickoff",
                "start_epoch_secs": 1_700_101_000_i64,
                "end_epoch_secs": 1_700_104_600_i64
            }),
        )
        .expect("create_draft calendar update");

    assert_eq!(result["event_id"], "ev-42");
    let listed = server
        .draft_store()
        .list_drafts_by_context(ContextKind::Work)
        .expect("list drafts");
    assert_eq!(listed[0].kind, DraftProposalKind::CalendarUpdate);
    assert_eq!(listed[0].event_id.as_deref(), Some("ev-42"));
    assert_eq!(listed[0].title.as_deref(), Some("Moved Kickoff"));
}
