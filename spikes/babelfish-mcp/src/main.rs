//! Throwaway Babelfish MCP spike — draft-only tools over stdio JSON-RPC.
//!
//! Dry-run (default): print Hub ↔ MCP mapping + in-process mock exercise.
//! Stdio server: `BABELFISH_MCP=1` — Content-Length framed MCP for a client.
//! Optional Ollama smoke: `OLLAMA_URL=http://127.0.0.1:11434` (+ `OLLAMA_MODEL`).
//!
//! Never expose send/call tools. Never put tokens in prompts.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::env;
use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

fn main() -> Result<()> {
    if env::var_os("BABELFISH_MCP").is_some() {
        // Stdio MCP must not print to stdout — only framed JSON-RPC.
        let hub = Arc::new(Mutex::new(FakeHub::seeded()));
        return run_stdio_mcp(hub);
    }

    println!("=== xbabel spike: babelfish-mcp (draft-only) ===\n");
    print_mapping();

    println!("\n--- MOCK: whitelist reads + create_draft (no send) ---\n");
    run_mock()?;
    println!("MOCK OK — drafts only; no send/call tool.");

    if let Ok(base) = env::var("OLLAMA_URL") {
        if !base.trim().is_empty() {
            println!("\n--- OPTIONAL: Ollama smoke ---\n");
            ollama_smoke(base.trim_end_matches('/'))?;
        }
    } else {
        println!(
            "\nDRY RUN OK — set BABELFISH_MCP=1 for stdio server.\n\
             Optional: OLLAMA_URL=http://127.0.0.1:11434 OLLAMA_MODEL=llama3.2\n"
        );
    }
    Ok(())
}

fn print_mapping() {
    println!("MCP tool                 →  Hub seam / rule");
    println!("------------------------  --------------------------------");
    println!("list_contexts             →  Context work/personal");
    println!("list_accounts             →  Account list (no secrets)");
    println!("list_conversations        →  cached Conversation list");
    println!("get_thread_messages       →  latest page (limit)");
    println!("list_unified_events       →  calendar window");
    println!("get_selected_context      →  active Context");
    println!("create_draft              →  DraftProposal → DraftStore");
    println!("(FORBIDDEN) send_*        →  never — human Accept → Composer");
    println!();
    println!("Transport: stdio Content-Length JSON-RPC (MCP).");
    println!("Product path: xbabel-app --mcp; crate xbabel-babelfish; ADR-0013.");
    println!("Spike stack: hand-rolled framing (rmcp candidate for product).");
}

#[derive(Debug, Clone, Serialize)]
struct DraftProposal {
    id: String,
    context_id: String,
    kind: String,
    account_id: String,
    conversation_id: Option<String>,
    body: String,
}

#[derive(Debug, Default)]
struct FakeHub {
    contexts: Vec<Value>,
    accounts: Vec<Value>,
    conversations: Vec<Value>,
    messages: HashMap<String, Vec<Value>>,
    events: Vec<Value>,
    selected_context: String,
    drafts: Vec<DraftProposal>,
}

impl FakeHub {
    fn seeded() -> Self {
        let mut messages = HashMap::new();
        messages.insert(
            "conv-1".into(),
            vec![
                json!({"id": "m1", "author": "Ada", "body": "Can we move standup?"}),
                json!({"id": "m2", "author": "me", "body": "Sure — propose a time."}),
            ],
        );
        Self {
            contexts: vec![
                json!({"id": "work", "label": "Work"}),
                json!({"id": "personal", "label": "Personal"}),
            ],
            accounts: vec![
                json!({"id": "acc-matrix", "provider": "matrix", "context_id": "work"}),
                json!({"id": "acc-talk", "provider": "talk", "context_id": "work"}),
            ],
            conversations: vec![json!({
                "id": "conv-1",
                "account_id": "acc-matrix",
                "title": "Ada",
                "context_id": "work"
            })],
            messages,
            events: vec![json!({
                "id": "ev-1",
                "title": "Standup",
                "start": "2026-12-02T09:00:00+01:00",
                "context_id": "work"
            })],
            selected_context: "work".into(),
            drafts: Vec::new(),
        }
    }

    fn create_draft(
        &mut self,
        kind: &str,
        account_id: &str,
        conversation_id: Option<String>,
        body: &str,
        context_id: &str,
    ) -> Result<DraftProposal> {
        if matches!(kind, "send" | "call" | "reaction") {
            bail!("forbidden kind {kind}");
        }
        let allowed = ["ChatReply", "CalendarCreate", "CalendarUpdate"];
        if !allowed.contains(&kind) {
            bail!("unknown kind {kind}");
        }
        if body.trim().is_empty() {
            bail!("empty body");
        }
        let draft = DraftProposal {
            id: format!("draft-{}", Uuid::new_v4()),
            context_id: context_id.to_string(),
            kind: kind.to_string(),
            account_id: account_id.to_string(),
            conversation_id,
            body: body.to_string(),
        };
        self.drafts.push(draft.clone());
        Ok(draft)
    }
}

fn run_mock() -> Result<()> {
    let mut hub = FakeHub::seeded();
    println!("contexts: {}", serde_json::to_string_pretty(&hub.contexts)?);
    println!(
        "selected_context: {}",
        serde_json::to_string(&hub.selected_context)?
    );
    println!(
        "conversations: {}",
        serde_json::to_string_pretty(&hub.conversations)?
    );
    let thread = hub.messages.get("conv-1").cloned().unwrap_or_default();
    println!("thread(conv-1): {}", serde_json::to_string_pretty(&thread)?);
    println!("events: {}", serde_json::to_string_pretty(&hub.events)?);

    let draft = hub.create_draft(
        "ChatReply",
        "acc-matrix",
        Some("conv-1".into()),
        "How about 10:00 Europe/Zurich?",
        "work",
    )?;
    println!("created draft: {}", serde_json::to_string_pretty(&draft)?);
    println!("draft_count: {}", hub.drafts.len());

    // Prove send is not a tool — only create_draft exists in tools/list.
    let names = tool_defs()
        .into_iter()
        .map(|t| t["name"].as_str().unwrap_or("").to_string())
        .collect::<Vec<_>>();
    assert!(names.iter().all(|n| !n.contains("send")));
    assert!(names.iter().any(|n| n == "create_draft"));
    Ok(())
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
                    "body": {"type": "string"}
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

fn dispatch_tool(hub: &mut FakeHub, name: &str, args: &Value) -> Result<Value> {
    match name {
        "list_contexts" => Ok(json!(hub.contexts)),
        "list_accounts" => {
            let ctx = args.get("context_id").and_then(|v| v.as_str());
            let list: Vec<_> = hub
                .accounts
                .iter()
                .filter(|a| {
                    ctx.map(|c| a.get("context_id").and_then(|x| x.as_str()) == Some(c))
                        .unwrap_or(true)
                })
                .cloned()
                .collect();
            Ok(json!(list))
        }
        "list_conversations" => {
            let ctx = args
                .get("context_id")
                .and_then(|v| v.as_str())
                .unwrap_or(hub.selected_context.as_str());
            let list: Vec<_> = hub
                .conversations
                .iter()
                .filter(|c| c.get("context_id").and_then(|x| x.as_str()) == Some(ctx))
                .cloned()
                .collect();
            Ok(json!(list))
        }
        "get_thread_messages" => {
            let id = args
                .get("conversation_id")
                .and_then(|v| v.as_str())
                .context("conversation_id required")?;
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(20) as usize;
            let msgs = hub.messages.get(id).cloned().unwrap_or_default();
            Ok(json!(msgs.into_iter().take(limit).collect::<Vec<_>>()))
        }
        "list_unified_events" => {
            let ctx = args
                .get("context_id")
                .and_then(|v| v.as_str())
                .unwrap_or(hub.selected_context.as_str());
            let list: Vec<_> = hub
                .events
                .iter()
                .filter(|e| e.get("context_id").and_then(|x| x.as_str()) == Some(ctx))
                .cloned()
                .collect();
            Ok(json!(list))
        }
        "get_selected_context" => Ok(json!({"context_id": hub.selected_context})),
        "create_draft" => {
            let kind = args
                .get("kind")
                .and_then(|v| v.as_str())
                .context("kind required")?;
            let account_id = args
                .get("account_id")
                .and_then(|v| v.as_str())
                .context("account_id required")?;
            let context_id = args
                .get("context_id")
                .and_then(|v| v.as_str())
                .context("context_id required")?;
            let body = args
                .get("body")
                .and_then(|v| v.as_str())
                .context("body required")?;
            let conversation_id = args
                .get("conversation_id")
                .and_then(|v| v.as_str())
                .map(str::to_string);
            let draft = hub.create_draft(kind, account_id, conversation_id, body, context_id)?;
            Ok(serde_json::to_value(draft)?)
        }
        other if other.contains("send") || other == "place_call" => {
            bail!("tool {other} is forbidden (draft-only)");
        }
        other => bail!("unknown tool {other}"),
    }
}

// --- Minimal MCP stdio (Content-Length JSON-RPC) ---

#[derive(Debug, Deserialize)]
struct JsonRpcReq {
    #[serde(default)]
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

fn run_stdio_mcp(hub: Arc<Mutex<FakeHub>>) -> Result<()> {
    // Log to stderr only.
    eprintln!("babelfish-mcp spike: listening on stdio (Content-Length)");
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut reader = stdin.lock();

    loop {
        let msg = match read_message(&mut reader)? {
            Some(m) => m,
            None => break,
        };
        let req: JsonRpcReq = serde_json::from_str(&msg).context("parse json-rpc")?;
        if req.id.is_none() {
            // notification — ignore after initialized
            continue;
        }
        let id = req.id.clone().unwrap();
        let result = match req.method.as_str() {
            "initialize" => json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "xbabel-babelfish-spike", "version": "0.0.0" }
            }),
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tool_defs() }),
            "tools/call" => {
                let name = req
                    .params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let args = req.params.get("arguments").cloned().unwrap_or(json!({}));
                let mut guard = hub.lock().expect("hub lock");
                match dispatch_tool(&mut guard, name, &args) {
                    Ok(value) => json!({
                        "content": [{ "type": "text", "text": value.to_string() }],
                        "isError": false
                    }),
                    Err(e) => json!({
                        "content": [{ "type": "text", "text": format!("error: {e}") }],
                        "isError": true
                    }),
                }
            }
            other => {
                write_error(&mut stdout, id, -32601, &format!("Method not found: {other}"))?;
                continue;
            }
        };
        // silence unused jsonrpc field warning path
        let _ = req.jsonrpc;
        write_result(&mut stdout, id, result)?;
    }
    Ok(())
}

fn read_message(reader: &mut impl BufRead) -> Result<Option<String>> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed
            .strip_prefix("Content-Length:")
            .or_else(|| trimmed.strip_prefix("content-length:"))
        {
            content_length = Some(rest.trim().parse().context("Content-Length")?);
        }
    }
    let len = content_length.context("missing Content-Length")?;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    Ok(Some(String::from_utf8(buf).context("utf8 body")?))
}

fn write_result(out: &mut impl Write, id: Value, result: Value) -> Result<()> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    });
    write_framed(out, &body)
}

fn write_error(out: &mut impl Write, id: Value, code: i64, message: &str) -> Result<()> {
    let body = json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    });
    write_framed(out, &body)
}

fn write_framed(out: &mut impl Write, body: &Value) -> Result<()> {
    let text = serde_json::to_string(body)?;
    write!(out, "Content-Length: {}\r\n\r\n{}", text.len(), text)?;
    out.flush()?;
    Ok(())
}

fn ollama_smoke(base: &str) -> Result<()> {
    // Minimal HTTP without reqwest — keep spike deps tiny; use std::process curl.
    let model = env::var("OLLAMA_MODEL").unwrap_or_else(|_| "llama3.2".into());
    let payload = json!({
        "model": model,
        "stream": false,
        "messages": [
            {"role": "system", "content": "Reply with one short sentence. No secrets."},
            {"role": "user", "content": "Say babelfish spike ok."}
        ]
    });
    let url = format!("{base}/api/chat");
    let status = std::process::Command::new("curl")
        .args([
            "-sS",
            "-o",
            "/tmp/xbabel-babelfish-ollama.json",
            "-w",
            "%{http_code}",
            "-H",
            "Content-Type: application/json",
            "-d",
            &payload.to_string(),
            &url,
        ])
        .output()
        .context("curl ollama")?;
    let code = String::from_utf8_lossy(&status.stdout);
    println!("ollama HTTP {code}");
    if code.trim() == "200" {
        let body = std::fs::read_to_string("/tmp/xbabel-babelfish-ollama.json")?;
        let v: Value = serde_json::from_str(&body)?;
        let msg = v
            .pointer("/message/content")
            .and_then(|x| x.as_str())
            .unwrap_or("(no content)");
        println!("ollama reply: {msg}");
        println!("OLLAMA SMOKE OK");
    } else {
        println!("OLLAMA SMOKE skipped/fail (non-200) — product uses FakeBabelfishLlm in tests.");
    }
    Ok(())
}
