//! Unread counts and latest line for the Slack inbox, filled after memberships are listed.

use super::SlackHttpChatProvider;
use serde::Deserialize;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use xbabel_core::{ConversationKind, ConversationSummary, ProviderError};

const ENRICHMENT_INTERVAL_SECS: i64 = 60;
/// Conversations enriched in one minute. Remainder waits until the next minute.
const ENRICHMENT_BUDGET: usize = 2;

#[derive(Debug, Default)]
pub(super) struct InboxEnrichment {
    last_pass_epoch_secs: Option<i64>,
    preview: HashMap<String, CachedPreview>,
    dropped: std::collections::HashSet<String>,
    enriched_ok: std::collections::HashSet<String>,
    remainder: Vec<String>,
}

#[derive(Debug, Clone)]
struct CachedPreview {
    unread_count: u32,
    latest_line: String,
}

#[derive(Debug, Deserialize)]
struct InfoResp {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    channel: Option<InfoChannel>,
}

#[derive(Debug, Deserialize)]
struct InfoChannel {
    #[serde(default)]
    unread_count_display: u32,
    #[serde(default)]
    latest: Option<InfoLatest>,
    #[serde(default)]
    last_read: Option<String>,
}

#[derive(Debug, Deserialize)]
struct HistResp {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    messages: Vec<HistMsg>,
}

#[derive(Debug, Deserialize)]
struct HistMsg {
    #[serde(default)]
    ts: String,
    #[serde(default)]
    user: Option<String>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    subtype: Option<String>,
    #[serde(default)]
    files: Vec<serde_json::Value>,
}

/// Membership notices, and what is left of a deleted message: no line of the list.
fn no_latest_line(subtype: Option<&str>) -> bool {
    matches!(
        subtype,
        Some("channel_join" | "channel_leave" | "group_join" | "group_leave" | "tombstone")
    )
}

fn latest_line_from_info(latest: Option<&InfoLatest>) -> Option<String> {
    let latest = latest?;
    if no_latest_line(latest.subtype.as_deref()) {
        return None;
    }
    if !latest.text.is_empty() {
        return Some(latest.text.clone());
    }
    if !latest.files.is_empty() {
        return Some(super::SLACK_FILE_LATEST_LINE.to_string());
    }
    None
}

#[derive(Debug, Deserialize)]
struct InfoLatest {
    #[serde(default)]
    text: String,
    #[serde(default)]
    subtype: Option<String>,
    #[serde(default)]
    files: Vec<serde_json::Value>,
}

impl SlackHttpChatProvider {
    pub(super) fn preview_listed_inbox(
        &self,
        listed: Vec<ConversationSummary>,
    ) -> Vec<ConversationSummary> {
        self.filter_dropped(self.apply_cached_preview(listed))
    }

    pub(super) fn enrichment_is_due(&self) -> bool {
        !self.enrichment_pass_is_fresh(self.enrichment_now_epoch_secs())
    }

    pub(super) fn enrich_or_reuse_inbox(
        &self,
        listed: Vec<ConversationSummary>,
    ) -> Vec<ConversationSummary> {
        let now = self.enrichment_now_epoch_secs();
        if self.enrichment_pass_is_fresh(now) {
            return self.preview_listed_inbox(listed);
        }
        let mut enriched = self.enrich_inbox_conversations(listed);
        self.store_enrichment_pass(now, &enriched);
        let dropped = self
            .inbox_enrichment
            .lock()
            .ok()
            .map(|state| state.dropped.clone())
            .unwrap_or_default();
        enriched.retain(|chat| !dropped.contains(&chat.id));
        enriched
    }

    fn filter_dropped(&self, listed: Vec<ConversationSummary>) -> Vec<ConversationSummary> {
        let Ok(state) = self.inbox_enrichment.lock() else {
            return listed;
        };
        listed
            .into_iter()
            .filter(|chat| !state.dropped.contains(&chat.id))
            .collect()
    }

    fn enrichment_now_epoch_secs(&self) -> i64 {
        if let Ok(stored) = self.now_epoch_secs.lock()
            && let Some(now) = *stored
        {
            return now;
        }
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs() as i64)
            .unwrap_or(0)
    }

    fn enrichment_pass_is_fresh(&self, now: i64) -> bool {
        self.inbox_enrichment
            .lock()
            .ok()
            .and_then(|state| state.last_pass_epoch_secs)
            .is_some_and(|last| now.saturating_sub(last) < ENRICHMENT_INTERVAL_SECS)
    }

    fn apply_cached_preview(
        &self,
        mut listed: Vec<ConversationSummary>,
    ) -> Vec<ConversationSummary> {
        let Ok(state) = self.inbox_enrichment.lock() else {
            return listed;
        };
        for chat in &mut listed {
            if let Some(preview) = state.preview.get(&chat.id) {
                chat.unread_count = preview.unread_count;
                chat.latest_line = preview.latest_line.clone();
            }
        }
        listed
    }

    fn store_enrichment_pass(&self, now: i64, listed: &[ConversationSummary]) {
        let Ok(mut state) = self.inbox_enrichment.lock() else {
            return;
        };
        state.last_pass_epoch_secs = Some(now);
        state.dropped = listed
            .iter()
            .filter(|chat| {
                state.enriched_ok.contains(&chat.id)
                    && chat.latest_line.is_empty()
                    && chat.unread_count == 0
            })
            .map(|chat| chat.id.clone())
            .collect();
        state.preview = listed
            .iter()
            .map(|chat| {
                (
                    chat.id.clone(),
                    CachedPreview {
                        unread_count: chat.unread_count,
                        latest_line: chat.latest_line.clone(),
                    },
                )
            })
            .collect();
    }

    pub(super) fn enrich_inbox_conversations(
        &self,
        mut listed: Vec<ConversationSummary>,
    ) -> Vec<ConversationSummary> {
        listed.sort_by(|left, right| {
            self.listed_updated_secs(&right.id)
                .cmp(&self.listed_updated_secs(&left.id))
        });
        let remainder = self
            .inbox_enrichment
            .lock()
            .ok()
            .map(|state| state.remainder.clone())
            .unwrap_or_default();
        let remainder_only = !remainder.is_empty();
        let mut succeeded = std::collections::HashSet::new();
        let mut leftover = Vec::new();
        let mut budget = ENRICHMENT_BUDGET;
        for chat in &mut listed {
            let due = !remainder_only || remainder.iter().any(|id| id == &chat.id);
            if !due || budget == 0 {
                self.restore_cached_preview(chat);
                if due {
                    leftover.push(chat.id.clone());
                }
                continue;
            }
            let enriched = if chat.kind == ConversationKind::Direct {
                self.enrich_direct(chat)
            } else if chat.kind == ConversationKind::Group {
                self.enrich_group(chat)
            } else {
                true
            };
            budget = budget.saturating_sub(1);
            if enriched {
                succeeded.insert(chat.id.clone());
            } else {
                self.restore_cached_preview(chat);
                leftover.push(chat.id.clone());
            }
        }
        if let Ok(mut state) = self.inbox_enrichment.lock() {
            state.enriched_ok = succeeded;
            state.remainder = leftover;
        }
        listed
    }

    fn enrich_direct(&self, chat: &mut ConversationSummary) -> bool {
        let Ok(info) = self.direct_info(&chat.id) else {
            return false;
        };
        chat.unread_count = info.unread_count_display;
        if let Some(line) = latest_line_from_info(info.latest.as_ref()) {
            chat.latest_line = self.readable_latest(&line);
        } else if let Ok(line) = self.latest_chat_line(&chat.id) {
            chat.latest_line = line;
        }
        true
    }

    fn enrich_group(&self, chat: &mut ConversationSummary) -> bool {
        let unread = self.group_unread(&chat.id);
        let line = self.latest_chat_line(&chat.id);
        if unread.is_err() && line.is_err() {
            return false;
        }
        if let Ok(unread) = unread {
            chat.unread_count = unread;
        }
        if let Ok(line) = line {
            chat.latest_line = line;
        }
        true
    }

    fn restore_cached_preview(&self, chat: &mut ConversationSummary) {
        let Ok(state) = self.inbox_enrichment.lock() else {
            return;
        };
        if let Some(preview) = state.preview.get(&chat.id) {
            chat.unread_count = preview.unread_count;
            chat.latest_line = preview.latest_line.clone();
        }
    }

    fn direct_info(&self, conversation_id: &str) -> Result<InfoChannel, ProviderError> {
        let info: InfoResp =
            self.get_json("conversations.info", &[("channel", conversation_id)])?;
        if !info.ok {
            return Err(ProviderError::new(
                info.error
                    .unwrap_or_else(|| "conversations.info failed".into()),
            ));
        }
        info.channel
            .ok_or_else(|| ProviderError::new("conversations.info missing channel"))
    }

    fn group_unread(&self, conversation_id: &str) -> Result<u32, ProviderError> {
        let info = self.direct_info(conversation_id)?;
        let last_read = info.last_read.unwrap_or_default();
        let last_read_ts = last_read.parse::<f64>().unwrap_or(0.0);
        let signed_in = self.signed_in_user()?;
        let hist: HistResp = self.get_json(
            "conversations.history",
            &[("channel", conversation_id), ("limit", "100")],
        )?;
        if !hist.ok {
            return Err(ProviderError::new(
                hist.error
                    .unwrap_or_else(|| "conversations.history failed".into()),
            ));
        }
        let mut unread = 0u32;
        for message in hist.messages {
            let ts = message.ts.parse::<f64>().unwrap_or(0.0);
            if ts <= last_read_ts {
                break;
            }
            if message.user.as_deref() == Some(signed_in.as_str()) {
                continue;
            }
            unread += 1;
            if unread >= 99 {
                break;
            }
        }
        Ok(unread)
    }

    fn latest_chat_line(&self, conversation_id: &str) -> Result<String, ProviderError> {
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
        for message in hist.messages {
            if no_latest_line(message.subtype.as_deref()) {
                continue;
            }
            if !message.text.is_empty() {
                return Ok(self.readable_latest(&message.text));
            }
            if !message.files.is_empty() {
                return Ok(super::SLACK_FILE_LATEST_LINE.to_string());
            }
        }
        Ok(String::new())
    }

    fn readable_latest(&self, raw: &str) -> String {
        super::markup::readable_latest_line(raw, |user| self.cached_name(user))
    }

    fn listed_updated_secs(&self, conversation_id: &str) -> i64 {
        self.activity
            .lock()
            .ok()
            .and_then(|activity| activity.listed.get(conversation_id).copied())
            .unwrap_or(0)
    }
}
