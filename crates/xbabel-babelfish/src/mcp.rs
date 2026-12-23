//! Content-Length stdio MCP server (draft-only tool policy).

use serde_json::{Value, json};
use std::fmt;
use std::io::{self, BufRead, Read, Write};
use uuid::Uuid;
use xbabel_core::{AccountId, ContextKind, DraftProposal, DraftProposalKind, LatestContent};
use xbabel_store::{DraftStore, HubConfig, HubStore, SqliteHubStore};

/// Ordered whitelist of MCP tool names (Spike H). Never includes send/call tools.
pub fn tool_names() -> Vec<&'static str> {
    vec![
        "list_contexts",
        "list_accounts",
        "list_conversations",
        "get_thread_messages",
        "list_unified_events",
        "get_selected_context",
        "create_draft",
    ]
}

fn tool_defs() -> Vec<Value> {
    vec![
        tool(
            "list_contexts",
            "List Hub Contexts (work/personal). No secrets.",
            json!({"type": "object", "properties": {}}),
        ),
        tool(
            "list_accounts",
            "List Accounts for the active or given Context. No tokens.",
            json!({
                "type": "object",
                "properties": {
                    "context_id": {"type": "string"}
                }
            }),
        ),
        tool(
            "list_conversations",
            "List cached Conversations (optional context filter).",
            json!({
                "type": "object",
                "properties": {
                    "context_id": {"type": "string"}
                }
            }),
        ),
        tool(
            "get_thread_messages",
            "Latest messages for a Conversation (limited).",
            json!({
                "type": "object",
                "properties": {
                    "conversation_id": {"type": "string"},
                    "limit": {"type": "integer", "default": 20}
                },
                "required": ["conversation_id"]
            }),
        ),
        tool(
            "list_unified_events",
            "UnifiedEvents in a time window for a Context.",
            json!({
                "type": "object",
                "properties": {
                    "context_id": {"type": "string"},
                    "from": {"type": "string"},
                    "to": {"type": "string"}
                }
            }),
        ),
        tool(
            "get_selected_context",
            "Return the currently selected Context id.",
            json!({"type": "object", "properties": {}}),
        ),
        tool(
            "create_draft",
            "Create a DraftProposal (ChatReply|CalendarCreate|CalendarUpdate). Never sends.",
            json!({
                "type": "object",
                "properties": {
                    "kind": {"type": "string"},
                    "account_id": {"type": "string"},
                    "conversation_id": {"type": "string"},
                    "context_id": {"type": "string"},
                    "body": {"type": "string"},
                    "event_id": {"type": "string"},
                    "title": {"type": "string"},
                    "start_epoch_secs": {"type": "integer"},
                    "end_epoch_secs": {"type": "integer"},
                    "description": {"type": "string"},
                    "location": {"type": "string"}
                },
                "required": ["kind", "account_id", "context_id", "body"]
            }),
        ),
    ]
}

fn tool(name: &str, description: &str, input_schema: Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": input_schema
    })
}

/// Headless Babelfish MCP session backed by Hub config + SQLite `DraftStore`.
pub struct McpServer {
    config: HubConfig,
    store: SqliteHubStore,
    selected_context: ContextKind,
}

#[derive(Debug)]
pub struct McpError {
    message: String,
}

impl McpError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for McpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for McpError {}

impl McpServer {
    pub fn new(config: HubConfig, store: SqliteHubStore) -> Self {
        Self::with_selected_context(config, store, ContextKind::Work)
    }

    pub fn with_selected_context(
        config: HubConfig,
        store: SqliteHubStore,
        selected_context: ContextKind,
    ) -> Self {
        Self {
            config,
            store,
            selected_context,
        }
    }

    pub fn draft_store(&self) -> &SqliteHubStore {
        &self.store
    }

    /// Handle one JSON-RPC request object; returns a full response object (or `None` for notifications).
    pub fn handle_rpc(&mut self, request: &Value) -> Result<Option<Value>, McpError> {
        let id = request.get("id").cloned();
        let method = request
            .get("method")
            .and_then(|v| v.as_str())
            .ok_or_else(|| McpError::new("method required"))?;
        if id.is_none() {
            return Ok(None);
        }
        let id = id.expect("id present");
        let result = match method {
            "initialize" => json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "xbabel-babelfish", "version": "0.1.0" }
            }),
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tool_defs() }),
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or(json!({}));
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                match self.call_tool(name, &args) {
                    Ok(value) => json!({
                        "content": [{ "type": "text", "text": value.to_string() }],
                        "isError": false
                    }),
                    Err(err) => json!({
                        "content": [{ "type": "text", "text": format!("error: {err}") }],
                        "isError": true
                    }),
                }
            }
            other => {
                return Ok(Some(json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32601, "message": format!("Method not found: {other}") }
                })));
            }
        };
        Ok(Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": result
        })))
    }

    pub fn call_tool(&mut self, name: &str, args: &Value) -> Result<Value, McpError> {
        if name.contains("send") || name == "place_call" {
            return Err(McpError::new(format!(
                "tool {name} is forbidden (draft-only)"
            )));
        }
        // Only listed tools reach the dispatch (audit B14); a send or call name is named forbidden first.
        if !tool_names().contains(&name) {
            return Err(McpError::new(format!("tool {name} is not offered")));
        }
        match name {
            "list_contexts" => Ok(json!([
                {"id": "Work", "label": "Work"},
                {"id": "Personal", "label": "Personal"}
            ])),
            "list_accounts" => self.list_accounts(args),
            "list_conversations" => self.list_conversations(args),
            "get_thread_messages" => self.get_thread_messages(args),
            "list_unified_events" => self.list_unified_events(args),
            "get_selected_context" => Ok(json!({
                "context_id": context_kind_label(self.selected_context)
            })),
            "create_draft" => self.create_draft(args),
            other => Err(McpError::new(format!("unknown tool {other}"))),
        }
    }

    fn get_thread_messages(&self, args: &Value) -> Result<Value, McpError> {
        let conversation_id = args
            .get("conversation_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| McpError::new("conversation_id required"))?;
        let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
        // Full message pages are not cached in HubStore yet; expose the conversation
        // summary's latest_line as a best-effort single-item page when present.
        let Some(conversation) = self
            .store
            .list_conversations()
            .map_err(|err| McpError::new(err.to_string()))?
            .into_iter()
            .find(|c| c.id == conversation_id)
        else {
            return Ok(json!([]));
        };
        if conversation.latest_line.trim().is_empty() || limit == 0 {
            return Ok(json!([]));
        }
        Ok(json!([{
            "id": format!("{}:latest", conversation.id),
            "body": LatestContent::in_words(&conversation.latest_line),
        }]))
    }

    fn list_unified_events(&self, args: &Value) -> Result<Value, McpError> {
        let filter = args
            .get("context_id")
            .and_then(|v| v.as_str())
            .map(parse_context_kind)
            .transpose()?
            .unwrap_or(self.selected_context);
        let from = args
            .get("from")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);
        let to = args
            .get("to")
            .and_then(|v| v.as_str())
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(i64::MAX);
        let list: Vec<Value> = self
            .store
            .list_events_in_range(from, to)
            .map_err(|err| McpError::new(err.to_string()))?
            .into_iter()
            .filter(|event| self.event_matches_context(event, filter))
            .map(|event| {
                json!({
                    "id": event.id,
                    "title": event.title,
                    "start_epoch_secs": event.start_epoch_secs,
                    "end_epoch_secs": event.end_epoch_secs,
                    "location": event.location,
                    "description": event.description,
                    "source_accounts": event
                        .source_accounts
                        .iter()
                        .map(|id| id.0.clone())
                        .collect::<Vec<_>>(),
                })
            })
            .collect();
        Ok(json!(list))
    }

    fn event_matches_context(
        &self,
        event: &xbabel_core::UnifiedEvent,
        filter: ContextKind,
    ) -> bool {
        for acc_id in &event.source_accounts {
            if let Some(acc) = self.config.accounts.iter().find(|a| &a.id == acc_id) {
                return acc.context == filter;
            }
        }
        for src_id in &event.source_ids {
            if let Some(src) = self
                .config
                .calendar_sources
                .iter()
                .find(|s| &s.id == src_id)
            {
                return src.context == filter;
            }
        }
        // Mirror HubController::resolve_event_context fallback.
        filter == ContextKind::Personal
    }

    fn list_conversations(&self, args: &Value) -> Result<Value, McpError> {
        let filter = args
            .get("context_id")
            .and_then(|v| v.as_str())
            .map(parse_context_kind)
            .transpose()?
            .unwrap_or(self.selected_context);
        let list: Vec<Value> = self
            .store
            .list_conversations()
            .map_err(|err| McpError::new(err.to_string()))?
            .into_iter()
            .filter(|conversation| conversation.context == filter)
            .map(|conversation| {
                json!({
                    "id": conversation.id,
                    "account_id": conversation.account_id.0,
                    "context_id": context_kind_label(conversation.context),
                    "title": conversation.title,
                    "latest_line": LatestContent::in_words(&conversation.latest_line),
                    "unread_count": conversation.unread_count,
                })
            })
            .collect();
        Ok(json!(list))
    }

    fn list_accounts(&self, args: &Value) -> Result<Value, McpError> {
        let filter = args
            .get("context_id")
            .and_then(|v| v.as_str())
            .map(parse_context_kind)
            .transpose()?;
        let list: Vec<Value> = self
            .config
            .accounts
            .iter()
            .filter(|account| filter.map(|ctx| account.context == ctx).unwrap_or(true))
            .map(|account| {
                json!({
                    "id": account.id.0,
                    "display_name": account.display_name,
                    "provider": format!("{:?}", account.provider),
                    "context_id": context_kind_label(account.context),
                })
            })
            .collect();
        Ok(json!(list))
    }

    fn create_draft(&mut self, args: &Value) -> Result<Value, McpError> {
        let kind_raw = args
            .get("kind")
            .and_then(|v| v.as_str())
            .ok_or_else(|| McpError::new("kind required"))?;
        let kind = parse_draft_kind(kind_raw)?;
        let account_id = args
            .get("account_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| McpError::new("account_id required"))?;
        let context_raw = args
            .get("context_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| McpError::new("context_id required"))?;
        let context_id = parse_context_kind(context_raw)?;
        let body = args
            .get("body")
            .and_then(|v| v.as_str())
            .ok_or_else(|| McpError::new("body required"))?;
        if body.trim().is_empty() {
            return Err(McpError::new("empty body"));
        }
        let conversation_id = args
            .get("conversation_id")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let event_id = args
            .get("event_id")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let title = args
            .get("title")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let start_epoch_secs = args.get("start_epoch_secs").and_then(|v| v.as_i64());
        let end_epoch_secs = args.get("end_epoch_secs").and_then(|v| v.as_i64());
        let description = args
            .get("description")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let location = args
            .get("location")
            .and_then(|v| v.as_str())
            .map(str::to_string);

        self.check_draft_target(
            kind,
            account_id,
            context_id,
            conversation_id.as_deref(),
            event_id.as_deref(),
        )?;

        let id = format!("draft-{}", Uuid::new_v4());

        let draft = DraftProposal {
            id: id.clone(),
            kind,
            context_id,
            account_id: AccountId(account_id.to_string()),
            conversation_id: conversation_id.clone(),
            body: body.to_string(),
            event_id: event_id.clone(),
            title: title.clone(),
            start_epoch_secs,
            end_epoch_secs,
            description: description.clone(),
            location: location.clone(),
        };

        self.store
            .create_draft(&draft)
            .map_err(|err| McpError::new(err.to_string()))?;

        // Explicit public fields only — never tokens / keyring material.
        Ok(json!({
            "id": id,
            "kind": kind_raw,
            "context_id": context_raw,
            "account_id": account_id,
            "conversation_id": conversation_id,
            "body": body,
            "event_id": event_id,
            "title": title,
            "start_epoch_secs": start_epoch_secs,
            "end_epoch_secs": end_epoch_secs,
            "description": description,
            "location": location,
        }))
    }
}

impl McpServer {
    /// A **DraftProposal** may only name a configured **Account** in its own **Context**, and a
    /// known **Conversation** of that **Account** or a known event (audit B7).
    fn check_draft_target(
        &self,
        kind: DraftProposalKind,
        account_id: &str,
        context: ContextKind,
        conversation_id: Option<&str>,
        event_id: Option<&str>,
    ) -> Result<(), McpError> {
        let account = self
            .config
            .accounts
            .iter()
            .find(|account| account.id.0 == account_id)
            .ok_or_else(|| McpError::new(format!("unknown account_id {account_id}")))?;
        if account.context != context {
            return Err(McpError::new(format!(
                "account_id {account_id} is not in context {}",
                context_kind_label(context)
            )));
        }
        if kind == DraftProposalKind::ChatReply && conversation_id.is_none() {
            return Err(McpError::new("conversation_id required for ChatReply"));
        }
        if let Some(conversation_id) = conversation_id {
            let owned = self
                .store
                .list_conversations()
                .map_err(|err| McpError::new(err.to_string()))?
                .iter()
                .any(|known| known.id == conversation_id && known.account_id.0 == account_id);
            if !owned {
                return Err(McpError::new(format!(
                    "conversation_id {conversation_id} is not a conversation of {account_id}"
                )));
            }
        }
        if let Some(event_id) = event_id {
            let known = self
                .store
                .list_events_in_range(i64::MIN, i64::MAX)
                .map_err(|err| McpError::new(err.to_string()))?
                .iter()
                .any(|event| event.id == event_id);
            if !known {
                return Err(McpError::new(format!("unknown event_id {event_id}")));
            }
        }
        Ok(())
    }
}

fn parse_draft_kind(raw: &str) -> Result<DraftProposalKind, McpError> {
    match raw {
        "ChatReply" => Ok(DraftProposalKind::ChatReply),
        "CalendarCreate" => Ok(DraftProposalKind::CalendarCreate),
        "CalendarUpdate" => Ok(DraftProposalKind::CalendarUpdate),
        "send" | "call" | "reaction" => Err(McpError::new(format!("forbidden kind {raw}"))),
        other => Err(McpError::new(format!("unknown kind {other}"))),
    }
}

fn parse_context_kind(raw: &str) -> Result<ContextKind, McpError> {
    match raw {
        "Work" | "work" => Ok(ContextKind::Work),
        "Personal" | "personal" => Ok(ContextKind::Personal),
        other => Err(McpError::new(format!("unknown context_id {other}"))),
    }
}

fn context_kind_label(kind: ContextKind) -> &'static str {
    match kind {
        ContextKind::Work => "Work",
        ContextKind::Personal => "Personal",
    }
}

/// Write one Content-Length framed JSON body (MCP stdio).
pub fn write_framed(out: &mut impl Write, body: &Value) -> Result<(), McpError> {
    let text = serde_json::to_string(body).map_err(|err| McpError::new(err.to_string()))?;
    write!(out, "Content-Length: {}\r\n\r\n{}", text.len(), text)
        .map_err(|err| McpError::new(err.to_string()))?;
    out.flush().map_err(|err| McpError::new(err.to_string()))?;
    Ok(())
}

/// Largest MCP message body the server reads (audit B11).
const MAX_FRAME: usize = 8 * 1024 * 1024;
/// Longest MCP header line the server reads.
const MAX_HEADER_LINE: u64 = 8 * 1024;

/// Read one Content-Length framed message; `None` on EOF before headers. A body over
/// 8 MiB or a header line over 8 KiB is refused before it is read.
pub fn read_message(reader: &mut impl BufRead) -> Result<Option<String>, McpError> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader
            .by_ref()
            .take(MAX_HEADER_LINE + 1)
            .read_line(&mut line)
            .map_err(|err| McpError::new(err.to_string()))?;
        if n == 0 {
            return Ok(None);
        }
        if n as u64 > MAX_HEADER_LINE {
            return Err(McpError::new("MCP header line over 8 KiB"));
        }
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed
            .strip_prefix("Content-Length:")
            .or_else(|| trimmed.strip_prefix("content-length:"))
        {
            content_length = Some(
                rest.trim()
                    .parse()
                    .map_err(|err| McpError::new(format!("Content-Length: {err}")))?,
            );
        }
    }
    let len = content_length.ok_or_else(|| McpError::new("missing Content-Length"))?;
    if len > MAX_FRAME {
        return Err(McpError::new("MCP frame over 8 MiB"));
    }
    let mut buf = vec![0u8; len];
    Read::read_exact(reader, &mut buf).map_err(|err| McpError::new(err.to_string()))?;
    String::from_utf8(buf)
        .map(Some)
        .map_err(|err| McpError::new(err.to_string()))
}

/// Serve MCP over the given reader/writer until EOF (headless; no GPUI).
pub fn serve_stdio(
    config: HubConfig,
    store: SqliteHubStore,
    selected_context: ContextKind,
    reader: &mut impl BufRead,
    writer: &mut impl Write,
) -> Result<(), McpError> {
    let mut server = McpServer::with_selected_context(config, store, selected_context);
    while let Some(msg) = read_message(reader)? {
        let request: Value = serde_json::from_str(&msg)
            .map_err(|err| McpError::new(format!("parse json-rpc: {err}")))?;
        if let Some(response) = server.handle_rpc(&request)? {
            write_framed(writer, &response)?;
        }
    }
    Ok(())
}

/// The MCP listener line on stderr. It is not a **DiagnosticEvent**.
pub fn listening_banner() -> &'static str {
    "xbabel --mcp: listening on stdio (Content-Length, draft-only)"
}

/// Serve MCP on process stdin/stdout (stderr for diagnostics only).
pub fn run_stdio_mcp(
    config: HubConfig,
    store: SqliteHubStore,
    selected_context: ContextKind,
) -> Result<(), McpError> {
    if !config.babelfish.enabled {
        return Err(McpError::new(
            "Babelfish ist deaktiviert (Settings). MCP startet nicht.",
        ));
    }
    eprintln!("{}", listening_banner());
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut reader = stdin.lock();
    serve_stdio(config, store, selected_context, &mut reader, &mut stdout)
}
