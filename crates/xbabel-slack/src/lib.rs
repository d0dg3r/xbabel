//! Slack chat **Provider** (ADR-0011): fake for Hub tests + live Web API over `reqwest`.

use serde::Deserialize;
use std::collections::HashMap;
use std::time::Duration;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, SessionHealth,
};

pub fn slack_secret_key(account_id: &AccountId, slack_account_id: &str) -> String {
    format!("slack:{}:{}", account_id.0, slack_account_id)
}

/// Map Slack channel flags to a Hub `ConversationKind` (Spike F / ADR-0011).
///
/// IM → Direct, MPIM / private channel → Group. Public channels return `None`.
pub fn map_slack_conversation_kind(
    is_im: bool,
    is_mpim: bool,
    is_private: bool,
) -> Option<ConversationKind> {
    if is_im {
        Some(ConversationKind::Direct)
    } else if is_mpim || is_private {
        Some(ConversationKind::Group)
    } else {
        None
    }
}

/// Keep Slack **Conversation**s that belong in the Hub inbox (IM / MPIM / private → Direct/Group).
pub fn filter_inbox_conversations(list: &[ConversationSummary]) -> Vec<ConversationSummary> {
    list.iter()
        .filter(|chat| chat.kind.is_stored())
        .cloned()
        .collect()
}

/// In-memory Slack `ChatProvider` for Hub tests (no Web API).
#[derive(Debug)]
pub struct FakeSlackChatProvider {
    pub account_id: AccountId,
    pub health: SessionHealth,
    pub conversations: Vec<ConversationSummary>,
    pub messages: HashMap<String, Vec<ChatLine>>,
    pub sent: Vec<(String, String)>,
    pub send_error: Option<ProviderError>,
    pub list_error: Option<ProviderError>,
}

impl FakeSlackChatProvider {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations: Vec::new(),
            messages: HashMap::new(),
            sent: Vec::new(),
            send_error: None,
            list_error: None,
        }
    }
}

impl ChatProvider for FakeSlackChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        if let Some(err) = &self.list_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        Ok(filter_inbox_conversations(&self.conversations))
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self
            .messages
            .get(conversation_id)
            .cloned()
            .unwrap_or_default())
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        if let Some(err) = &self.send_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        if self.health != SessionHealth::Connected {
            return Err(ProviderError::new("Slack Session offline"));
        }
        self.sent
            .push((conversation_id.to_string(), text.to_string()));
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if let Some(conv) = self
            .conversations
            .iter_mut()
            .find(|c| c.id == conversation_id)
        {
            conv.unread_count = 0;
        }
        Ok(())
    }
}

/// Live Slack Web API `ChatProvider` (Spike F). `api_base` is injectable for mock HTTP in CI.
pub struct SlackHttpChatProvider {
    account_id: AccountId,
    token: String,
    api_base: String,
    context: ContextKind,
    client: reqwest::blocking::Client,
}

impl SlackHttpChatProvider {
    pub fn new(account_id: AccountId, token: String, api_base: impl Into<String>) -> Self {
        Self::with_context(account_id, token, api_base, ContextKind::Work)
    }

    pub fn with_context(
        account_id: AccountId,
        token: String,
        api_base: impl Into<String>,
        context: ContextKind,
    ) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .expect("reqwest client");
        Self {
            account_id,
            token,
            api_base: api_base.into().trim_end_matches('/').to_string(),
            context,
            client,
        }
    }

    fn get_json<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        params: &[(&str, &str)],
    ) -> Result<T, ProviderError> {
        let mut url = format!("{}/{method}", self.api_base);
        if !params.is_empty() {
            let qs: String = params
                .iter()
                .map(|(k, v)| format!("{}={}", k, urlencoding_lite(v)))
                .collect::<Vec<_>>()
                .join("&");
            url.push('?');
            url.push_str(&qs);
        }
        let resp = self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.token))
            .send()
            .map_err(|err| ProviderError::new(format!("slack {method}: {err}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .map_err(|err| ProviderError::new(format!("slack {method} body: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(format!(
                "slack {method} HTTP {status}: {text}"
            )));
        }
        serde_json::from_str(&text)
            .map_err(|err| ProviderError::new(format!("slack {method} json: {err}")))
    }

    fn post_form<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        params: &[(&str, &str)],
    ) -> Result<T, ProviderError> {
        let url = format!("{}/{method}", self.api_base);
        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.token))
            .form(params)
            .send()
            .map_err(|err| ProviderError::new(format!("slack {method}: {err}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .map_err(|err| ProviderError::new(format!("slack {method} body: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(format!(
                "slack {method} HTTP {status}: {text}"
            )));
        }
        serde_json::from_str(&text)
            .map_err(|err| ProviderError::new(format!("slack {method} json: {err}")))
    }
}

fn urlencoding_lite(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[derive(Debug, Deserialize)]
struct SlackOk {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AuthTest {
    ok: bool,
}

impl ChatProvider for SlackHttpChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        match self.get_json::<AuthTest>("auth.test", &[]) {
            Ok(body) if body.ok => SessionHealth::Connected,
            _ => SessionHealth::Offline,
        }
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        #[derive(Debug, Deserialize)]
        struct ListResp {
            ok: bool,
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            channels: Vec<WireChannel>,
        }
        #[derive(Debug, Deserialize)]
        struct WireChannel {
            id: String,
            #[serde(default)]
            name: String,
            #[serde(default)]
            is_im: bool,
            #[serde(default)]
            is_mpim: bool,
            #[serde(default)]
            is_private: bool,
            #[serde(default)]
            user: Option<String>,
            #[serde(default)]
            unread_count_display: u32,
        }

        let listed: ListResp = self.get_json(
            "conversations.list",
            &[
                ("types", "im,mpim,private_channel"),
                ("exclude_archived", "true"),
                ("limit", "200"),
            ],
        )?;
        if !listed.ok {
            return Err(ProviderError::new(
                listed
                    .error
                    .unwrap_or_else(|| "conversations.list failed".into()),
            ));
        }
        let mut out = Vec::new();
        for ch in listed.channels {
            let Some(kind) =
                map_slack_conversation_kind(ch.is_im, ch.is_mpim, ch.is_private)
            else {
                continue;
            };
            let title = if ch.is_im {
                ch.user.unwrap_or(ch.name)
            } else if ch.name.is_empty() {
                ch.id.clone()
            } else {
                format!("#{}", ch.name)
            };
            out.push(ConversationSummary {
                id: ch.id,
                account_id: self.account_id.clone(),
                context: self.context,
                kind,
                title,
                unread_count: ch.unread_count_display,
                latest_line: String::new(),
                presence: None,
            });
        }
        Ok(filter_inbox_conversations(&out))
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        #[derive(Debug, Deserialize)]
        struct HistResp {
            ok: bool,
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            messages: Vec<WireMsg>,
        }
        #[derive(Debug, Deserialize)]
        struct WireMsg {
            #[serde(default)]
            ts: String,
            #[serde(default)]
            text: String,
        }
        let hist: HistResp = self.get_json(
            "conversations.history",
            &[("channel", conversation_id), ("limit", "50")],
        )?;
        if !hist.ok {
            return Err(ProviderError::new(
                hist.error
                    .unwrap_or_else(|| "conversations.history failed".into()),
            ));
        }
        Ok(hist
            .messages
            .into_iter()
            .rev()
            .map(|m| ChatLine {
                id: m.ts,
                body: m.text,
            })
            .collect())
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        let posted: SlackOk = self.post_form(
            "chat.postMessage",
            &[("channel", conversation_id), ("text", text)],
        )?;
        if !posted.ok {
            return Err(ProviderError::new(
                posted
                    .error
                    .unwrap_or_else(|| "chat.postMessage failed".into()),
            ));
        }
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        let marked: SlackOk = self.post_form(
            "conversations.mark",
            &[("channel", conversation_id), ("ts", "9999999999.000000")],
        )?;
        if !marked.ok {
            return Err(ProviderError::new(
                marked
                    .error
                    .unwrap_or_else(|| "conversations.mark failed".into()),
            ));
        }
        Ok(())
    }
}
