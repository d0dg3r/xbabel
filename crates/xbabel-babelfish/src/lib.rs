//! Babelfish: draft-only local LLM seam + MCP helpers (ADR-0013).

pub mod mcp;

use std::fmt;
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
pub fn create_summary_draft<L: BabelfishLlm, S: DraftStore>(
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
pub fn create_translate_draft<L: BabelfishLlm, S: DraftStore>(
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
