//! Out-of-process JSON-RPC chat plugin host (ADR-0010).

use serde::Deserialize;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, SessionHealth, split_message_code_blocks,
};

pub trait PluginTransport: Send {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, ProviderError>;
}

/// One NDJSON JSON-RPC 2.0 request line (including trailing newline).
pub fn encode_request(id: u64, method: &str, params: Value) -> String {
    let body = json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params,
    });
    format!("{body}\n")
}

/// Parse one JSON-RPC response line for `expected_id`.
pub fn decode_response(line: &str, expected_id: u64) -> Result<Value, ProviderError> {
    let value: Value = serde_json::from_str(line.trim())
        .map_err(|err| ProviderError::new(format!("plugin rpc decode: {err}")))?;
    let id = value
        .get("id")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| ProviderError::new("plugin rpc missing id"))?;
    if id != expected_id {
        return Err(ProviderError::new(format!(
            "plugin rpc id mismatch: expected {expected_id}, got {id}"
        )));
    }
    if let Some(error) = value.get("error") {
        let message = error
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("plugin rpc error");
        return Err(ProviderError::new(message.to_string()));
    }
    value
        .get("result")
        .cloned()
        .ok_or_else(|| ProviderError::new("plugin rpc missing result"))
}

/// JSON-RPC NDJSON over an injectable duplex (child stdin/stdout or test pipes).
pub struct StdioPluginTransport<R, W> {
    reader: BufReader<R>,
    writer: W,
    next_id: u64,
}

impl<R: Read, W: Write> StdioPluginTransport<R, W> {
    pub fn new(reader: R, writer: W) -> Self {
        Self {
            reader: BufReader::new(reader),
            writer,
            next_id: 1,
        }
    }
}

impl<R: Read + Send, W: Write + Send> PluginTransport for StdioPluginTransport<R, W> {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, ProviderError> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let request = encode_request(id, method, params);
        self.writer
            .write_all(request.as_bytes())
            .map_err(|err| ProviderError::new(format!("plugin rpc write: {err}")))?;
        self.writer
            .flush()
            .map_err(|err| ProviderError::new(format!("plugin rpc flush: {err}")))?;
        let mut line = String::new();
        let read = (&mut self.reader)
            .take(MAX_REPLY_LINE + 1)
            .read_line(&mut line)
            .map_err(|err| ProviderError::new(format!("plugin rpc read: {err}")))?;
        if line.is_empty() {
            return Err(ProviderError::new("plugin rpc eof"));
        }
        if read as u64 > MAX_REPLY_LINE {
            return Err(ProviderError::new("plugin rpc line over 1 MiB"));
        }
        decode_response(&line, id)
    }
}

/// Longest JSON-RPC reply line a plugin may send (audit B11).
const MAX_REPLY_LINE: u64 = 1024 * 1024;

/// The only variables a plugin gets from the **Hub**'s environment (audit B11). The session
/// bus address stays out: through it a plugin could read every keyring entry.
const PLUGIN_ENV: &[&str] = &["PATH", "HOME", "LANG", "LC_ALL", "XDG_RUNTIME_DIR"];

/// Owns a plugin child process and speaks NDJSON JSON-RPC on its stdio. Dropping it kills
/// and reaps the child.
pub struct ChildStdioTransport {
    child: Child,
    inner: StdioPluginTransport<ChildStdout, ChildStdin>,
}

impl Drop for ChildStdioTransport {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Spawn `command` + `args` with piped stdin/stdout (no secrets on argv).
pub fn spawn_stdio_transport(
    command: &str,
    args: &[String],
) -> Result<ChildStdioTransport, ProviderError> {
    let mut child = Command::new(command)
        .args(args)
        .env_clear()
        .envs(
            PLUGIN_ENV
                .iter()
                .filter_map(|name| std::env::var_os(name).map(|value| (name, value))),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| ProviderError::new(format!("plugin spawn '{command}': {err}")))?;
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| ProviderError::new("plugin spawn missing stdin"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| ProviderError::new("plugin spawn missing stdout"))?;
    Ok(ChildStdioTransport {
        child,
        inner: StdioPluginTransport::new(stdout, stdin),
    })
}

impl PluginTransport for ChildStdioTransport {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, ProviderError> {
        self.inner.call(method, params)
    }
}

#[derive(Debug, Default)]
pub struct FakePluginTransport {
    scripts: HashMap<String, Result<Value, String>>,
}

impl FakePluginTransport {
    pub fn script(&mut self, method: &str, result: Result<Value, String>) {
        self.scripts.insert(method.to_string(), result);
    }
}

impl PluginTransport for FakePluginTransport {
    fn call(&mut self, method: &str, _params: Value) -> Result<Value, ProviderError> {
        match self.scripts.get(method) {
            Some(Ok(value)) => Ok(value.clone()),
            Some(Err(message)) => Err(ProviderError::new(message.clone())),
            None => Err(ProviderError::new(format!("no fake script for {method}"))),
        }
    }
}

/// `ChatProvider` over a mutable JSON-RPC transport (fake or stdio).
pub struct IpcChatProvider {
    account_id: AccountId,
    context: ContextKind,
    transport: RefCell<Box<dyn PluginTransport>>,
    /// Rows with a mention, from the last list.
    mentioned: RefCell<Vec<String>>,
}

impl IpcChatProvider {
    /// `context` is the plugin **Account**'s **Context** from config; the plugin cannot pick
    /// another for its **Conversation**s (audit B11).
    pub fn new(
        account_id: AccountId,
        context: ContextKind,
        transport: Box<dyn PluginTransport>,
    ) -> Self {
        Self {
            account_id,
            context,
            transport: RefCell::new(transport),
            mentioned: RefCell::default(),
        }
    }
}

impl ChatProvider for IpcChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        match self
            .transport
            .borrow_mut()
            .call("session.health", json!({}))
        {
            Ok(value) => parse_health(&value),
            Err(_) => SessionHealth::Offline,
        }
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let value = self
            .transport
            .borrow_mut()
            .call("chat.list_conversations", json!({}))?;
        let rows = parse_wire_conversations(value)?;
        let named = rows.iter().filter(|row| row.mentioned);
        *self.mentioned.borrow_mut() = named.map(|row| row.id.clone()).collect();
        Ok(conversations(rows, &self.account_id, self.context))
    }

    fn mentioned_rows(&self) -> Vec<String> {
        self.mentioned.borrow().clone()
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let value = self.transport.borrow_mut().call(
            "chat.latest_messages",
            json!({ "conversation_id": conversation_id }),
        )?;
        parse_messages(value)
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        self.transport.borrow_mut().call(
            "chat.send_text",
            json!({ "conversation_id": conversation_id, "text": text }),
        )?;
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.transport.borrow_mut().call(
            "chat.mark_read",
            json!({ "conversation_id": conversation_id }),
        )?;
        Ok(())
    }
}

fn parse_health(value: &Value) -> SessionHealth {
    match value
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("offline")
    {
        "connected" => SessionHealth::Connected,
        _ => SessionHealth::Offline,
    }
}

#[derive(Debug, Deserialize)]
struct WireConversation {
    id: String,
    title: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    unread_count: u32,
    /// An unread mention of, or reply to, the user. Missing means none.
    #[serde(default)]
    mentioned: bool,
    #[serde(default)]
    latest_line: String,
}

fn parse_wire_conversations(value: Value) -> Result<Vec<WireConversation>, ProviderError> {
    serde_json::from_value(value)
        .map_err(|err| ProviderError::new(format!("plugin list decode: {err}")))
}

fn conversations(
    rows: Vec<WireConversation>,
    account_id: &AccountId,
    context: ContextKind,
) -> Vec<ConversationSummary> {
    rows.into_iter()
        .map(|row| ConversationSummary {
            id: row.id,
            account_id: account_id.clone(),
            context,
            kind: parse_kind(&row.kind),
            title: row.title,
            unread_count: row.unread_count,
            latest_line: row.latest_line,
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        })
        .collect()
}

fn parse_kind(raw: &str) -> ConversationKind {
    match raw.to_ascii_lowercase().as_str() {
        "group" => ConversationKind::Group,
        "bot" => ConversationKind::Bot,
        "channel" => ConversationKind::Channel,
        "meeting_chat" | "meeting" => ConversationKind::MeetingChat,
        _ => ConversationKind::Direct,
    }
}

#[derive(Debug, Deserialize)]
struct WireLine {
    id: String,
    body: String,
}

fn parse_messages(value: Value) -> Result<Vec<ChatLine>, ProviderError> {
    let rows: Vec<WireLine> = serde_json::from_value(value)
        .map_err(|err| ProviderError::new(format!("plugin messages decode: {err}")))?;
    Ok(rows
        .into_iter()
        .map(|row| {
            let split = split_message_code_blocks(&row.body);
            ChatLine {
                root_id: None,
                links: Vec::new(),
                id: row.id,
                body: split.text,
                parts: split.code_blocks,
                edited: false,
                edit_locked: false,
                own_text: None,
                delete_locked: false,
                deleted: false,
                from_self: false,
                sender_id: None,
                sender_name: None,
                sent_epoch_secs: None,
            }
        })
        .collect())
}
