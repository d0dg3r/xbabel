//! CDP reads and writes for Teams chat, presence, and Org call control.
//! Tokens stay in the page. Nothing here is written to a file.

use serde_json::json;
use xbabel_core::cdp::{query_page_targets, send_cdp_command};
use xbabel_core::{
    AccountId, CallProvider, CallState, ChatLine, ChatProvider, ContextKind, ConversationKind,
    ConversationSummary, PresenceProvider, PresenceStatus, ProviderError, SessionHealth,
};

/// Live Teams page behind the Hub providers. The port is the only handle. Tokens stay in the page.
#[derive(Debug, Clone)]
pub struct TeamsCdpEndpoint {
    pub account_id: AccountId,
    pub context: ContextKind,
    pub port: u16,
    pub health: SessionHealth,
}

impl ChatProvider for TeamsCdpEndpoint {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        self.health
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        read_teams_chat_list(self.port, &self.account_id, self.context)
    }
    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        read_latest_messages(self.port, conversation_id)
    }
    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        send_teams_text(self.port, conversation_id, text)
    }
    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        mark_teams_read(self.port, conversation_id)
    }
}

impl PresenceProvider for TeamsCdpEndpoint {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
        read_teams_presence(self.port)
    }
}

impl CallProvider for TeamsCdpEndpoint {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        drive_teams_call(self.port, "state", None).ok()
    }
    fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        drive_teams_call(self.port, "place", Some(conversation_id)).map(|_| ())
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        drive_teams_call(self.port, "answer", None).map(|_| ())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        drive_teams_call(self.port, "reject", None).map(|_| ())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        drive_teams_call(self.port, "hangup", None).map(|_| ())
    }
    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        let action = if muted { "mute" } else { "unmute" };
        drive_teams_call(self.port, action, None).map(|_| ())
    }
}

pub fn read_teams_chat_list(
    port: u16,
    account_id: &AccountId,
    context: ContextKind,
) -> Result<Vec<ConversationSummary>, ProviderError> {
    let value = eval_bridged(port, 31, "window.xbabel.listConversations()")?;
    conversations_from_bridge(&value, account_id, context)
}

pub fn read_teams_presence(port: u16) -> Result<PresenceStatus, ProviderError> {
    let value = eval_bridged(port, 32, "window.xbabel.presence()")?;
    presence_from_bridge(&value)
}

pub fn conversations_from_bridge(
    value: &serde_json::Value,
    account_id: &AccountId,
    context: ContextKind,
) -> Result<Vec<ConversationSummary>, ProviderError> {
    if value.get("ok").and_then(|ok| ok.as_bool()) == Some(false) {
        return Err(ProviderError::new(
            value["error"]
                .as_str()
                .unwrap_or("Teams-Seite nicht bereit"),
        ));
    }
    Ok(parse_chat_list(value, account_id, context))
}

pub fn messages_from_bridge(value: &serde_json::Value) -> Result<Vec<ChatLine>, ProviderError> {
    if value.get("ok").and_then(|ok| ok.as_bool()) == Some(false) {
        return Err(ProviderError::new(
            value["error"]
                .as_str()
                .unwrap_or("Teams-Seite nicht bereit"),
        ));
    }
    Ok(parse_messages(value))
}

pub fn command_from_bridge(value: &serde_json::Value) -> Result<(), ProviderError> {
    command_ok(value)
}

pub fn presence_from_bridge(value: &serde_json::Value) -> Result<PresenceStatus, ProviderError> {
    if value.get("ok").and_then(|ok| ok.as_bool()) == Some(false) {
        return Err(ProviderError::new(
            value["error"]
                .as_str()
                .unwrap_or("Teams-Seite nicht bereit"),
        ));
    }
    parse_presence(value).ok_or_else(|| ProviderError::new("Teams-Presence fehlt"))
}

pub fn read_latest_messages(
    port: u16,
    conversation_id: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    let value = eval_bridged(
        port,
        33,
        &format!("window.xbabel.latestMessages({conversation_id:?})"),
    )?;
    messages_from_bridge(&value)
}

pub fn send_teams_text(port: u16, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
    let value = eval_bridged(
        port,
        34,
        &format!("window.xbabel.sendText({conversation_id:?},{text:?})"),
    )?;
    command_from_bridge(&value)
}

pub fn mark_teams_read(port: u16, conversation_id: &str) -> Result<(), ProviderError> {
    let value = eval_bridged(
        port,
        35,
        &format!("window.xbabel.markRead({conversation_id:?})"),
    )?;
    command_from_bridge(&value)
}

pub fn drive_teams_call(
    port: u16,
    action: &str,
    conversation_id: Option<&str>,
) -> Result<CallState, ProviderError> {
    let expression = match conversation_id {
        Some(conversation_id) => {
            format!("window.xbabel.call({action:?},{conversation_id:?})")
        }
        None => format!("window.xbabel.call({action:?})"),
    };
    let value = eval_bridged(port, 36, &expression)?;
    if value["ok"].as_bool() == Some(false) {
        return Err(ProviderError::new(
            value["error"]
                .as_str()
                .unwrap_or("Teams-Anruf fehlgeschlagen"),
        ));
    }
    parse_call_state(&value).ok_or_else(|| ProviderError::new("Teams-Call-Status fehlt"))
}

pub fn parse_chat_list(
    value: &serde_json::Value,
    account_id: &AccountId,
    context: ContextKind,
) -> Vec<ConversationSummary> {
    let rows = value["conversations"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    rows.into_iter()
        .filter_map(|row| {
            let kind = ConversationKind::parse(row["kind"].as_str().unwrap_or(""))?;
            if !kind.is_stored() {
                return None;
            }
            Some(ConversationSummary {
                id: row["id"].as_str().unwrap_or_default().to_string(),
                account_id: account_id.clone(),
                context,
                kind,
                title: row["title"].as_str().unwrap_or_default().to_string(),
                unread_count: row["unread"].as_u64().unwrap_or(0) as u32,
                latest_line: row["latest_line"].as_str().unwrap_or_default().to_string(),
                latest_from_self: false,
                presence: row["presence"].as_str().and_then(parse_presence_str),
                direct_participant_email: None,
                direct_participant_id: None,
            })
        })
        .collect()
}

pub fn parse_presence(value: &serde_json::Value) -> Option<PresenceStatus> {
    value
        .as_str()
        .or_else(|| value["presence"].as_str())
        .and_then(parse_presence_str)
}

pub fn parse_messages(value: &serde_json::Value) -> Vec<ChatLine> {
    value
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|row| ChatLine {
            id: row["id"].as_str().unwrap_or_default().to_string(),
            body: row["body"].as_str().unwrap_or_default().to_string(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
        })
        .collect()
}

pub fn parse_call_state(value: &serde_json::Value) -> Option<CallState> {
    let raw = value["state"].as_str().unwrap_or("");
    match raw {
        "ringing_incoming" => Some(CallState::RingingIncoming),
        "dialing" => Some(CallState::Dialing),
        "connected" => Some(CallState::Connected),
        "ended" => Some(CallState::Ended),
        _ => None,
    }
}

fn parse_presence_str(raw: &str) -> Option<PresenceStatus> {
    match raw {
        "available" => Some(PresenceStatus::Available),
        "busy" => Some(PresenceStatus::Busy),
        "in_call" => Some(PresenceStatus::InCall),
        "away" => Some(PresenceStatus::Away),
        "offline" => Some(PresenceStatus::Offline),
        _ => None,
    }
}

fn command_ok(value: &serde_json::Value) -> Result<(), ProviderError> {
    if value["ok"].as_bool().unwrap_or(false) {
        Ok(())
    } else {
        Err(ProviderError::new(
            value["error"]
                .as_str()
                .unwrap_or("Teams-Befehl fehlgeschlagen"),
        ))
    }
}

/// Quarantined under `tests/fixtures/` — Hub library-owned surfaces never call this (ADR-0018).
/// Kept only so historical CDP loopback tests can exercise the old bridge script.
const PAGE_BRIDGE: &str = include_str!("../tests/fixtures/page_bridge.js");

fn eval_bridged(port: u16, id: u64, call: &str) -> Result<serde_json::Value, ProviderError> {
    let expression = format!("(async () => {{ {PAGE_BRIDGE}\n return await ({call}); }})()");
    eval_teams(port, id, &expression, true)
}

fn eval_teams(
    port: u16,
    id: u64,
    expression: &str,
    await_promise: bool,
) -> Result<serde_json::Value, ProviderError> {
    let targets = query_page_targets(port)?;
    let target = targets
        .into_iter()
        .find(|page| !page.url.starts_with("devtools://"))
        .ok_or_else(|| ProviderError::new("Kein aktives Teams-Browser-Target gefunden"))?;
    let response = send_cdp_command(
        &target.web_socket_debugger_url,
        id,
        "Runtime.evaluate",
        json!({ "expression": expression, "returnByValue": true, "awaitPromise": await_promise }),
    )?;
    Ok(response["result"]["result"]["value"].clone())
}
