//! Babelfish: draft-only local LLM seam + MCP helpers (ADR-0013).

pub mod mcp;

use serde::Deserialize;
use serde_json::json;
use std::fmt;
use std::time::Duration;
use xbabel_core::{AccountId, ContextKind, DraftProposal, DraftProposalKind};
use xbabel_store::{DraftStore, StoreError};

/// Error from Babelfish LLM or draft helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BabelfishError {
    pub message: String,
}

impl BabelfishError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for BabelfishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for BabelfishError {}

/// Local LLM port for Babelfish summary / translate (ADR-0013).
///
/// Implementations must only receive whitelist payloads (thread/event text),
/// never tokens or keyring material. Product tests use [`FakeBabelfishLlm`].
pub trait BabelfishLlm {
    fn summarize(&self, text: &str) -> Result<String, BabelfishError>;
    fn translate(&self, text: &str, target_lang: &str) -> Result<String, BabelfishError>;
}

/// Deterministic stand-in for CI — no network.
#[derive(Debug, Default, Clone, Copy)]
pub struct FakeBabelfishLlm;

impl BabelfishLlm for FakeBabelfishLlm {
    fn summarize(&self, text: &str) -> Result<String, BabelfishError> {
        Ok(format!("[fake-summary] {text}"))
    }

    fn translate(&self, text: &str, target_lang: &str) -> Result<String, BabelfishError> {
        Ok(format!("[fake-translate:{target_lang}] {text}"))
    }
}

/// Refusal for an Ollama URL that is plain http to another machine (audit B8): whole
/// **Conversation**s go there, so plain http stays on this computer.
pub const OLLAMA_NOT_LOCAL: &str = "ollama: plain http only to this machine, or https";

/// Live Ollama HTTP client (`/api/chat`). `base_url` is injectable for mock HTTP in CI.
pub struct OllamaHttpLlm {
    base_url: String,
    model: String,
    client: reqwest::blocking::Client,
}

impl OllamaHttpLlm {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .expect("reqwest client");
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            model: model.into(),
            client,
        }
    }

    fn chat(&self, system: &str, user: &str) -> Result<String, BabelfishError> {
        if !xbabel_core::web_credentials::may_carry_credentials(&self.base_url) {
            return Err(BabelfishError::new(OLLAMA_NOT_LOCAL));
        }
        let url = format!("{}/api/chat", self.base_url);
        let payload = json!({
            "model": self.model,
            "stream": false,
            "messages": [
                {"role": "system", "content": system},
                {"role": "user", "content": user},
            ],
        });
        let resp = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .body(payload.to_string())
            .send()
            .map_err(|err| BabelfishError::new(format!("ollama chat: {err}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .map_err(|err| BabelfishError::new(format!("ollama chat body: {err}")))?;
        if !status.is_success() {
            return Err(BabelfishError::new(format!(
                "ollama chat HTTP {status}: {text}"
            )));
        }
        let parsed: OllamaChatResponse = serde_json::from_str(&text)
            .map_err(|err| BabelfishError::new(format!("ollama chat json: {err}")))?;
        let content = parsed
            .message
            .map(|m| m.content)
            .filter(|c| !c.is_empty())
            .ok_or_else(|| BabelfishError::new("ollama chat: empty message content"))?;
        Ok(content)
    }
}

#[derive(Debug, Deserialize)]
struct OllamaChatResponse {
    message: Option<OllamaChatMessage>,
}

#[derive(Debug, Deserialize)]
struct OllamaChatMessage {
    content: String,
}

impl BabelfishLlm for OllamaHttpLlm {
    fn summarize(&self, text: &str) -> Result<String, BabelfishError> {
        self.chat(
            "Summarise the following thread in one short paragraph. Use only the provided text. Never invent secrets or tokens.",
            text,
        )
    }

    fn translate(&self, text: &str, target_lang: &str) -> Result<String, BabelfishError> {
        self.chat(
            &format!(
                "Translate the following text to {target_lang}. Reply with the translation only. Use only the provided text. Never invent secrets or tokens."
            ),
            text,
        )
    }
}

impl From<StoreError> for BabelfishError {
    fn from(err: StoreError) -> Self {
        Self::new(err.message)
    }
}

/// Targeting fields for a summary/translate **DraftProposal** written via `DraftStore`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftTarget {
    pub id: String,
    pub context_id: ContextKind,
    pub account_id: AccountId,
    pub conversation_id: Option<String>,
}

fn chat_reply_draft(target: &DraftTarget, body: String) -> DraftProposal {
    DraftProposal {
        id: target.id.clone(),
        kind: DraftProposalKind::ChatReply,
        context_id: target.context_id,
        account_id: target.account_id.clone(),
        conversation_id: target.conversation_id.clone(),
        body,
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    }
}

/// Summarise whitelist thread/event text and persist a **ChatReply** [`DraftProposal`].
pub fn create_summary_draft<L: BabelfishLlm + ?Sized, S: DraftStore + ?Sized>(
    llm: &L,
    store: &mut S,
    target: &DraftTarget,
    whitelist_text: &str,
) -> Result<DraftProposal, BabelfishError> {
    let body = llm.summarize(whitelist_text)?;
    let draft = chat_reply_draft(target, body);
    store.create_draft(&draft)?;
    Ok(draft)
}

/// Translate whitelist thread/event text and persist a **ChatReply** [`DraftProposal`].
pub fn create_translate_draft<L: BabelfishLlm + ?Sized, S: DraftStore + ?Sized>(
    llm: &L,
    store: &mut S,
    target: &DraftTarget,
    whitelist_text: &str,
    target_lang: &str,
) -> Result<DraftProposal, BabelfishError> {
    let body = llm.translate(whitelist_text, target_lang)?;
    let draft = chat_reply_draft(target, body);
    store.create_draft(&draft)?;
    Ok(draft)
}
