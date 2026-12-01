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
