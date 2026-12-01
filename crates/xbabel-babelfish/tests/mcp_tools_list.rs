//! Seam: MCP tools/list policy — whitelist reads + create_draft; never send/call.

#[test]
fn tools_list_matches_whitelist_without_send_or_call() {
    let names = xbabel_babelfish::mcp::tool_names();

    assert_eq!(
        names,
        vec![
            "list_contexts",
            "list_accounts",
            "list_conversations",
            "get_thread_messages",
            "list_unified_events",
            "get_selected_context",
            "create_draft",
        ]
    );
    assert!(
        names
            .iter()
            .all(|name| !name.contains("send") && *name != "place_call")
    );
}
