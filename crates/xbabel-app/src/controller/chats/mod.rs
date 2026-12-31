use chrono::Timelike;

use super::*;
use crate::surface::monogram;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionUse {
    Down,
    TeamsClient,
    InCall,
    BorrowedByMeeting,
}

/// Why the **Hub** started an Account's background archive walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ArchiveWalkPurpose {
    /// The Org sync's first walk to the oldest page.
    FirstWalk,
    /// The walk that checks a finished archive, at most every [`ARCHIVE_RECHECK_TICKS`].
    Recheck,
    /// «Weitere laden…»: the next older page.
    NextPage,
}

/// One-second ticks between two rechecks of a finished archive (network-off-the-hub-tick).
pub(super) const ARCHIVE_RECHECK_TICKS: u64 = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenThread {
    pub conversation_id: String,
    pub lines: Vec<ChatLine>,
}

/// Which side of an open **Conversation** or **Channel** a message sits on.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessagePlacement {
    Right,
    Left,
}

/// One left-aligned **Pro-Stream** row in an open **Conversation** or **Channel** (ADR-0025).
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProStreamMessage {
    pub line_index: usize,
    pub from_self: bool,
    pub grouped: bool,
    pub author_label: String,
    pub initials: String,
}

/// Explicit composer sender identity shown above the input to prevent wrong-account replies (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComposerIdentity {
    pub prefix: &'static str,
    pub account_provider: String,
    pub full_label: String,
}

/// Pending **Babelfish** `ChatReply` **DraftProposal** matching the currently open **Conversation** (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineConversationDraft {
    pub draft_id: String,
    pub conversation_id: String,
    pub body: String,
}

/// Upcoming shared **UnifiedEvent** row shown in the right **Context Inspector** (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectorEventRow {
    pub event_id: String,
    pub title: String,
    pub time_label: String,
    pub source_color_hex: String,
}

/// Linked **MailMessage** row shown in the right **Context Inspector** (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InspectorMailRow {
    pub message_id: String,
    pub subject: String,
    pub snippet: String,
    pub date_label: String,
}

/// Quick action available in the right **Context Inspector** (ADR-0025).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InspectorQuickAction {
    Call,
    Calendar,
    Mail,
}

/// Projected **Participant**, shared **UnifiedEvent**s, and linked **MailMessage**s for the right **Context Inspector** (ADR-0025).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextInspectorView {
    pub conversation_id: String,
    pub account_id: AccountId,
    pub display_name: String,
    pub initials: String,
    pub subtitle: String,
    pub email: Option<String>,
    pub presence: Option<PresenceStatus>,
    pub presence_label: &'static str,
    pub local_time_label: String,
    pub can_call: bool,
    pub shared_events: Vec<InspectorEventRow>,
    pub linked_mails: Vec<InspectorMailRow>,
}

/// A **CodeBlock** on the open **Conversation** or **Channel**.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenCodeBlock {
    pub source: String,
    pub language: Option<String>,
    pub copy_source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallBanner {
    pub account_id: AccountId,
    pub state: CallState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallCameraOption {
    pub choice: xbabel_core::DeviceChoice,
    pub label: String,
    pub selected: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallNoiseOption {
    pub mode: xbabel_core::NoiseSuppression,
    pub label: &'static str,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallAudioDeviceOption {
    pub choice: xbabel_core::DeviceChoice,
    pub label: String,
    pub selected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallAudioPopoverState {
    pub button_label: &'static str,
    pub noise_heading: &'static str,
    pub noise_options: [CallNoiseOption; 3],
    pub microphone_heading: &'static str,
    pub inputs: Vec<CallAudioDeviceOption>,
    pub speaker_heading: &'static str,
    pub outputs: Vec<CallAudioDeviceOption>,
    pub refresh_label: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHealthIndicator {
    pub level: xbabel_core::NetworkLevel,
    pub level_label: &'static str,
    pub round_trip_ms: u32,
    pub packet_loss_tenths_percent: u16,
    pub cpu_limited: bool,
    pub limitation: xbabel_core::CallHealthLimitation,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallShareToolbarState {
    pub sharing: bool,
    pub picker: xbabel_core::SharePicker,
    pub toggle_label: &'static str,
    pub portal_screen_label: &'static str,
    pub portal_window_label: &'static str,
    pub sources: Vec<xbabel_core::ShareSource>,
    pub local_share_label: Option<String>,
    pub computer_audio_disabled: bool,
}

/// One **Participant** of the live **Call** with the markers its **Provider** reported.
/// `None` where the **Provider** reports no mute or camera state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallParticipantRow {
    pub participant: xbabel_core::Participant,
    pub muted: Option<bool>,
    pub camera: Option<bool>,
    pub dominant_speaker: bool,
    /// The reaction this **Participant** just sent, shown for a short time.
    pub reaction: Option<xbabel_core::CallReaction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallRemoteTile {
    pub participant_id: String,
    pub display_name: String,
    /// «Extern», «Gast» or «Nicht verifiziert», drawn apart from the name.
    pub origin_mark: Option<&'static str>,
    pub image: Option<String>,
    pub video_key: xbabel_core::VideoKey,
    pub has_video: bool,
    /// `None` when the **Provider** reports no mute state for this **Participant**.
    pub muted: Option<bool>,
    pub dominant_speaker: bool,
    /// The reaction this **Participant** just sent, shown for a short time.
    pub reaction: Option<xbabel_core::CallReaction>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallSelfViewPip {
    pub video_key: xbabel_core::VideoKey,
    pub label: String,
    pub mirrored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallStageLayout {
    TileGrid,
    CameraStripAboveShare,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallSharedScreenStage {
    pub video_key: xbabel_core::VideoKey,
    pub sharer_name: String,
    pub is_local: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallStageViewModel {
    pub account_id: AccountId,
    pub layout: CallStageLayout,
    pub remote_tiles: Vec<CallRemoteTile>,
    pub shared_screen: Option<CallSharedScreenStage>,
    pub self_view_pip: Option<CallSelfViewPip>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallActions {
    pub answer: bool,
    pub reject: bool,
    pub mute: bool,
    pub hangup: bool,
}

/// Top banner model for an incoming **Call** with caller identity and Audio/Video choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingCallBanner {
    pub account_id: AccountId,
    pub caller_name: String,
    pub video: bool,
    pub media_indicator_label: &'static str,
    pub accept_audio_label: &'static str,
    pub accept_video_label: &'static str,
    pub reject_label: &'static str,
    pub is_group: bool,
    pub subject: Option<String>,
    pub title: String,
}

/// Compact active-**Call** top bar shown while navigating non-Call Hub pages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveCallTopBar {
    pub account_id: AccountId,
    pub state: CallState,
    pub label: String,
    pub muted: bool,
    pub back_to_call_label: &'static str,
    pub mute_toggle_label: &'static str,
    pub hangup_label: &'static str,
}

/// Mail and status of the other person on an open Teams 1:1, keyed by participant id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenChatPeer {
    pub email: Option<String>,
    pub presence: Option<PresenceStatus>,
}

/// Direct Audio (**Anrufen**) and Video (**Video**) actions on a 1:1 **Conversation** header or **DirectoryPerson** hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectCallActions {
    pub can_dial: bool,
    pub wave2_unavailable: bool,
    pub audio_label: &'static str,
    pub video_label: &'static str,
}

/// One row in the compact **DirectoryPerson** search dropdown (Call toolbar & Chats).
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct DirectoryDropdownRow {
    pub directory_person: xbabel_core::DirectoryPerson,
    pub context: ContextKind,
    pub account_label: String,
    pub linked_person_id: Option<xbabel_core::PersonId>,
    pub chat_label: &'static str,
    pub call_actions: Option<DirectCallActions>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubAlert {
    pub badge: bool,
    pub sound: bool,
    pub desktop: bool,
    /// **Account** of the **Conversation** a desktop chat notice click opens.
    pub account_id: Option<AccountId>,
    /// **Conversation** a desktop chat notice click opens.
    pub conversation_id: Option<String>,
}

/// One **DirectoryPerson** hit plus an optional linked **Person** (never an AddressBook write).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorySearchHit {
    pub directory_person: xbabel_core::DirectoryPerson,
    pub linked_person_id: Option<xbabel_core::PersonId>,
}

/// Triage filter tab for the unified **Chats** list (ADR-0025).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ChatTriageTab {
    #[default]
    All,
    Unread,
    Mentions,
}

/// Live per-tab counts for the **Chats** triage bar under the active **Context** and query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatTriageCounts {
    pub all: usize,
    pub unread: usize,
    pub mentions: usize,
}

/// The **Chats**, **Groups**, or **Channels** list header: section icon and unread rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatListHeader {
    pub icon: crate::surface::LucideIcon,
    pub unread_rows: usize,
}

/// One Chats list row: **Provider** micro-badge, avatar/initials, presence, Direct **Participant** email, and preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatListRow {
    pub conversation_id: String,
    pub account_id: AccountId,
    pub title: String,
    pub account_badge: String,
    pub provider: ProviderKind,
    pub provider_micro_icon: crate::surface::ProviderMicroIcon,
    pub presence: Option<PresenceStatus>,
    pub presence_label: Option<&'static str>,
    pub direct_participant_email: Option<String>,
    pub initials: String,
    pub image: Option<String>,
    pub preview: String,
    pub time: String,
    pub unread_count: u32,
    pub mentioned: bool,
    pub selected: bool,
    pub meeting_label: Option<String>,
}

/// One Channels list row: title, **Provider** micro-icon, latest line and its time, unread count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelListRow {
    pub channel_id: String,
    pub account_id: AccountId,
    pub title: String,
    pub provider_micro_icon: crate::surface::ProviderMicroIcon,
    /// Time of the latest message; empty when the **Provider** has none.
    pub time: String,
    pub image: Option<String>,
    pub latest_line: String,
    pub unread_count: u32,
    pub selected: bool,
}

pub(crate) fn contains_chat_mention(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    for (idx, ch) in chars.iter().enumerate() {
        if *ch != '@' {
            continue;
        }
        let prev_ok = idx == 0 || {
            let prev = chars[idx - 1];
            !prev.is_alphanumeric() && prev != '_'
        };
        let next_ok = chars
            .get(idx + 1)
            .is_some_and(|next| next.is_alphanumeric() || *next == '_');
        if prev_ok && next_ok {
            return true;
        }
    }
    false
}

/// What the publishing Accounts agreed immediately before a Call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum PresenceBeforeCall {
    #[default]
    NoCall,
    NoAgreement,
    Agreed(PresenceStatus),
}

/// The tray **Presence** choice whose answers the Hub still waits for. Each choice gets the
/// next `sequence`; an answer that names another sequence belongs to an older choice.
#[derive(Debug, Default)]
pub(super) struct PresenceChoiceRound {
    sequence: u64,
    awaiting: Vec<AccountId>,
    accepted: usize,
    /// Rejecting Accounts; the notice names them in Account order, not in answer order.
    rejected: Vec<AccountId>,
}

/// How a tray **Presence** choice ended once every publishing Account answered or detached.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct SettledPresenceChoice {
    /// At least one Account accepted, so the choice stays.
    pub(super) any_accepted: bool,
    /// The rejecting Accounts, in answer order.
    pub(super) rejected: Vec<AccountId>,
}

impl PresenceChoiceRound {
    /// Opens the next round, awaiting `targets`. Returns the sequence of the new choice.
    pub(super) fn begin(&mut self, targets: Vec<AccountId>) -> u64 {
        self.sequence += 1;
        self.awaiting = targets;
        self.accepted = 0;
        self.rejected.clear();
        self.sequence
    }

    /// The round still waits for `account_id`.
    pub(super) fn awaits(&self, account_id: &AccountId) -> bool {
        self.awaiting.contains(account_id)
    }

    /// A round runs until every awaited Account answered or detached.
    pub(super) fn is_open(&self) -> bool {
        !self.awaiting.is_empty()
    }

    /// Notes one Account's answer. An answer of an older choice, or of an Account the round
    /// does not await, changes nothing.
    pub(super) fn note_answer(
        &mut self,
        account_id: &AccountId,
        sequence: u64,
        answer: Result<(), ProviderError>,
    ) {
        if sequence != self.sequence || !self.awaits(account_id) {
            return;
        }
        self.awaiting.retain(|awaiting| awaiting != account_id);
        match answer {
            Ok(()) => self.accepted += 1,
            Err(_) => self.rejected.push(account_id.clone()),
        }
    }

    /// Stops waiting for Accounts that `attached` no longer knows.
    pub(super) fn drop_detached(&mut self, attached: impl Fn(&AccountId) -> bool) {
        self.awaiting.retain(|awaiting| attached(awaiting));
    }

    /// The outcome once nobody is awaited. `None` while an answer is still out.
    pub(super) fn settle(&mut self) -> Option<SettledPresenceChoice> {
        if self.is_open() {
            return None;
        }
        Some(SettledPresenceChoice {
            any_accepted: self.accepted > 0,
            rejected: std::mem::take(&mut self.rejected),
        })
    }
}

mod archive_walk;
mod blocking_provider_worker;
mod call_chat_history;
mod call_from_chat;
mod call_media;
mod chat_list;
mod chat_providers;
mod chat_request;
mod conversation_actions;
mod message_actions;
mod message_reminders;
pub(crate) use message_actions::MessageActionsState;
pub use message_actions::{MessageAction, MessageActionKind, StreamBar};
pub(crate) use message_reminders::MessageReminders;
pub use message_reminders::{ReminderChoice, TodayReminderRow};
mod directory;
mod hub_tray;
mod jitsi_meeting_chat;
mod open_conversation;
mod open_conversation_refresh;
mod open_history;
mod open_read_receipts;
mod open_send;
mod pending_messages;
mod status_error;

#[cfg(test)]
pub(crate) use blocking_provider_worker::run_action;
pub(crate) use blocking_provider_worker::{BlockingProviderReads, BlockingProviderWorker};
pub(crate) use call_chat_history::CallChatHistory;
pub(crate) use conversation_actions::OpenActions;
pub(crate) use open_conversation_refresh::OpenSlackRefresh;
pub use open_history::HistoryMark;
pub(crate) use open_history::OpenHistory;
pub(crate) use open_read_receipts::OpenReadReceipts;
pub use pending_messages::PendingMark;
pub(crate) use pending_messages::PendingSends;
pub(crate) use pending_messages::has_local_line_id;
pub use status_error::StatusErrorKind;
pub(super) use status_error::StatusErrorOrigin;
pub(in crate::controller) use status_error::provider_plain_name;
#[cfg(test)]
pub(in crate::controller) use status_error::take_written_error_log_lines;
pub(in crate::controller) use status_error::write_error_log_line;

fn chat_list_time(epoch_secs: Option<i64>) -> String {
    epoch_secs
        .and_then(|secs| chrono::DateTime::from_timestamp(secs, 0))
        .map(|instant| {
            instant
                .with_timezone(&chrono::Local)
                .format("%H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

fn chat_list_preview(
    latest_line: &str,
    unlabeled_code: &str,
    split_blocks: fn(&str) -> xbabel_core::SplitMessage,
) -> String {
    let split = split_blocks(latest_line);
    if !split.text.trim().is_empty() {
        return split.text;
    }
    let language = split.code_blocks.iter().find_map(|part| match part {
        xbabel_core::MessagePart::CodeBlock {
            language: Some(language),
            ..
        } if !language.is_empty() => Some(language.clone()),
        _ => None,
    });
    if let Some(language) = language {
        return language;
    }
    let only_code = split
        .code_blocks
        .iter()
        .any(|part| matches!(part, xbabel_core::MessagePart::CodeBlock { .. }));
    if only_code {
        return unlabeled_code.to_string();
    }
    latest_line.to_string()
}

fn format_inspector_local_time(epoch_secs: i64) -> String {
    chrono::Local
        .timestamp_opt(epoch_secs, 0)
        .single()
        .map(|dt| dt.format("%H:%M %Z").to_string())
        .or_else(|| {
            chrono::DateTime::from_timestamp(epoch_secs, 0)
                .map(|dt| dt.format("%H:%M UTC").to_string())
        })
        .unwrap_or_default()
}

fn format_inspector_event_time(start_epoch_secs: i64, end_epoch_secs: i64) -> String {
    let start = chrono::Local.timestamp_opt(start_epoch_secs, 0).single();
    let end = chrono::Local.timestamp_opt(end_epoch_secs, 0).single();
    match (start, end) {
        (Some(s), Some(e)) => format!(
            "{} · {}–{}",
            s.format("%d.%m."),
            s.format("%H:%M"),
            e.format("%H:%M")
        ),
        _ => String::new(),
    }
}

fn format_inspector_mail_date(epoch_secs: i64) -> String {
    chrono::Local
        .timestamp_opt(epoch_secs, 0)
        .single()
        .map(|dt| dt.format("%d.%m.%Y").to_string())
        .unwrap_or_default()
}

fn upsert_chat_line(lines: &mut Vec<ChatLine>, line: ChatLine) -> bool {
    if let Some(existing) = lines.iter_mut().find(|existing| existing.id == line.id) {
        *existing = line;
        false
    } else {
        lines.push(line);
        true
    }
}

/// Plain Return sends the trimmed draft. Shift+Return and blank text do not.
pub fn composer_text_on_enter(shift: bool, value: &str) -> Option<String> {
    if shift {
        return None;
    }
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_owned())
    }
}

/// Insert a fenced code block template and return `(updated_text, cursor_line_0_based)`
/// pointing to the empty line inside the fences.
pub fn insert_code_fence(current: &str) -> (String, u32) {
    if current.is_empty() {
        ("```\n\n```".to_string(), 1)
    } else {
        let prefix = if current.ends_with('\n') {
            current.to_string()
        } else {
            format!("{current}\n")
        };
        let cursor_line = prefix.bytes().filter(|&b| b == b'\n').count() as u32 + 1;
        (format!("{prefix}```\n\n```"), cursor_line)
    }
}

/// True when a file attachment name has a raster image extension that GPUI can render inline.
pub fn is_image_filename(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".png")
        || lower.ends_with(".jpg")
        || lower.ends_with(".jpeg")
        || lower.ends_with(".gif")
        || lower.ends_with(".webp")
}

/// Map Teams/chat reaction keys (`heart`, `like`, …) to unicode emojis.
pub fn format_reaction_emoji(key: &str) -> String {
    match key.trim().to_ascii_lowercase().as_str() {
        "like" | "thumbsup" | "+1" => "👍".into(),
        "heart" | "love" => "❤️".into(),
        "laugh" | "joy" => "😂".into(),
        "surprised" | "wow" => "😮".into(),
        "sad" | "cry" => "😢".into(),
        "angry" => "😡".into(),
        "yes" | "check" => "✅".into(),
        "no" => "❌".into(),
        "eyes" => "👀".into(),
        "tada" | "party" => "🎉".into(),
        "fire" => "🔥".into(),
        other => other.to_string(),
    }
}

/// Extract concise human-readable lines from an Adaptive Card JSON payload.
pub fn summarize_adaptive_card(content_json: &str) -> Vec<String> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(content_json) else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    collect_card_text(&val, &mut lines);
    lines
}

fn strip_inline_html_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.trim().to_string()
}

fn collect_card_text(node: &serde_json::Value, out: &mut Vec<String>) {
    if out.len() >= 10 {
        return;
    }
    match node {
        serde_json::Value::Object(map) => {
            if let Some(title) = map.get("title").and_then(serde_json::Value::as_str) {
                let t = strip_inline_html_tags(title);
                if !t.is_empty() && !out.iter().any(|existing| existing == &t) {
                    out.push(t);
                }
            }
            if let Some(text) = map.get("text").and_then(serde_json::Value::as_str) {
                let t = strip_inline_html_tags(text);
                if !t.is_empty() && !out.iter().any(|existing| existing == &t) {
                    out.push(t);
                }
            }
            if let Some(inlines) = map.get("inlines").and_then(serde_json::Value::as_array) {
                let mut combined = String::new();
                for run in inlines {
                    if let Some(s) = run
                        .as_str()
                        .or_else(|| run.get("text").and_then(serde_json::Value::as_str))
                    {
                        combined.push_str(s);
                    }
                }
                let cleaned = strip_inline_html_tags(&combined);
                if !cleaned.is_empty() && !out.iter().any(|existing| existing == &cleaned) {
                    out.push(cleaned);
                }
            }
            if let Some(facts) = map.get("facts").and_then(serde_json::Value::as_array) {
                for fact in facts {
                    let k = fact
                        .get("title")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("")
                        .trim();
                    let v = fact
                        .get("value")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("")
                        .trim();
                    if !k.is_empty() && !v.is_empty() {
                        out.push(format!("{k}: {v}"));
                    }
                }
            }
            for key in ["body", "items", "columns", "card"] {
                if let Some(child) = map.get(key) {
                    collect_card_text(child, out);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_card_text(item, out);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
