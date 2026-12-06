use chrono::Timelike;

use super::frame::initials_from_name;
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionUse {
    Down,
    TeamsClient,
    InCall,
    BorrowedByMeeting,
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallRemoteTile {
    pub participant_id: String,
    pub display_name: String,
    pub video_key: xbabel_core::VideoKey,
    pub has_video: bool,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HubAlert {
    pub badge: bool,
    pub sound: bool,
    pub desktop: bool,
}

/// The one ringtone built into the Hub. Not a file and not a desktop sound theme.
pub const HUB_RINGTONE_SAMPLES: &[i16] = &[0, 8_000, 16_000, 8_000, 0, -8_000, -16_000, -8_000];

/// Ringtone playing on the saved speaker while a Call is ringing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallRingtone {
    pub speaker: xbabel_core::DeviceChoice,
    pub samples: &'static [i16],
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

/// One Channels list row: title, **Account** badge, latest line, and unread count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelListRow {
    pub channel_id: String,
    pub title: String,
    pub account_badge: String,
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

impl HubController {
    /// Channels has a filter and no triage. Chats and Groups each keep a triage tab.
    pub fn list_shows_triage(&self) -> bool {
        matches!(self.section, HubSection::Chats | HubSection::Groups)
    }

    pub fn chat_triage_tab(&self) -> ChatTriageTab {
        match self.section {
            HubSection::Groups => self.groups_triage_tab,
            HubSection::Channels => ChatTriageTab::All,
            _ => self.chat_triage_tab,
        }
    }

    pub fn set_chat_triage_tab(&mut self, tab: ChatTriageTab) {
        match self.section {
            HubSection::Groups => self.groups_triage_tab = tab,
            HubSection::Channels => {}
            _ => self.chat_triage_tab = tab,
        }
    }

    pub fn chat_filter_query(&self) -> &str {
        self.stream.filter()
    }

    pub fn set_chat_filter_query(&mut self, query: &str) {
        self.stream.set_icon(self.section);
        self.stream.set_filter(query);
    }

    #[cfg(test)]
    pub(crate) fn conversation_stream(&self) -> &stream::Stream {
        &self.stream
    }

    pub fn selected_conversation_id(&self) -> Option<&str> {
        self.selected_conversation_id.as_deref().or_else(|| {
            self.open_thread
                .as_ref()
                .map(|t| t.conversation_id.as_str())
        })
    }

    /// Step the active icon's list via `J` (next) / `K` (previous), including **Channel** rows.
    /// Wraps cleanly. Returns `false` while a text input is focused, off those three icons, or on an empty list.
    pub fn step_chat_selection_by_key(&mut self, key: &str, text_input_focused: bool) -> bool {
        if text_input_focused {
            return false;
        }
        let delta: isize = if key.eq_ignore_ascii_case("j") {
            1
        } else if key.eq_ignore_ascii_case("k") {
            -1
        } else {
            return false;
        };
        let ids: Vec<String> = match self.section {
            HubSection::Chats => self
                .chat_list_rows()
                .into_iter()
                .map(|row| row.conversation_id)
                .collect(),
            HubSection::Groups => self
                .group_list_rows()
                .into_iter()
                .map(|row| row.conversation_id)
                .collect(),
            HubSection::Channels => self
                .channel_list_rows()
                .into_iter()
                .map(|row| row.channel_id)
                .collect(),
            _ => return false,
        };
        if ids.is_empty() {
            return false;
        }
        let len = ids.len();
        let next_idx = match self
            .selected_conversation_id()
            .and_then(|current| ids.iter().position(|id| id == current))
        {
            Some(idx) => {
                if delta > 0 {
                    (idx + 1) % len
                } else {
                    (idx + len - 1) % len
                }
            }
            None => {
                if delta > 0 {
                    0
                } else {
                    len - 1
                }
            }
        };
        let next_id = ids[next_idx].clone();
        self.selected_conversation_id = Some(next_id.clone());
        let saved_error = self.chat_error.clone();
        let opened = if self.section == HubSection::Channels {
            self.open_channel(&next_id)
        } else {
            self.open_conversation(&next_id)
        };
        if opened.is_err() {
            self.chat_error = saved_error;
        }
        true
    }

    pub fn chat_triage_counts(&self) -> ChatTriageCounts {
        let icon = if self.section == HubSection::Groups {
            HubSection::Groups
        } else {
            HubSection::Chats
        };
        let base = self.icon_query_matches(icon);
        let all = base.len();
        let unread = base.iter().filter(|chat| chat.unread_count > 0).count();
        let mentions = base
            .iter()
            .filter(|chat| contains_chat_mention(&chat.latest_line))
            .count();
        ChatTriageCounts {
            all,
            unread,
            mentions,
        }
    }

    pub fn visible_conversations(&self) -> Vec<&ConversationSummary> {
        let mut visible: Vec<&ConversationSummary> = self
            .cached_conversations
            .iter()
            .filter(|chat| {
                self.context_filter.matches(chat.context) && !self.conversation_is_hidden(chat)
            })
            .collect();
        visible.sort_by(|left, right| {
            self.conversation_is_pinned(right)
                .cmp(&self.conversation_is_pinned(left))
                .then_with(|| {
                    self.conversation_activity(right)
                        .cmp(&self.conversation_activity(left))
                })
                .then_with(|| left.title.cmp(&right.title))
        });
        visible
    }

    fn conversation_is_pinned(&self, chat: &ConversationSummary) -> bool {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == &chat.account_id)
            .is_some_and(|provider| provider.conversation_pinned(&chat.id))
    }

    fn conversation_is_muted(&self, chat: &ConversationSummary) -> bool {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == &chat.account_id)
            .is_some_and(|provider| provider.conversation_muted(&chat.id))
    }

    fn conversation_is_hidden(&self, chat: &ConversationSummary) -> bool {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == &chat.account_id)
            .is_some_and(|provider| provider.conversation_hidden(&chat.id))
    }

    fn conversation_activity(&self, chat: &ConversationSummary) -> Option<i64> {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == &chat.account_id)
            .and_then(|provider| provider.latest_message_epoch_secs(&chat.id))
    }

    fn chat_preview(&self, chat: &xbabel_core::ConversationSummary) -> String {
        let body = chat_list_preview(&chat.latest_line, self.chats_code_block_label());
        if !chat.latest_from_self || body.is_empty() {
            return body;
        }
        let prefix = match self.interface_language {
            InterfaceLanguage::German => "Du",
            InterfaceLanguage::English => "You",
        };
        format!("{prefix}: {body}")
    }

    /// Chats rows for the active **Context** and triage filter, keeping **Provider** micro-badge and Direct email beside the preview.
    pub fn chat_list_rows(&self) -> Vec<ChatListRow> {
        self.conversation_rows_for(HubSection::Chats, |chat| {
            matches!(chat.kind, ConversationKind::Direct | ConversationKind::Bot)
        })
    }

    /// Groups rows: Group and **MeetingChat** in the active **Context**.
    pub fn group_list_rows(&self) -> Vec<ChatListRow> {
        self.conversation_rows_for(HubSection::Groups, |chat| {
            matches!(
                chat.kind,
                ConversationKind::Group | ConversationKind::MeetingChat
            )
        })
    }

    /// Channels rows in the active **Context**: title, **Account** badge, latest line, unread.
    pub fn channel_list_rows(&self) -> Vec<ChannelListRow> {
        let needle = self
            .stream
            .filter_of(HubSection::Channels)
            .trim()
            .to_lowercase();
        self.visible_channels()
            .into_iter()
            .filter(|channel| {
                needle.is_empty()
                    || channel.title.to_lowercase().contains(&needle)
                    || channel.latest_line.to_lowercase().contains(&needle)
                    || self
                        .account_display_name(&channel.account_id)
                        .to_lowercase()
                        .contains(&needle)
            })
            .map(|channel| ChannelListRow {
                channel_id: channel.id.clone(),
                title: channel.title.clone(),
                account_badge: self.account_display_name(&channel.account_id),
                latest_line: channel.latest_line.clone(),
                unread_count: channel.unread_count,
                selected: self.selected_conversation_id() == Some(channel.id.as_str()),
            })
            .collect()
    }

    fn icon_query_matches(&self, icon: HubSection) -> Vec<&ConversationSummary> {
        let needle = self.stream.filter_of(icon).trim().to_lowercase();
        self.visible_conversations()
            .into_iter()
            .filter(|chat| {
                let kind_ok = match icon {
                    HubSection::Groups => matches!(
                        chat.kind,
                        ConversationKind::Group | ConversationKind::MeetingChat
                    ),
                    _ => matches!(chat.kind, ConversationKind::Direct | ConversationKind::Bot),
                };
                if !kind_ok {
                    return false;
                }
                needle.is_empty()
                    || chat.title.to_lowercase().contains(&needle)
                    || chat.latest_line.to_lowercase().contains(&needle)
                    || chat
                        .direct_participant_email
                        .as_deref()
                        .is_some_and(|email| email.to_lowercase().contains(&needle))
                    || self
                        .account_display_name(&chat.account_id)
                        .to_lowercase()
                        .contains(&needle)
            })
            .collect()
    }

    fn conversation_rows_for(
        &self,
        icon: HubSection,
        include: impl Fn(&ConversationSummary) -> bool,
    ) -> Vec<ChatListRow> {
        let triage = match icon {
            HubSection::Groups => self.groups_triage_tab,
            _ => self.chat_triage_tab,
        };
        let selected_id = self.selected_conversation_id();
        self.icon_query_matches(icon)
            .into_iter()
            .filter(|chat| include(chat))
            .filter(|chat| match triage {
                ChatTriageTab::All => true,
                ChatTriageTab::Unread => chat.unread_count > 0,
                ChatTriageTab::Mentions => contains_chat_mention(&chat.latest_line),
            })
            .map(|chat| {
                let provider = self.provider_of_account(&chat.account_id);
                let provider_micro_icon = crate::surface::provider_micro_icon(&provider);
                let presence = chat
                    .direct_participant_id
                    .as_ref()
                    .and_then(|id| {
                        self.live_participant_presence
                            .get(&(chat.account_id.clone(), Self::presence_participant_key(id)))
                            .copied()
                    })
                    .or(chat.presence);
                let mentioned = contains_chat_mention(&chat.latest_line);
                ChatListRow {
                    conversation_id: chat.id.clone(),
                    account_id: chat.account_id.clone(),
                    title: chat.title.clone(),
                    account_badge: self.account_display_name(&chat.account_id),
                    provider,
                    provider_micro_icon,
                    presence_label: presence.map(|status| self.presence_label(status)),
                    presence,
                    direct_participant_email: Self::direct_participant_email_line(chat),
                    initials: initials_from_name(&chat.title),
                    image: self
                        .chat_providers
                        .iter()
                        .find(|provider| provider.account_id() == &chat.account_id)
                        .and_then(|provider| provider.supplied_conversation_image(&chat.id)),
                    preview: self.chat_preview(chat),
                    time: chat_list_time(
                        self.chat_providers
                            .iter()
                            .find(|provider| provider.account_id() == &chat.account_id)
                            .and_then(|provider| provider.latest_message_epoch_secs(&chat.id)),
                    ),
                    unread_count: chat.unread_count,
                    mentioned,
                    selected: selected_id == Some(chat.id.as_str())
                        && self
                            .selected_conversation_account
                            .as_ref()
                            .is_none_or(|account| account == &chat.account_id),
                    meeting_label: (chat.kind == ConversationKind::MeetingChat)
                        .then(|| self.meeting_chat_label().to_string()),
                }
            })
            .collect()
    }

    pub(crate) fn provider_of_account(&self, account_id: &AccountId) -> ProviderKind {
        if let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
        {
            return account.provider.clone();
        }
        if self
            .config
            .slack_accounts
            .iter()
            .any(|account| &account.account_id == account_id)
        {
            return ProviderKind::Slack;
        }
        if self
            .config
            .matrix_accounts
            .iter()
            .any(|account| &account.account_id == account_id)
        {
            return ProviderKind::Matrix;
        }
        if self
            .config
            .talk_accounts
            .iter()
            .any(|account| &account.account_id == account_id)
        {
            return ProviderKind::NextcloudTalk;
        }
        if self
            .config
            .sip_endpoints
            .iter()
            .any(|endpoint| &endpoint.account_id == account_id)
        {
            return ProviderKind::Sip;
        }
        if let Some(account) = self
            .config
            .plugin_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return ProviderKind::ExternalPlugin(account.id.clone());
        }
        ProviderKind::TeamsOrg
    }

    /// Direct **Participant** email under a Chats or Today row, from the summary already in hand.
    pub fn direct_participant_email_line(chat: &ConversationSummary) -> Option<String> {
        if chat.kind != ConversationKind::Direct {
            return None;
        }
        chat.direct_participant_email.clone()
    }

    /// Org **Channel** list beside Conversations, under the owning **Account**'s **Context**.
    pub fn visible_channels(&self) -> Vec<&ChannelSummary> {
        let mut visible: Vec<&ChannelSummary> = self
            .cached_channels
            .iter()
            .filter(|channel| {
                self.context_filter
                    .matches(self.context_of_account(&channel.account_id))
            })
            .collect();
        visible.sort_by(|left, right| left.title.cmp(&right.title));
        visible
    }

    pub(super) fn context_of_account(&self, account_id: &AccountId) -> ContextKind {
        if let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
        {
            return account.context;
        }
        if let Some(source) = self
            .config
            .calendar_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            return source.context;
        }
        if let Some(source) = self
            .config
            .mail_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            return source.context;
        }
        if let Some(source) = self
            .config
            .address_book_sources
            .iter()
            .find(|source| &source.account_id == account_id)
        {
            return source.context;
        }
        if let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|endpoint| &endpoint.account_id == account_id)
        {
            return endpoint.context;
        }
        if let Some(account) = self
            .config
            .matrix_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.context;
        }
        if let Some(account) = self
            .config
            .slack_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.context;
        }
        if let Some(account) = self
            .config
            .talk_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.context;
        }
        if let Some(account) = self
            .config
            .plugin_accounts
            .iter()
            .find(|account| &account.account_id == account_id)
        {
            return account.context;
        }
        ContextKind::Work
    }

    pub fn account_display_name(&self, account_id: &AccountId) -> String {
        self.config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.display_name.clone())
            .unwrap_or_else(|| account_id.0.clone())
    }

    pub fn note_live_session(&mut self, account_id: AccountId, port: u16) {
        if self.session_use(&account_id) == SessionUse::Down {
            self.call
                .session_use
                .insert(account_id.clone(), SessionUse::TeamsClient);
        }
        self.live_ports.insert(account_id.clone(), port);
        self.attach_live_teams_providers(&account_id, port);
    }

    /// Org Conversation list from the library Provider (page bridge is not a source).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_org_library_chat(
        &mut self,
        provider: xbabel_teams::org_chat::TeamsOrgLibraryChat,
    ) {
        let account_id = provider.account_id().clone();
        self.library_chat_accounts.insert(account_id);
        self.attach_chat_provider(Box::new(provider));
    }

    /// Replace an Offline live-attach stub with library-fetched Org listings (fake transport OK).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn apply_org_library_chat(
        &mut self,
        provider: xbabel_teams::org_chat::TeamsOrgLibraryChat,
    ) {
        self.attach_org_library_chat(provider);
    }

    /// Replace an Offline live-attach stub with library-fetched Personal listings.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn apply_personal_library_chat(
        &mut self,
        provider: xbabel_teams::personal_chat::TeamsPersonalLibraryChat,
    ) {
        self.attach_personal_library_chat(provider);
    }

    /// Org Presence from the library Provider (page bridge is not a source).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_org_library_presence(
        &mut self,
        provider: xbabel_teams::org_presence::TeamsOrgLibraryPresence,
    ) {
        let account_id = provider.account_id().clone();
        self.library_presence_accounts.insert(account_id);
        self.attach_presence_provider(Box::new(provider));
    }

    /// Org Call surface from the library Provider (fake transport in Hub tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_org_library_call<T: xbabel_teams::org_call::OrgCallTransport + 'static>(
        &mut self,
        provider: xbabel_teams::org_call::TeamsOrgLibraryCall<T>,
    ) {
        let account_id = provider.account_id().clone();
        self.library_call_accounts.insert(account_id);
        self.attach_call_provider(Box::new(provider));
    }

    /// Personal Chat from the library Provider (page bridge is not a source).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_personal_library_chat(
        &mut self,
        provider: xbabel_teams::personal_chat::TeamsPersonalLibraryChat,
    ) {
        let account_id = provider.account_id().clone();
        self.library_chat_accounts.insert(account_id);
        self.attach_chat_provider(Box::new(provider));
    }

    /// Personal Presence gate from the library Provider (fails open; no page-bridge substitute).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_personal_library_presence(
        &mut self,
        provider: xbabel_teams::personal_chat::TeamsPersonalLibraryPresence,
    ) {
        let account_id = provider.account_id().clone();
        self.library_presence_accounts.insert(account_id);
        self.attach_presence_provider(Box::new(provider));
    }

    /// Personal Call from the library Provider (gate without a transport, fake transport in Hub tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_personal_library_call<
        T: xbabel_teams::personal_call::PersonalCallTransport + 'static,
    >(
        &mut self,
        provider: xbabel_teams::personal_call::TeamsPersonalLibraryCall<T>,
    ) {
        let account_id = provider.account_id().clone();
        self.library_call_accounts.insert(account_id);
        self.attach_call_provider(Box::new(provider));
    }

    /// A running Teams Session attaches the library Provider for owned surfaces.
    /// The page bridge is not a source and not a fallback (ADR-0018).
    fn attach_live_teams_providers(&mut self, account_id: &AccountId, port: u16) {
        if self.teams_runtime.is_none() && self.live_teams_bridge.is_none() {
            return;
        }
        let Some(spec) = self
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
        else {
            return;
        };
        match spec.kind {
            TeamsAccountKind::Org => {
                if !self.library_chat_accounts.contains(account_id) {
                    // Offline until Hub applies library-fetched listings (no empty Connected stub).
                    self.attach_org_library_chat(
                        xbabel_teams::org_chat::TeamsOrgLibraryChat::awaiting_listings(
                            account_id.clone(),
                        ),
                    );
                }
                if !self.library_presence_accounts.contains(account_id) {
                    self.attach_org_library_presence(
                        xbabel_teams::org_presence::TeamsOrgLibraryPresence::connected(
                            account_id.clone(),
                            PresenceStatus::Offline,
                        ),
                    );
                }
                // Org Call waits for `attach_org_library_call` with a real transport.
                // UnconnectedOrgCallTransport is not installed as a pretend-live stub.
            }
            TeamsAccountKind::Personal => {
                if !self.library_chat_accounts.contains(account_id) {
                    self.attach_personal_library_chat(
                        xbabel_teams::personal_chat::TeamsPersonalLibraryChat::awaiting_listings(
                            account_id.clone(),
                        ),
                    );
                }
                if !self.library_presence_accounts.contains(account_id) {
                    self.attach_personal_library_presence(
                        xbabel_teams::personal_chat::TeamsPersonalLibraryPresence::new(
                            account_id.clone(),
                        ),
                    );
                }
                if !self.library_call_accounts.contains(account_id) {
                    self.attach_personal_library_call(
                        xbabel_teams::personal_chat::TeamsPersonalLibraryCall::new(
                            account_id.clone(),
                        ),
                    );
                }
            }
        }
        if let Some(bridge) = self.live_teams_bridge.as_mut()
            && port > 0
        {
            bridge.attach_session(&spec, port);
        }
    }

    pub fn teams_session_specs(&self) -> Vec<TeamsSessionSpec> {
        self.config
            .accounts
            .iter()
            .filter_map(|account| {
                let kind = match account.provider {
                    ProviderKind::TeamsOrg => TeamsAccountKind::Org,
                    ProviderKind::TeamsPersonal => TeamsAccountKind::Personal,
                    _ => return None,
                };
                Some(TeamsSessionSpec {
                    account_id: account.id.clone(),
                    context: account.context,
                    kind,
                    partition_name: stage_partition_name(&account.id, account.context),
                })
            })
            .collect()
    }

    pub fn attach_chat_provider(&mut self, provider: Box<dyn ChatProvider>) {
        let account_id = provider.account_id().clone();
        self.chat_providers
            .retain(|existing| existing.account_id() != &account_id);
        self.chat_providers.push(provider);
    }

    #[allow(dead_code)]
    pub fn chat_provider_health(&self, account_id: &AccountId) -> Option<SessionHealth> {
        self.chat_providers
            .iter()
            .find(|p| p.account_id() == account_id)
            .map(|p| {
                self.observed_health
                    .get(account_id)
                    .copied()
                    .unwrap_or_else(|| p.session_health())
            })
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn has_chat_provider(&self, account_id: &AccountId) -> bool {
        self.chat_providers
            .iter()
            .any(|p| p.account_id() == account_id)
    }

    #[cfg(test)]
    pub fn list_from_chat_provider(
        &self,
        account_id: &AccountId,
    ) -> Result<Vec<ConversationSummary>, String> {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .ok_or_else(|| "Kein Chat-Provider".into())
            .and_then(|provider| provider.list_conversations().map_err(|err| err.message))
    }

    #[cfg(test)]
    pub fn has_call_provider(&self, account_id: &AccountId) -> bool {
        self.call_providers
            .iter()
            .any(|provider| provider.account_id() == account_id)
    }

    #[cfg(test)]
    pub fn has_presence_provider(&self, account_id: &AccountId) -> bool {
        self.presence_providers
            .iter()
            .any(|provider| provider.account_id() == account_id)
    }

    #[cfg(test)]
    pub fn presence_from_provider(
        &self,
        account_id: &AccountId,
    ) -> Result<PresenceStatus, ProviderError> {
        self.presence_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .ok_or_else(|| ProviderError::new("Kein Presence-Provider"))
            .and_then(|provider| provider.current_presence())
    }

    pub fn attach_call_provider(&mut self, provider: Box<dyn CallProvider>) {
        let account_id = provider.account_id().clone();
        self.call_providers
            .retain(|existing| existing.account_id() != &account_id);
        self.call_providers.push(provider);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_tray(&mut self, tray: Box<dyn xbabel_core::Tray>) {
        self.tray = Some(tray);
    }

    /// Sentence for a missing tray service, in the active **InterfaceLanguage**.
    ///
    /// `None` when a tray is attached.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tray_service_missing(&self) -> Option<&'static str> {
        self.tray
            .is_none()
            .then(|| self.settings_tray_service_missing())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_hotkeys(&mut self, hotkeys: Box<dyn xbabel_core::Hotkeys>) {
        self.hotkeys = Some(hotkeys);
    }

    /// A denied portal grant leaves no shortcut surface bound.
    pub fn detach_hotkeys(&mut self) {
        self.hotkeys = None;
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn install_default_call_hotkeys(&mut self) -> Result<(), ProviderError> {
        let defaults = [
            (xbabel_core::HotkeyId::Mute, "AudioMute"),
            (xbabel_core::HotkeyId::Answer, "Super+Shift+A"),
            (xbabel_core::HotkeyId::Hangup, "Super+Shift+H"),
        ];
        let Some(hotkeys) = self.hotkeys.as_mut() else {
            return Err(ProviderError::new(self.settings_hotkey_surface_missing()));
        };
        for (id, chord) in defaults {
            if let Err(_rejected) = hotkeys.bind(xbabel_core::HotkeyBinding {
                id,
                chord: chord.into(),
            }) {
                // This chord stays unbound. The remaining defaults still bind.
            }
        }
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dispatch_hotkey(&mut self, id: xbabel_core::HotkeyId) -> Result<(), ProviderError> {
        if let Some(hotkeys) = self.hotkeys.as_mut() {
            hotkeys.note_fired(id);
        }
        let action = match id {
            xbabel_core::HotkeyId::Mute => xbabel_core::TrayAction::Mute,
            xbabel_core::HotkeyId::Answer => xbabel_core::TrayAction::Answer,
            xbabel_core::HotkeyId::Hangup => xbabel_core::TrayAction::Hangup,
        };
        self.dispatch_tray_action(action)
    }

    /// Choosing the UnifiedEvent row opens Today, selects that event, and asks the shell to show.
    /// It does not join.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn choose_tray_row(
        &mut self,
        row: &xbabel_core::TrayMenuRow,
    ) -> Result<Option<xbabel_core::TrayShellRequest>, ProviderError> {
        match row {
            xbabel_core::TrayMenuRow::Event { id, .. } => {
                let TodaySlot::Event { event_id, .. } = self.today_slot(Local::now()) else {
                    return Ok(None);
                };
                if event_id != *id {
                    return Ok(None);
                }
                self.set_section(HubSection::Today);
                self.select_event(&event_id);
                Ok(Some(xbabel_core::TrayShellRequest::Show))
            }
            xbabel_core::TrayMenuRow::Answer { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Answer)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Reject { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Reject)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Mute { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Mute)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Hangup { .. } => {
                self.dispatch_tray_action(xbabel_core::TrayAction::Hangup)?;
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Separator | xbabel_core::TrayMenuRow::Presence { .. } => {
                Ok(None)
            }
            xbabel_core::TrayMenuRow::PresenceChoice { status } => {
                if !self.call_locks_presence() {
                    self.publish_presence_choice(*status)?;
                }
                Ok(None)
            }
            xbabel_core::TrayMenuRow::Settings { .. } => {
                self.set_section(HubSection::Settings);
                Ok(Some(xbabel_core::TrayShellRequest::Show))
            }
            xbabel_core::TrayMenuRow::Quit { .. } => {
                Ok(Some(xbabel_core::TrayShellRequest::EndProcess))
            }
        }
    }

    /// Tray icon for the whole run: shown, on the one xbabel glyph.
    /// Ringing asks for attention and carries no call emblem.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tray_snapshot(&self) -> xbabel_core::TraySnapshot {
        let state = self.call.call_banner.as_ref().map(|banner| banner.state);
        let attention = state == Some(CallState::RingingIncoming);
        let call_emblem = matches!(state, Some(CallState::Dialing | CallState::Connected));
        let unread_rows = self
            .stream
            .tray_unread_rows(&self.cached_conversations, &self.cached_channels);
        let mut menu = Vec::new();
        if let TodaySlot::Event {
            event_id, title, ..
        } = self.today_slot(Local::now())
        {
            menu.push(xbabel_core::TrayMenuRow::Event {
                id: event_id,
                label: title,
            });
        }
        if let Some(presence) = self.tray_presence_menu_row() {
            menu.push(presence);
        }
        let actions = self.call_actions();
        if actions.answer {
            menu.push(xbabel_core::TrayMenuRow::Answer {
                label: self.calls_answer_label().to_string(),
            });
        }
        if actions.reject {
            menu.push(xbabel_core::TrayMenuRow::Reject {
                label: self.calls_reject_label().to_string(),
            });
        }
        if actions.mute {
            menu.push(xbabel_core::TrayMenuRow::Mute {
                label: self.call_mute_toggle_label().to_string(),
            });
        }
        if actions.hangup {
            menu.push(xbabel_core::TrayMenuRow::Hangup {
                label: self.calls_hangup_label().to_string(),
            });
        }
        if !menu.is_empty() {
            menu.push(xbabel_core::TrayMenuRow::Separator);
        }
        let settings_label = self
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == HubSection::Settings)
            .map(|entry| entry.hover_name)
            .unwrap_or_default();
        menu.push(xbabel_core::TrayMenuRow::Settings {
            label: settings_label,
        });
        menu.push(xbabel_core::TrayMenuRow::Quit {
            label: self.tray_quit_label().to_string(),
        });
        xbabel_core::TraySnapshot {
            shown: true,
            glyph: "xbabel",
            attention,
            call_emblem,
            unread_text: match unread_rows {
                0 => None,
                100.. => Some("99+".to_string()),
                count => Some(count.to_string()),
            },
            tooltip: "xbabel",
            menu,
        }
    }

    fn account_publishes_presence(&self, provider: &dyn PresenceProvider) -> bool {
        provider.accepts_presence_choice() && self.account_is_connected(provider.account_id())
    }

    fn presence_choices() -> [PresenceStatus; 4] {
        [
            PresenceStatus::Available,
            PresenceStatus::Busy,
            PresenceStatus::Away,
            PresenceStatus::Offline,
        ]
    }

    /// Presence submenu for connected Accounts that can accept a choice.
    /// QuietHours stay off this menu.
    fn tray_presence_menu_row(&self) -> Option<xbabel_core::TrayMenuRow> {
        let publishing = self
            .presence_providers
            .iter()
            .any(|provider| self.account_publishes_presence(provider.as_ref()));
        if !publishing {
            return None;
        }
        let title = match self.interface_language {
            InterfaceLanguage::German => "Erreichbarkeit",
            InterfaceLanguage::English => "Presence",
        };
        let locked = self.call_locks_presence();
        let agreed = if locked {
            None
        } else {
            self.presence_choice
                .or_else(|| self.agreed_publishing_presence())
        };
        let mut choices = Vec::new();
        if locked {
            choices.push(xbabel_core::TrayPresenceChoice {
                status: PresenceStatus::InCall,
                label: self.presence_label(PresenceStatus::InCall).to_string(),
                marked: true,
                locked: true,
            });
        }
        choices.extend(Self::presence_choices().into_iter().map(|status| {
            xbabel_core::TrayPresenceChoice {
                status,
                label: self.presence_label(status).to_string(),
                marked: agreed == Some(status),
                locked,
            }
        }));
        Some(xbabel_core::TrayMenuRow::Presence {
            title: title.to_string(),
            choices,
        })
    }

    pub(super) fn set_call_banner(&mut self, banner: Option<CallBanner>) {
        let was_locked = self.call_locks_presence();
        self.call.call_banner = banner;
        self.release_presence_if_unlocked(was_locked);
    }

    pub(super) fn release_presence_if_unlocked(&mut self, was_locked: bool) {
        let now_locked = self.call_locks_presence();
        if !was_locked && now_locked {
            self.presence_before_call = match self.agreed_publishing_presence() {
                Some(choice) => PresenceBeforeCall::Agreed(choice),
                None => PresenceBeforeCall::NoAgreement,
            };
            self.presence_choice = None;
        } else if was_locked && !now_locked {
            let remembered =
                std::mem::replace(&mut self.presence_before_call, PresenceBeforeCall::NoCall);
            if let PresenceBeforeCall::Agreed(choice) = remembered {
                let _ = self.publish_presence_choice(choice);
            }
        }
    }

    pub(super) fn call_locks_presence(&self) -> bool {
        self.call.call_banner.as_ref().is_some_and(|banner| {
            matches!(
                banner.state,
                CallState::RingingIncoming | CallState::Dialing | CallState::Connected
            )
        })
    }

    fn agreed_publishing_presence(&self) -> Option<PresenceStatus> {
        let mut agreed = None;
        for provider in &self.presence_providers {
            if !self.account_publishes_presence(provider.as_ref()) {
                continue;
            }
            let Ok(status) = provider.current_presence() else {
                return None;
            };
            if !Self::presence_choices().contains(&status) {
                return None;
            }
            match agreed {
                None => agreed = Some(status),
                Some(current) if current == status => {}
                Some(_) => return None,
            }
        }
        agreed
    }

    fn publish_presence_choice(&mut self, choice: PresenceStatus) -> Result<(), ProviderError> {
        let targets: Vec<AccountId> = self
            .presence_providers
            .iter()
            .filter(|provider| self.account_publishes_presence(provider.as_ref()))
            .map(|provider| provider.account_id().clone())
            .collect();
        let mut accepted = 0usize;
        let mut rejected = Vec::new();
        for account_id in targets {
            let label = self.account_display_name(&account_id);
            let result = self
                .presence_providers
                .iter_mut()
                .find(|provider| provider.account_id() == &account_id)
                .map(|provider| provider.accept_presence_choice(choice));
            match result {
                Some(Ok(())) => accepted += 1,
                Some(Err(_)) => rejected.push(label),
                None => {}
            }
        }
        if accepted > 0 {
            self.presence_choice = Some(choice);
        } else if !rejected.is_empty() {
            self.presence_choice = None;
        }
        if rejected.is_empty() {
            self.chat_error = None;
        } else {
            self.chat_error = Some(self.presence_choice_rejected_source(&rejected));
        }
        Ok(())
    }

    fn presence_choice_rejected_source(&self, labels: &[String]) -> String {
        let named = labels
            .iter()
            .map(|label| format!("«{label}»"))
            .collect::<Vec<_>>()
            .join("\n");
        format!("presence choice rejected:\n{named}")
    }

    fn account_is_connected(&self, account_id: &AccountId) -> bool {
        match self.observed_health.get(account_id) {
            Some(SessionHealth::Connected) => true,
            Some(_) => false,
            None => self.chat_providers.iter().any(|provider| {
                provider.account_id() == account_id
                    && provider.session_health() == SessionHealth::Connected
            }),
        }
    }

    /// The Hub window starts visible. Attaching the tray does not hide it.
    pub fn hub_window_visible(&self) -> bool {
        self.hub_window_visible
    }

    /// Show and hide change only whether the Hub window is visible.
    pub fn apply_window_visibility(&mut self, decision: xbabel_core::TrayPointerDecision) {
        match decision {
            xbabel_core::TrayPointerDecision::Show => self.hub_window_visible = true,
            xbabel_core::TrayPointerDecision::Hide => self.hub_window_visible = false,
            xbabel_core::TrayPointerDecision::Menu | xbabel_core::TrayPointerDecision::None => {}
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sync_tray(&mut self) {
        let snapshot = self.tray_snapshot();
        if let Some(tray) = self.tray.as_mut() {
            tray.set_state(snapshot);
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn dispatch_tray_action(
        &mut self,
        action: xbabel_core::TrayAction,
    ) -> Result<(), ProviderError> {
        if let Some(tray) = self.tray.as_mut() {
            tray.note_action(action);
        }
        let account_id = self
            .call
            .call_banner
            .as_ref()
            .map(|b| b.account_id.clone())
            .or_else(|| {
                self.call
                    .session_use
                    .iter()
                    .find(|(_, use_state)| **use_state == SessionUse::InCall)
                    .map(|(id, _)| id.clone())
            });
        match action {
            xbabel_core::TrayAction::Answer => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_answer()))?;
                self.answer_call(&id)
            }
            xbabel_core::TrayAction::Reject => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_decline()))?;
                self.reject_call(&id)
            }
            xbabel_core::TrayAction::Mute => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_mute()))?;
                self.toggle_mute(&id).map(|_| ())
            }
            xbabel_core::TrayAction::Hangup => {
                let id = account_id
                    .ok_or_else(|| ProviderError::new(self.settings_no_call_to_hang_up()))?;
                self.hangup_call(&id)
            }
        }
    }

    pub fn attach_presence_provider(&mut self, provider: Box<dyn PresenceProvider>) {
        let account_id = provider.account_id().clone();
        self.presence_providers
            .retain(|existing| existing.account_id() != &account_id);
        self.presence_providers.push(provider);
    }

    pub fn chat_error(&self) -> Option<&str> {
        self.chat_error.as_deref()
    }

    pub fn directory_search_error(&self) -> Option<&str> {
        self.directory_search_error.as_deref()
    }

    /// Calls and Chats show a directory search failure ahead of an inbox error.
    pub fn shown_status_error(&self) -> Option<&str> {
        self.directory_search_error().or(self.chat_error())
    }

    /// «Weitere laden…» when a visible Account still has an older page under the cap.
    /// Channels does not page the Conversation archive.
    pub fn load_more_conversations_label(&self) -> Option<&'static str> {
        if self.section == HubSection::Channels {
            return None;
        }
        let offered = self
            .chat_providers
            .iter()
            .any(|provider| self.account_can_load_more(provider.as_ref()));
        if !offered {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "Weitere laden…",
            InterfaceLanguage::English => "Load more…",
        })
    }

    /// Append the next older conversations for every visible Account that still has room.
    pub fn load_more_conversations(&mut self) {
        let targets: Vec<AccountId> = self
            .chat_providers
            .iter()
            .filter(|provider| self.account_can_load_more(provider.as_ref()))
            .map(|provider| provider.account_id().clone())
            .collect();
        let mut errors = Vec::new();
        for account_id in targets {
            let listed = {
                let Some(provider) = self
                    .chat_providers
                    .iter()
                    .find(|provider| provider.account_id() == &account_id)
                else {
                    continue;
                };
                provider.load_more_conversations()
            };
            match listed {
                Ok(rows) => {
                    if rows.is_empty() {
                        continue;
                    }
                    self.append_account_conversations(&account_id, rows);
                    let next = self
                        .conversation_pages_listed
                        .get(&account_id)
                        .copied()
                        .unwrap_or(0)
                        + 1;
                    self.conversation_pages_listed.insert(account_id, next);
                }
                Err(err) if err.is_gated() => {}
                Err(err) => errors.push(err.message),
            }
        }
        self.chat_error = errors.into_iter().next();
    }

    fn note_older_pages_pending(&mut self, account_id: &AccountId) {
        let syncs = self.chat_providers.iter().any(|provider| {
            provider.account_id() == account_id && provider.syncs_older_conversation_pages()
        });
        if !syncs {
            return;
        }
        let pending = self.chat_providers.iter().any(|provider| {
            provider.account_id() == account_id && provider.has_older_conversations()
        });
        if pending {
            self.older_pages_pending.insert(account_id.clone());
            self.older_pages_complete.remove(account_id);
        } else {
            self.older_pages_pending.remove(account_id);
            self.older_pages_complete.insert(account_id.clone());
        }
    }

    #[cfg(test)]
    pub fn listed_conversation_pages(&self, account_id: &AccountId) -> u32 {
        self.conversation_pages_listed
            .get(account_id)
            .copied()
            .unwrap_or(0)
    }

    /// The one-second tick asks for the list. The provider walks; no page number is passed.
    /// `true` when that ask appended conversations, so the shell can repaint.
    pub fn ask_conversation_list(&mut self) -> bool {
        let before = self.cached_conversations.len();
        self.continue_older_conversations();
        self.cached_conversations.len() != before
    }

    /// The one-second tick refreshes the stream. It does not see a page number.
    pub fn refresh_stream(&mut self, local_hour: u8) -> bool {
        self.apply_background_inbox_refresh(local_hour)
    }

    /// The one-second tick refreshes the active search the shared field reads.
    pub fn refresh_search(&mut self) -> bool {
        self.apply_background_directory_search()
    }

    /// Load one older page for each Account that is still walking.
    /// The provider chooses the page. A failed page keeps the chats already listed.
    pub fn continue_older_conversations(&mut self) {
        let accounts: Vec<AccountId> = self.older_pages_pending.iter().cloned().collect();
        for account_id in accounts {
            let listed = {
                let Some(provider) = self
                    .chat_providers
                    .iter()
                    .find(|provider| provider.account_id() == &account_id)
                else {
                    self.older_pages_pending.remove(&account_id);
                    continue;
                };
                provider.load_more_conversations()
            };
            match listed {
                Ok(rows) if rows.is_empty() => {
                    let _ = self
                        .store
                        .mark_conversation_archive_walk_finished(&account_id);
                    self.older_pages_pending.remove(&account_id);
                    self.older_pages_complete.insert(account_id);
                }
                Ok(rows) => {
                    self.append_account_conversations(&account_id, rows);
                    let more = self
                        .chat_providers
                        .iter()
                        .find(|provider| provider.account_id() == &account_id)
                        .is_some_and(|provider| provider.has_older_conversations());
                    if !more {
                        let _ = self
                            .store
                            .mark_conversation_archive_walk_finished(&account_id);
                        self.older_pages_pending.remove(&account_id);
                        self.older_pages_complete.insert(account_id.clone());
                    }
                }
                Err(err) if err.is_gated() => {
                    self.older_pages_pending.remove(&account_id);
                }
                Err(err) => {
                    self.chat_error = Some(err.message);
                    self.older_pages_pending.remove(&account_id);
                }
            }
        }
    }

    pub fn older_chats_label(&self) -> Option<&'static str> {
        if self.section == HubSection::Channels {
            return None;
        }
        let pending = self
            .older_pages_pending
            .iter()
            .any(|account_id| !self.chat_account_disabled(account_id));
        if !pending {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "Ältere Chats werden geladen…",
            InterfaceLanguage::English => "Loading older chats…",
        })
    }

    fn account_can_load_more(&self, provider: &dyn ChatProvider) -> bool {
        let account_id = provider.account_id();
        if self.older_pages_pending.contains(account_id) || self.chat_account_disabled(account_id) {
            return false;
        }
        let Some(context) = self
            .config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.context)
        else {
            return false;
        };
        if !self.context_filter.matches(context) {
            return false;
        }
        let health = self
            .observed_health
            .get(account_id)
            .copied()
            .unwrap_or_else(|| provider.session_health());
        if health != SessionHealth::Connected {
            return false;
        }
        let listed = self
            .conversation_pages_listed
            .get(account_id)
            .copied()
            .unwrap_or(0);
        if !provider.has_older_conversations() {
            return false;
        }
        provider.syncs_older_conversation_pages()
            || (1..CONVERSATION_ARCHIVE_PAGE_CAP).contains(&listed)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn directory_hits(&self) -> &[DirectorySearchHit] {
        &self.directory_hits
    }

    pub fn directory_dropdown_open(&self) -> bool {
        self.directory_dropdown_open
    }

    /// People search stays on Chats and on Calls. Groups and Channels only filter their own rows.
    pub fn conversation_list_shows_people_search(&self) -> bool {
        matches!(self.section, HubSection::Chats | HubSection::Calls)
    }

    pub fn open_directory_dropdown(&mut self) {
        self.directory_dropdown_open = true;
    }

    pub fn close_directory_dropdown(&mut self) {
        self.directory_dropdown_open = false;
    }

    pub(crate) fn account_context(&self, account_id: &AccountId) -> ContextKind {
        self.config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.context)
            .unwrap_or(ContextKind::Work)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn link_directory_hit(
        &self,
        directory_person: xbabel_core::DirectoryPerson,
    ) -> DirectorySearchHit {
        let linked_person_id = directory_person
            .email
            .as_deref()
            .and_then(|email| self.person_mail_index.resolve_by_email(email))
            .map(|person| person.id.clone());
        DirectorySearchHit {
            directory_person,
            linked_person_id,
        }
    }

    /// Search live **DirectoryPerson**s across all enabled Org & Personal Accounts matching the active **Context**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn search_directory_in_context(
        &mut self,
        query: &str,
    ) -> Result<Vec<DirectoryDropdownRow>, ProviderError> {
        self.search.set_shared_text(query);
        self.directory_dropdown_open = true;
        let trimmed = query.trim();
        if trimmed.is_empty() {
            self.directory_hits.clear();
            self.directory_search_error = None;
            return Ok(Vec::new());
        }
        let matching_accounts: Vec<AccountId> = self
            .chat_providers
            .iter()
            .map(|provider| provider.account_id().clone())
            .filter(|account_id| {
                !self.chat_account_disabled(account_id)
                    && self
                        .context_filter
                        .matches(self.account_context(account_id))
            })
            .collect();
        let mut combined_hits = Vec::new();
        let mut first_error: Option<ProviderError> = None;
        for account_id in matching_accounts {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            else {
                continue;
            };
            match provider.search_directory_people(trimmed) {
                Ok(people) => {
                    combined_hits.extend(
                        people
                            .into_iter()
                            .map(|person| self.link_directory_hit(person)),
                    );
                }
                Err(err) => {
                    if err.kind != xbabel_core::ProviderErrorKind::Unsupported
                        && first_error.is_none()
                    {
                        first_error = Some(err);
                    }
                }
            }
        }
        if combined_hits.is_empty()
            && let Some(err) = first_error
        {
            self.directory_search_error = Some(err.message.clone());
            return Err(err);
        }
        self.directory_hits = combined_hits;
        self.directory_search_error = first_error.map(|err| err.message);
        Ok(self.visible_directory_dropdown_rows())
    }

    /// Remember the typed query and open the dropdown. An empty query clears hits and does not search.
    #[cfg(test)]
    pub fn note_directory_query(&mut self, query: &str) {
        self.search.set_shared_text(query);
        self.directory_dropdown_open = true;
        if query.trim().is_empty() {
            self.directory_hits.clear();
            self.directory_search_error = None;
        }
    }

    /// Start people search on providers that can run it off the caller. `false` means none did.
    #[cfg(test)]
    pub fn begin_background_directory_search(&mut self) -> bool {
        let trimmed = self.search.shared_text().trim().to_owned();
        if trimmed.is_empty() {
            self.directory_hits.clear();
            self.directory_search_error = None;
            return false;
        }
        let matching_accounts: Vec<AccountId> = self
            .chat_providers
            .iter()
            .map(|provider| provider.account_id().clone())
            .filter(|account_id| {
                !self.chat_account_disabled(account_id)
                    && self
                        .context_filter
                        .matches(self.account_context(account_id))
            })
            .collect();
        let mut started = false;
        for account_id in matching_accounts {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            else {
                continue;
            };
            if provider.begin_directory_search(&trimmed) {
                started = true;
            }
        }
        started
    }

    /// Take finished background searches. A result for an older query is dropped.
    pub fn apply_background_directory_search(&mut self) -> bool {
        let current = self.search.shared_text().trim().to_owned();
        let mut changed = false;
        let account_ids: Vec<AccountId> = self
            .chat_providers
            .iter()
            .map(|provider| provider.account_id().clone())
            .collect();
        for account_id in account_ids {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            else {
                continue;
            };
            let Some((query, result)) = provider.take_directory_search() else {
                continue;
            };
            if query != current {
                continue;
            }
            self.directory_hits
                .retain(|hit| hit.directory_person.account_id != account_id);
            match result {
                Ok(people) => {
                    let hits: Vec<_> = people
                        .into_iter()
                        .map(|person| self.link_directory_hit(person))
                        .collect();
                    self.directory_hits.extend(hits);
                    if !self.directory_hits.is_empty() {
                        self.directory_search_error = None;
                    }
                }
                Err(err) => {
                    if err.kind != xbabel_core::ProviderErrorKind::Unsupported
                        && self.directory_hits.is_empty()
                    {
                        self.directory_search_error = Some(err.message);
                    }
                }
            }
            changed = true;
        }
        if changed {
            self.search.store_shared(
                self.directory_hits
                    .iter()
                    .map(|hit| hit.directory_person.clone())
                    .collect(),
            );
        }
        changed
    }

    /// Take a finished direct presence lookup and store it under the participant id.
    pub fn apply_background_direct_presence(&mut self) -> bool {
        let account_ids: Vec<AccountId> = self
            .chat_providers
            .iter()
            .map(|provider| provider.account_id().clone())
            .collect();
        let mut changed = false;
        for account_id in account_ids {
            while let Some(found) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
                .and_then(|provider| provider.take_direct_presence())
            {
                let (participant_id, status) = found;
                let key = (
                    account_id.clone(),
                    Self::presence_participant_key(&participant_id),
                );
                self.live_participant_presence.insert(key.clone(), status);
                self.presence_seen.insert(key, (self.presence_clock, false));
                changed = true;
            }
        }
        changed
    }

    /// Ask for the status of direct counterparts that are not known yet.
    pub fn request_missing_direct_presence(&mut self) {
        let asks: Vec<(AccountId, String)> = self
            .cached_conversations
            .iter()
            .filter(|chat| chat.kind == ConversationKind::Direct)
            .filter_map(|chat| {
                let participant_id =
                    Self::presence_participant_key(chat.direct_participant_id.as_deref()?);
                let key = (chat.account_id.clone(), participant_id);
                let due = match self.presence_seen.get(&key) {
                    None => true,
                    Some((seen, false)) => self.presence_clock.saturating_sub(*seen) >= 60,
                    Some((seen, true)) => self.presence_clock.saturating_sub(*seen) >= 300,
                };
                due.then_some(key)
            })
            .collect();
        for (account_id, participant_id) in asks {
            if let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            {
                let _ = provider.begin_direct_presence(&participant_id);
            }
        }
    }

    /// Context-filtered rows currently visible inside the compact **DirectoryPerson** dropdown.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn visible_directory_dropdown_rows(&self) -> Vec<DirectoryDropdownRow> {
        self.directory_hits
            .iter()
            .filter(|hit| {
                self.context_filter
                    .matches(self.account_context(&hit.directory_person.account_id))
            })
            .map(|hit| {
                let context = self.account_context(&hit.directory_person.account_id);
                DirectoryDropdownRow {
                    directory_person: hit.directory_person.clone(),
                    context,
                    account_label: self.account_display_name(&hit.directory_person.account_id),
                    linked_person_id: hit.linked_person_id.clone(),
                    chat_label: self.chats_untitled_label(),
                    call_actions: self.directory_person_call_actions(&hit.directory_person),
                }
            })
            .collect()
    }

    /// People search on one **Account**. Matching emails link a **Person**; lists stay put on error.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn search_directory_people(
        &mut self,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectorySearchHit>, ProviderError> {
        let people = {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == account_id)
            else {
                return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
            };
            match provider.search_directory_people(query) {
                Ok(people) => people,
                Err(err) => {
                    self.chat_error = Some(err.message.clone());
                    return Err(err);
                }
            }
        };
        let hits: Vec<DirectorySearchHit> = people
            .into_iter()
            .map(|directory_person| {
                let linked_person_id = directory_person
                    .email
                    .as_deref()
                    .and_then(|email| self.person_mail_index.resolve_by_email(email))
                    .map(|person| person.id.clone());
                DirectorySearchHit {
                    directory_person,
                    linked_person_id,
                }
            })
            .collect();
        self.directory_hits = hits.clone();
        self.chat_error = None;
        Ok(hits)
    }

    /// Open a **DirectoryPerson** from the compact dropdown, closing it and focusing the 1:1 **Conversation**.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open_directory_person_from_dropdown(
        &mut self,
        person: &xbabel_core::DirectoryPerson,
    ) -> Result<(ConversationSummary, xbabel_core::Participant), ProviderError> {
        let (conversation, participant) = self.open_directory_person(person)?;
        self.directory_dropdown_open = false;
        if self.call.active_call_conversation_id.as_deref() == Some(conversation.id.as_str()) {
            self.set_section(HubSection::Calls);
            self.expand_call_chat();
        } else {
            self.set_section(HubSection::Chats);
        }
        Ok((conversation, participant))
    }

    /// Open a **DirectoryPerson** into a **Conversation** with a **Participant**.
    pub fn open_directory_person(
        &mut self,
        person: &xbabel_core::DirectoryPerson,
    ) -> Result<(ConversationSummary, xbabel_core::Participant), ProviderError> {
        self.record_directory_account_on_existing_person(person);
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &person.account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        match provider.open_directory_person(person) {
            Ok((conversation, participant)) => {
                let _ = self.store.upsert_conversation(&conversation);
                if let Some(existing) = self.cached_conversations.iter_mut().find(|row| {
                    row.id == conversation.id && row.account_id == conversation.account_id
                }) {
                    *existing = conversation.clone();
                } else {
                    self.cached_conversations.push(conversation.clone());
                }
                self.conversation_participants
                    .insert(conversation.id.clone(), vec![participant.clone()]);
                self.open_thread = Some(OpenThread {
                    conversation_id: conversation.id.clone(),
                    lines: Vec::new(),
                });
                self.remember_open_row_slot();
                self.chat_error = None;
                Ok((conversation, participant))
            }
            Err(err) => {
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }

    /// Own messages sit on the right. Everyone else's sit on the left.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn open_message_placements(&self) -> Vec<MessagePlacement> {
        self.open_thread
            .as_ref()
            .map(|open| {
                open.lines
                    .iter()
                    .map(|line| {
                        if line.from_self {
                            MessagePlacement::Right
                        } else {
                            MessagePlacement::Left
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Left-aligned **Pro-Stream** grouping and author metadata for the open **Conversation** or **Channel**.
    #[cfg(test)]
    pub fn open_pro_stream_messages(&self) -> Vec<ProStreamMessage> {
        let Some(open) = self.open_thread.as_ref() else {
            return Vec::new();
        };
        let (peer_label, own_label) = self.resolve_open_stream_authors(&open.conversation_id);
        let peer_initials = initials_from_name(&peer_label);
        let own_initials = initials_from_name(&own_label);
        open.lines
            .iter()
            .enumerate()
            .map(|(idx, line)| {
                let grouped = idx > 0 && open.lines[idx - 1].from_self == line.from_self;
                let (author_label, initials) = if line.from_self {
                    (own_label.clone(), own_initials.clone())
                } else {
                    (peer_label.clone(), peer_initials.clone())
                };
                ProStreamMessage {
                    line_index: idx,
                    from_self: line.from_self,
                    grouped,
                    author_label,
                    initials,
                }
            })
            .collect()
    }

    fn resolve_open_stream_authors(&self, conversation_id: &str) -> (String, String) {
        let fallback_self = match self.interface_language {
            InterfaceLanguage::German => "Ich".to_string(),
            InterfaceLanguage::English => "Me".to_string(),
        };
        if let Some(chat) = self.conversation_for(conversation_id) {
            return (
                chat.title.clone(),
                self.account_display_name(&chat.account_id),
            );
        }
        if let Some(channel) = self
            .cached_channels
            .iter()
            .find(|c| c.id == conversation_id)
        {
            return (
                channel.title.clone(),
                self.account_display_name(&channel.account_id),
            );
        }
        (conversation_id.to_string(), fallback_self)
    }

    /// Explicit *"Antworten als `<Account> · <Provider>`"* identity strip for the active **Conversation** or **Channel**.
    pub fn open_composer_identity(&self) -> Option<ComposerIdentity> {
        let open = self.open_thread.as_ref()?;
        let account_id = self
            .conversation_for(&open.conversation_id)
            .map(|c| c.account_id.clone())
            .or_else(|| {
                self.cached_channels
                    .iter()
                    .find(|c| c.id == open.conversation_id)
                    .map(|c| c.account_id.clone())
            })?;
        let account_name = self.account_display_name(&account_id);
        let provider_label = self.short_provider_label(&self.provider_of_account(&account_id));
        let prefix = self.chats_composer_reply_as_prefix();
        let account_provider = format!("{account_name} · {provider_label}");
        let full_label = format!("{prefix} {account_provider}");
        Some(ComposerIdentity {
            prefix,
            account_provider,
            full_label,
        })
    }

    fn short_provider_label(&self, kind: &ProviderKind) -> String {
        match kind {
            ProviderKind::TeamsOrg => "Teams Org".to_string(),
            ProviderKind::TeamsPersonal => match self.interface_language {
                InterfaceLanguage::German => "Teams Privat".to_string(),
                InterfaceLanguage::English => "Teams Personal".to_string(),
            },
            ProviderKind::Slack => "Slack".to_string(),
            ProviderKind::Matrix => "Matrix".to_string(),
            ProviderKind::NextcloudTalk => "Nextcloud Talk".to_string(),
            ProviderKind::Sip => "SIP".to_string(),
            ProviderKind::Jitsi => "Jitsi".to_string(),
            ProviderKind::GoogleMeet => "Google Meet".to_string(),
            ProviderKind::Zoom => "Zoom".to_string(),
            ProviderKind::BigBlueButton => "BigBlueButton".to_string(),
            ProviderKind::ExternalPlugin(name) => name.clone(),
        }
    }

    /// Pending **Babelfish** `ChatReply` **DraftProposal** matching the active **Conversation**, if any.
    pub fn open_conversation_inline_draft(&self) -> Option<InlineConversationDraft> {
        let open = self.open_thread.as_ref()?;
        let drafts = self.list_drafts_for_active_context().ok()?;
        drafts.into_iter().find_map(|draft| {
            if draft.kind == xbabel_core::DraftProposalKind::ChatReply
                && draft.conversation_id.as_deref() == Some(open.conversation_id.as_str())
            {
                Some(InlineConversationDraft {
                    draft_id: draft.id,
                    conversation_id: open.conversation_id.clone(),
                    body: draft.body,
                })
            } else {
                None
            }
        })
    }

    /// Apply a pending inline **DraftProposal** into the composer without auto-sending (ADR-0013 / ADR-0025).
    pub fn apply_inline_conversation_draft(
        &mut self,
        draft_id: &str,
    ) -> Result<String, StoreError> {
        let draft = self
            .list_drafts_for_active_context()?
            .into_iter()
            .find(|d| d.id == draft_id && d.kind == xbabel_core::DraftProposalKind::ChatReply)
            .ok_or_else(|| StoreError::new(format!("Draft not found: {draft_id}")))?;
        let body = draft.body.clone();
        self.composer_prefill = Some(ComposerPrefill {
            conversation_id: draft.conversation_id.clone(),
            body: body.clone(),
        });
        self.discard_draft(draft_id)?;
        Ok(body)
    }

    /// Dismiss a pending inline **DraftProposal** without prefilling or sending.
    pub fn dismiss_inline_conversation_draft(&mut self, draft_id: &str) -> Result<(), StoreError> {
        self.discard_draft(draft_id)
    }

    /// Source text, optional language, and the copyable source for each **CodeBlock**
    /// on the open **Conversation** or **Channel**.
    #[cfg(test)]
    pub fn open_code_blocks(&self) -> Vec<OpenCodeBlock> {
        self.open_thread
            .as_ref()
            .map(|open| {
                open.lines
                    .iter()
                    .flat_map(|line| &line.parts)
                    .filter_map(|part| match part {
                        xbabel_core::MessagePart::CodeBlock { source, language } => {
                            Some(OpenCodeBlock {
                                source: source.clone(),
                                language: language.clone(),
                                copy_source: source.clone(),
                            })
                        }
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Text the CodeBlock copy control places on the clipboard.
    #[cfg(test)]
    pub fn code_block_clipboard_text<'a>(&self, block: &'a OpenCodeBlock) -> &'a str {
        let _ = self;
        block.copy_source.as_str()
    }

    /// Trigger non-blocking fetches for any inline images or GIFs on the open thread.
    pub fn request_open_thread_media(&self) {
        let Some(thread) = &self.open_thread else {
            return;
        };
        let account_id = self
            .conversation_for(&thread.conversation_id)
            .map(|c| &c.account_id)
            .or_else(|| {
                self.cached_channels
                    .iter()
                    .find(|c| c.id == thread.conversation_id)
                    .map(|c| &c.account_id)
            })
            .or(self.selected_conversation_account.as_ref());
        let Some(account_id) = account_id else {
            return;
        };
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
        else {
            return;
        };
        for line in &thread.lines {
            for part in &line.parts {
                match part {
                    xbabel_core::MessagePart::Image { url, .. }
                    | xbabel_core::MessagePart::Gif { url, .. } => {
                        let _ = provider.begin_media_fetch(url);
                    }
                    xbabel_core::MessagePart::File { name, url } if is_image_filename(name) => {
                        let _ = provider.begin_media_fetch(url);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Drain finished background media fetches from all connected chat providers.
    pub fn take_loaded_chat_media(&self) -> Vec<(String, Result<Vec<u8>, String>)> {
        let mut out = Vec::new();
        for provider in &self.chat_providers {
            out.extend(provider.take_fetched_media());
        }
        out
    }

    pub fn open_thread(&self) -> Option<&OpenThread> {
        self.open_thread.as_ref()
    }

    /// One stream for paint: title, messages, and each **CodeBlock** already on its message.
    pub fn prepared_stream(&self) -> Option<stream::PreparedStream> {
        let open = self.open_thread.as_ref()?;
        let (peer, own) = self.resolve_open_stream_authors(&open.conversation_id);
        let (_, row_context) = self.row_title_and_context(&open.conversation_id);
        if !self.stream.context().matches(row_context) {
            return None;
        }
        let title = self
            .stream
            .remembered_title(self.section, &open.conversation_id)
            .unwrap_or(peer.clone());
        Some(stream::Stream::assemble(
            &open.conversation_id,
            &title,
            &open.lines,
            &peer,
            &own,
        ))
    }

    fn list_icon(section: HubSection) -> Option<HubSection> {
        match section {
            HubSection::Chats | HubSection::Groups | HubSection::Channels => Some(section),
            _ => None,
        }
    }

    pub(super) fn open_row_owner(&self, id: &str) -> Option<HubSection> {
        if self.section == HubSection::Channels
            && self.cached_channels.iter().any(|channel| channel.id == id)
        {
            return Some(HubSection::Channels);
        }
        if let Some(chat) = self.cached_conversations.iter().find(|chat| chat.id == id) {
            return Some(match chat.kind {
                ConversationKind::Direct | ConversationKind::Bot => HubSection::Chats,
                ConversationKind::Group | ConversationKind::MeetingChat => HubSection::Groups,
                ConversationKind::Channel => HubSection::Channels,
            });
        }
        self.cached_channels
            .iter()
            .any(|channel| channel.id == id)
            .then_some(HubSection::Channels)
    }

    fn row_title_and_context(&self, id: &str) -> (String, ContextKind) {
        if let Some(chat) = self.conversation_for(id) {
            return (chat.title.clone(), chat.context);
        }
        if let Some(channel) = self.cached_channels.iter().find(|channel| channel.id == id) {
            return (
                channel.title.clone(),
                self.context_of_account(&channel.account_id),
            );
        }
        (id.to_string(), ContextKind::Work)
    }

    fn note_open_on(&mut self, icon: HubSection, open: &OpenThread) {
        let (title, context) = self.row_title_and_context(&open.conversation_id);
        self.stream.remember_on(
            icon,
            &open.conversation_id,
            &title,
            context,
            open.lines.clone(),
        );
    }

    /// Keep the live message stream on the icon that owns it before a section switch.
    pub(super) fn snapshot_active_icon_open(&mut self) {
        let Some(section) = Self::list_icon(self.section) else {
            return;
        };
        let Some(open) = self.open_thread.clone() else {
            return;
        };
        if self.open_row_owner(&open.conversation_id) == Some(section) {
            self.note_open_on(section, &open);
        }
    }

    fn remembered_row_in_context(&self, section: HubSection, id: &str) -> bool {
        match section {
            HubSection::Channels => self
                .visible_channels()
                .iter()
                .any(|channel| channel.id == id),
            HubSection::Groups => self.visible_conversations().iter().any(|chat| {
                chat.id == id
                    && matches!(
                        chat.kind,
                        ConversationKind::Group | ConversationKind::MeetingChat
                    )
            }),
            _ => self.visible_conversations().iter().any(|chat| {
                chat.id == id
                    && matches!(chat.kind, ConversationKind::Direct | ConversationKind::Bot)
            }),
        }
    }

    /// Show the active icon's remembered row while it is in the active **Context**.
    pub(super) fn publish_active_icon_open(&mut self) {
        let Some(section) = Self::list_icon(self.section) else {
            return;
        };
        if let Some((id, lines)) = self.stream.remembered_on(section) {
            self.open_thread = self
                .remembered_row_in_context(section, &id)
                .then_some(OpenThread {
                    conversation_id: id,
                    lines,
                });
            return;
        }
        let foreign = self.open_thread.as_ref().is_some_and(|open| {
            self.open_row_owner(&open.conversation_id)
                .is_some_and(|owner| owner != section)
        });
        if foreign {
            self.open_thread = None;
        }
    }

    fn remember_open_row_slot(&mut self) {
        let Some(open) = self.open_thread.clone() else {
            return;
        };
        let Some(owner) = self.open_row_owner(&open.conversation_id) else {
            return;
        };
        self.note_open_on(owner, &open);
    }

    fn remember_open_row(&mut self) {
        self.remember_open_row_slot();
        self.publish_active_icon_open();
    }

    pub fn close_thread(&mut self) {
        self.open_thread = None;
    }

    pub fn context_inspector_open(&self) -> bool {
        self.context_inspector_open
    }

    pub fn toggle_context_inspector(&mut self) -> bool {
        self.context_inspector_open = !self.context_inspector_open;
        self.context_inspector_open
    }

    pub fn handle_context_inspector_shortcut(&mut self, ctrl: bool, key: &str) -> bool {
        if ctrl
            && matches!(key, "." | "period")
            && matches!(
                self.section,
                HubSection::Chats | HubSection::Groups | HubSection::Channels
            )
        {
            self.toggle_context_inspector();
            true
        } else {
            false
        }
    }

    pub fn open_context_inspector(&self, now_epoch_secs: i64) -> Option<ContextInspectorView> {
        let open = self.open_thread.as_ref()?;
        let (account_id, display_name, email, presence) =
            if let Some(chat) = self.conversation_for(&open.conversation_id) {
                let email = Self::direct_participant_email_line(chat);
                let live_presence = chat
                    .direct_participant_id
                    .as_ref()
                    .and_then(|id| {
                        self.live_participant_presence
                            .get(&(chat.account_id.clone(), Self::presence_participant_key(id)))
                            .copied()
                    })
                    .or_else(|| {
                        email.as_ref().and_then(|addr| {
                            self.live_participant_presence
                                .get(&(chat.account_id.clone(), addr.clone()))
                                .copied()
                        })
                    })
                    .or(chat.presence);
                (
                    chat.account_id.clone(),
                    chat.title.clone(),
                    email,
                    live_presence,
                )
            } else {
                let channel = self
                    .cached_channels
                    .iter()
                    .find(|c| c.id == open.conversation_id)?;
                (
                    channel.account_id.clone(),
                    channel.title.clone(),
                    None,
                    None,
                )
            };

        let account_name = self.account_display_name(&account_id);
        let provider_label = self.short_provider_label(&self.provider_of_account(&account_id));
        let subtitle = format!("{account_name} · {provider_label}");
        let initials = initials_from_name(&display_name);
        let presence_label = presence.map_or("", |status| self.presence_label(status));
        let local_time_label = format_inspector_local_time(now_epoch_secs);
        let can_call = self.can_place_call(&open.conversation_id);

        let name_needle = display_name.trim().to_lowercase();
        let email_needle = email.as_deref().map(|e| e.trim().to_lowercase());
        let mut upcoming: Vec<&UnifiedEvent> = self
            .cached_events
            .iter()
            .filter(|ev| ev.end_epoch_secs >= now_epoch_secs)
            .filter(|ev| {
                let title_lc = ev.title.to_lowercase();
                let desc_lc = ev
                    .description
                    .as_deref()
                    .map(str::to_lowercase)
                    .unwrap_or_default();
                let matches_name = !name_needle.is_empty()
                    && (title_lc.contains(&name_needle) || desc_lc.contains(&name_needle));
                let matches_email = email_needle.as_deref().is_some_and(|addr| {
                    !addr.is_empty() && (title_lc.contains(addr) || desc_lc.contains(addr))
                });
                matches_name || matches_email
            })
            .collect();
        upcoming.sort_by_key(|ev| ev.start_epoch_secs);

        let shared_events = upcoming
            .into_iter()
            .take(5)
            .map(|ev| {
                let source_color_hex = ev
                    .source_ids
                    .first()
                    .and_then(|sid| {
                        self.config
                            .calendar_sources
                            .iter()
                            .find(|src| src.id == *sid)
                            .map(|src| src.color_hex.clone())
                    })
                    .unwrap_or_default();
                InspectorEventRow {
                    event_id: ev.id.clone(),
                    title: ev.title.clone(),
                    time_label: format_inspector_event_time(ev.start_epoch_secs, ev.end_epoch_secs),
                    source_color_hex,
                }
            })
            .collect();

        let linked_mails = email
            .as_deref()
            .and_then(|addr| self.person_mail_index.resolve_by_email(addr))
            .map(|person| {
                self.person_mail_index
                    .history_for(&person.id, self.context_filter, now_epoch_secs)
                    .into_iter()
                    .take(5)
                    .map(|msg| InspectorMailRow {
                        message_id: msg.id,
                        subject: if msg.subject.trim().is_empty() {
                            self.person_missing_subject().to_string()
                        } else {
                            msg.subject
                        },
                        snippet: msg.snippet,
                        date_label: format_inspector_mail_date(msg.sent_at_epoch_secs),
                    })
                    .collect()
            })
            .unwrap_or_default();

        Some(ContextInspectorView {
            conversation_id: open.conversation_id.clone(),
            account_id,
            display_name,
            initials,
            subtitle,
            email,
            presence,
            presence_label,
            local_time_label,
            can_call,
            shared_events,
            linked_mails,
        })
    }

    pub fn trigger_context_inspector_action(
        &mut self,
        action: InspectorQuickAction,
        now_epoch_secs: i64,
    ) -> Result<(), ProviderError> {
        let Some(open) = self.open_thread.as_ref() else {
            return Err(ProviderError::new("Kein Chat geöffnet"));
        };
        let conversation_id = open.conversation_id.clone();
        match action {
            InspectorQuickAction::Call => {
                self.place_call_with_media(&conversation_id, xbabel_core::CallStartMedia::Audio)
            }
            InspectorQuickAction::Calendar => {
                self.set_section(HubSection::Calendar);
                Ok(())
            }
            InspectorQuickAction::Mail => {
                let (display_name, email) = self
                    .conversation_for(&conversation_id)
                    .map(|c| (c.title.clone(), Self::direct_participant_email_line(c)))
                    .or_else(|| {
                        self.cached_channels
                            .iter()
                            .find(|c| c.id == conversation_id)
                            .map(|c| (c.title.clone(), None))
                    })
                    .unwrap_or_else(|| (self.chats_untitled_label().to_string(), None));
                self.open_person_sheet_for_participant(
                    &display_name,
                    email.as_deref(),
                    now_epoch_secs,
                );
                Ok(())
            }
        }
    }

    pub fn call_banner(&self) -> Option<&CallBanner> {
        self.call.call_banner.as_ref()
    }

    /// Compact active-**Call** top bar on `Today`, `Kalender`, `Chats`, `Groups`, `Channels`, or `Settings`.
    pub fn compact_active_call_bar(&self) -> Option<ActiveCallTopBar> {
        let banner = self.call.call_banner.as_ref()?;
        if !matches!(banner.state, CallState::Dialing | CallState::Connected) {
            return None;
        }
        if !matches!(
            self.section,
            HubSection::Today
                | HubSection::Calendar
                | HubSection::Chats
                | HubSection::Groups
                | HubSection::Channels
                | HubSection::Settings
        ) {
            return None;
        }
        let name = self.account_display_name(&banner.account_id);
        Some(ActiveCallTopBar {
            account_id: banner.account_id.clone(),
            state: banner.state,
            label: self.call_banner_label(banner.state, &name),
            muted: self.call.call_muted,
            back_to_call_label: self.calls_back_to_call_label(),
            mute_toggle_label: self.call_mute_toggle_label(),
            hangup_label: self.calls_hangup_label(),
        })
    }

    /// Return from any Hub page to the active **Call** stage.
    pub fn return_to_active_call(&mut self) {
        self.set_section(HubSection::Calls);
    }

    pub fn call_actions(&self) -> CallActions {
        match self.call.call_banner.as_ref().map(|banner| banner.state) {
            Some(CallState::RingingIncoming) => CallActions {
                answer: true,
                reject: true,
                mute: false,
                hangup: false,
            },
            Some(CallState::Dialing) => CallActions {
                answer: false,
                reject: false,
                mute: false,
                hangup: true,
            },
            Some(CallState::Connected) => CallActions {
                answer: false,
                reject: false,
                mute: true,
                hangup: true,
            },
            _ => CallActions {
                answer: false,
                reject: false,
                mute: false,
                hangup: false,
            },
        }
    }

    pub fn incoming_call_on_meeting_stage(&self) -> bool {
        self.call.incoming_on_stage
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_video_account(&self) -> Option<&AccountId> {
        self.call.call_video_account.as_ref()
    }

    /// Tiles and shared screen on the Hub **Call** surface (no real media hardware).
    pub fn call_media_surface(&self) -> Option<xbabel_core::CallMediaSurface> {
        let account_id = self.call.call_video_account.as_ref()?;
        self.call.call_media_override.clone().or_else(|| {
            self.call_providers
                .iter()
                .find(|provider| provider.account_id() == account_id)
                .and_then(|provider| provider.call_media())
        })
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn account_presence(&self, account_id: &AccountId) -> Option<PresenceStatus> {
        self.presence_by_account
            .get(account_id)
            .copied()
            .or_else(|| {
                self.cached_conversations
                    .iter()
                    .find(|chat| &chat.account_id == account_id)
                    .and_then(|chat| chat.presence)
            })
    }

    pub fn observe_session_health(&mut self, account_id: &AccountId, health: SessionHealth) {
        self.observed_health.insert(account_id.clone(), health);
    }

    pub fn take_message_alerts(&mut self) -> Vec<HubAlert> {
        std::mem::take(&mut self.message_alerts)
    }

    /// Personal listings are polled; there is no push channel.
    pub fn personal_listing_poll_due(ticks: u64) -> bool {
        ticks > 0 && ticks.is_multiple_of(8)
    }

    /// Start a background refresh for Personal Chat providers.
    pub fn refresh_personal_conversations(&mut self) {
        let personal: Vec<AccountId> = self
            .config
            .accounts
            .iter()
            .filter(|account| account.context == ContextKind::Personal)
            .map(|account| account.id.clone())
            .collect();
        for account_id in personal {
            if let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            {
                let _ = provider.begin_background_inbox_refresh();
            }
        }
    }

    pub fn refresh_live_inbox(&mut self) {
        self.refresh_live_inbox_at(12);
        self.finish_background_inbox_refresh(12);
    }

    /// Apply a background inbox refresh that has already finished. Does not start a fetch.
    pub fn apply_background_inbox_refresh(&mut self, local_hour: u8) -> bool {
        self.refresh_inbox(local_hour, false)
    }

    pub fn refresh_live_inbox_at(&mut self, local_hour: u8) {
        self.refresh_inbox(local_hour, true);
    }

    fn finish_background_inbox_refresh(&mut self, local_hour: u8) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            self.apply_background_inbox_refresh(local_hour);
            let pending = self
                .chat_providers
                .iter()
                .any(|provider| provider.background_inbox_refresh_pending());
            if !pending || std::time::Instant::now() > deadline {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    fn refresh_inbox(&mut self, local_hour: u8, start_background: bool) -> bool {
        let presence_rejection = self
            .chat_error
            .clone()
            .filter(|message| message.starts_with("presence choice rejected:\n"));
        struct InboxSnapshot {
            account_id: AccountId,
            health: SessionHealth,
            listed: Option<Result<Vec<ConversationSummary>, String>>,
            list_error: Option<String>,
            from_page_one: bool,
            from_background: bool,
            channels: Result<Vec<ChannelSummary>, ProviderError>,
        }

        let snapshots: Vec<InboxSnapshot> = self
            .chat_providers
            .iter()
            .map(|provider| {
                let account_id = provider.account_id().clone();
                let health = self
                    .observed_health
                    .get(&account_id)
                    .copied()
                    .unwrap_or_else(|| provider.session_health());
                let from_page_one =
                    health == SessionHealth::Connected && provider.has_conversation_list();
                let finished = provider.take_background_inbox_refresh();
                let from_background = finished.is_some();
                let walk_pending = self.older_pages_pending.contains(&account_id);
                let background = if !start_background {
                    from_background || provider.background_inbox_refresh_pending()
                } else if walk_pending {
                    false
                } else {
                    provider.begin_background_inbox_refresh()
                };
                let listed = if let Some(result) = finished {
                    Some(result.map_err(|err| err.message))
                } else if background || !start_background {
                    None
                } else {
                    Some(provider.conversation_list().map_err(|err| err.message))
                };
                InboxSnapshot {
                    account_id,
                    health,
                    listed,
                    list_error: provider.conversation_list_error(),
                    from_page_one,
                    from_background,
                    channels: provider.list_channels(),
                }
            })
            .collect();
        let mut applied_background = false;
        let mut saw_listed = false;

        let mut errors = Vec::new();
        for InboxSnapshot {
            account_id,
            health,
            listed,
            list_error,
            from_page_one,
            from_background,
            channels,
        } in snapshots
        {
            if self.chat_account_disabled(&account_id) {
                continue;
            }
            let health = self
                .observed_health
                .get(&account_id)
                .copied()
                .unwrap_or(health);
            let Some(listed) = listed else {
                continue;
            };
            saw_listed = true;
            if from_background {
                applied_background = true;
            }
            let list = match listed {
                Ok(list) => list,
                Err(err) => {
                    self.note_teams_chat_token_failure(&account_id, &err);
                    errors.push(err);
                    continue;
                }
            };
            if health != SessionHealth::Connected {
                continue;
            }
            if let Some(message) = list_error {
                errors.push(message);
            } else {
                self.note_teams_chat_list_recovered(&account_id);
            }
            let keep_cached = !from_page_one
                && list.is_empty()
                && self
                    .cached_conversations
                    .iter()
                    .any(|chat| chat.account_id == account_id);
            if !keep_cached {
                let presence = self
                    .presence_providers
                    .iter()
                    .find(|provider| provider.account_id() == &account_id)
                    .and_then(|provider| provider.current_presence().ok());
                if self.older_pages_complete.contains(&account_id) {
                    self.merge_newest_page_conversations(&account_id, list, presence, local_hour);
                } else {
                    self.replace_account_conversations(&account_id, list, presence, local_hour);
                    self.conversation_pages_listed.insert(account_id.clone(), 1);
                    self.note_older_pages_pending(&account_id);
                }
            }
            match channels {
                Ok(channels) => {
                    if !(channels.is_empty()
                        && self
                            .cached_channels
                            .iter()
                            .any(|channel| channel.account_id == account_id))
                    {
                        self.replace_account_channels(&account_id, channels);
                    }
                }
                Err(err) => {
                    // Personal Channel gate (and other Unsupported) leave the list empty for that Account.
                    if err.is_gated() {
                        self.replace_account_channels(&account_id, Vec::new());
                    } else {
                        errors.push(err.message);
                    }
                }
            }
            if self.session_use(&account_id) == SessionUse::Down {
                self.call
                    .session_use
                    .insert(account_id, SessionUse::TeamsClient);
            }
        }
        if saw_listed {
            self.chat_error = errors
                .into_iter()
                .next()
                .or_else(|| self.teams_start_errors.values().next().cloned())
                .or(presence_rejection);
        }
        applied_background
    }

    pub fn open_conversation(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.open_conversation_of(None, conversation_id)
    }

    /// Prepend the previous message page on the open Conversation.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn load_older_open_lines(&mut self) -> Result<(), ProviderError> {
        let Some(conversation_id) = self
            .open_thread
            .as_ref()
            .map(|thread| thread.conversation_id.clone())
        else {
            return Err(ProviderError::new("keine offene Conversation"));
        };
        let Some(chat) = self.conversation_for(&conversation_id).cloned() else {
            return Err(ProviderError::new("Conversation nicht gefunden"));
        };
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &chat.account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        let older = provider.older_messages(&conversation_id)?;
        if let Some(thread) = self.open_thread.as_mut() {
            let mut lines: Vec<ChatLine> = older
                .into_iter()
                .filter(|line| thread.lines.iter().all(|shown| shown.id != line.id))
                .collect();
            lines.append(&mut thread.lines);
            thread.lines = lines;
        }
        Ok(())
    }

    /// Open the **Conversation** `conversation_id` of `account_id` (ids can repeat across Accounts).
    pub fn open_account_conversation(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
    ) -> Result<(), ProviderError> {
        self.open_conversation_of(Some(account_id.clone()), conversation_id)
    }

    fn open_conversation_of(
        &mut self,
        account_id: Option<AccountId>,
        conversation_id: &str,
    ) -> Result<(), ProviderError> {
        self.selected_conversation_account = account_id;
        self.selected_conversation_id = Some(conversation_id.to_string());
        match self.open_conversation_unread(conversation_id) {
            Ok(()) => {
                self.chat_error = None;
                Ok(())
            }
            Err(err) => {
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }

    /// The cached **Conversation** `conversation_id`, from the selected Account when ids repeat.
    pub(crate) fn conversation_for(&self, conversation_id: &str) -> Option<&ConversationSummary> {
        let account = self.selected_conversation_account.as_ref();
        self.cached_conversations
            .iter()
            .find(|chat| {
                chat.id == conversation_id && account.is_none_or(|a| &chat.account_id == a)
            })
            .or_else(|| {
                self.cached_conversations
                    .iter()
                    .find(|chat| chat.id == conversation_id)
            })
    }

    fn open_conversation_unread(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        let Some(chat) = self.conversation_for(conversation_id).cloned() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        // Conversations stay readable beside an active Call (ADR-0018).
        if !matches!(
            self.session_use(&chat.account_id),
            SessionUse::TeamsClient | SessionUse::InCall
        ) {
            return Err(ProviderError::new(
                self.settings_session_not_on_teams_client(),
            ));
        }
        let missing_provider = self.settings_chat_provider_missing();
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &chat.account_id)
        else {
            return Err(ProviderError::new(missing_provider));
        };
        let mut lines = provider.open_stream(conversation_id)?;
        if let Some(extra) = self.live_conversation_lines.get(conversation_id) {
            for line in extra {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        if let Err(err) = provider.mark_read(conversation_id)
            && !err.is_gated()
        {
            return Err(err);
        }
        let mut stored = chat.clone();
        stored.unread_count = 0;
        let _ = self.store.upsert_conversation(&stored);
        if let Some(item) = self
            .cached_conversations
            .iter_mut()
            .find(|item| item.id == conversation_id && item.account_id == chat.account_id)
        {
            item.unread_count = 0;
        }
        self.selected_conversation_account = Some(chat.account_id.clone());
        self.open_thread = Some(OpenThread {
            conversation_id: conversation_id.to_string(),
            lines,
        });
        if stored.kind == ConversationKind::Direct
            && let Some(participant_id) = stored.direct_participant_id.clone()
        {
            let _ = provider.begin_direct_presence(&participant_id);
        }
        self.remember_open_row();
        self.request_open_thread_media();
        Ok(())
    }

    pub fn send_conversation_text(
        &mut self,
        conversation_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        let Some(chat) = self.conversation_for(conversation_id).cloned() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        self.send_text_on_account(&chat.account_id, conversation_id, text)
    }

    /// Open a **Channel** posts/replies page in the Hub (beside Conversations).
    pub fn open_channel(&mut self, channel_id: &str) -> Result<(), ProviderError> {
        let Some(channel) = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == channel_id)
            .cloned()
        else {
            return Err(ProviderError::new("Channel nicht gefunden"));
        };
        if !matches!(
            self.session_use(&channel.account_id),
            SessionUse::TeamsClient | SessionUse::InCall
        ) {
            return Err(ProviderError::new(
                self.settings_session_not_on_teams_client(),
            ));
        }
        let missing_provider = self.settings_chat_provider_missing();
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &channel.account_id)
        else {
            return Err(ProviderError::new(missing_provider));
        };
        let lines = provider.open_stream(channel_id)?;
        let _ = provider.mark_read(channel_id);
        if let Some(item) = self
            .cached_channels
            .iter_mut()
            .find(|item| item.id == channel_id)
        {
            item.unread_count = 0;
        }
        let mut stored = channel;
        stored.unread_count = 0;
        let _ = self.store.upsert_channel(&stored);
        self.selected_conversation_account = Some(stored.account_id.clone());
        self.selected_conversation_id = Some(channel_id.to_string());
        self.open_thread = Some(OpenThread {
            conversation_id: channel_id.to_string(),
            lines,
        });
        self.remember_open_row();
        self.request_open_thread_media();
        self.chat_error = None;
        Ok(())
    }

    /// Send plain text in an open **Channel**.
    #[cfg(test)]
    pub fn send_channel_text(&mut self, channel_id: &str, text: &str) -> Result<(), ProviderError> {
        let Some(channel) = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == channel_id)
            .cloned()
        else {
            return Err(ProviderError::new("Channel nicht gefunden"));
        };
        self.send_text_on_account(&channel.account_id, channel_id, text)
    }

    /// One send on the open **Conversation** or **Channel**. `stream.send` names the row.
    pub fn send_open_text(&mut self, _id: &str, text: &str) -> Result<(), ProviderError> {
        let Some(target) = self.stream.send(text) else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        let Some(account_id) = self.account_on_open_icon(&target) else {
            self.remember_open_row();
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        let sent = self.send_text_on_account(&account_id, &target, text);
        self.remember_open_row();
        sent
    }

    fn account_on_open_icon(&self, id: &str) -> Option<AccountId> {
        if self.section == HubSection::Channels {
            return self
                .cached_channels
                .iter()
                .find(|channel| channel.id == id)
                .map(|channel| channel.account_id.clone());
        }
        self.conversation_for(id)
            .map(|chat| chat.account_id.clone())
    }

    fn send_text_on_account(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        if !matches!(
            self.session_use(account_id),
            SessionUse::TeamsClient | SessionUse::InCall
        ) {
            return Err(ProviderError::new(
                self.settings_session_not_on_teams_client(),
            ));
        }
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        if let Err(err) = provider.send_text(target_id, text) {
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        let split = xbabel_core::split_message_code_blocks(text);
        let sent_line = ChatLine {
            id: format!(
                "local-{}",
                self.open_thread
                    .as_ref()
                    .filter(|thread| thread.conversation_id == target_id)
                    .map(|thread| thread.lines.len())
                    .unwrap_or_else(|| {
                        self.live_conversation_lines
                            .get(target_id)
                            .map_or(0, Vec::len)
                    })
            ),
            body: split.text.trim().to_string(),
            parts: split.code_blocks,
            edited: false,
            deleted: false,
            from_self: true,
        };
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == target_id
        {
            thread.lines.push(sent_line.clone());
        }
        upsert_chat_line(
            self.live_conversation_lines
                .entry(target_id.to_string())
                .or_default(),
            sent_line,
        );
        self.chat_error = None;
        Ok(())
    }

    pub(crate) fn apply_org_realtime_message(
        &mut self,
        account_id: &AccountId,
        event: &xbabel_teams::teams_engine::chatsvc::MessageEvent,
        line: Option<ChatLine>,
    ) {
        use xbabel_teams::teams_engine::chatsvc::EventKind;
        if !matches!(event.kind, EventKind::NewMessage | EventKind::MessageUpdate) {
            return;
        }
        let Some(conversation_id) = event.conversation_id.as_deref() else {
            return;
        };
        let mut is_new_message = true;
        if let Some(line) = line {
            is_new_message = upsert_chat_line(
                self.live_conversation_lines
                    .entry(conversation_id.to_string())
                    .or_default(),
                line.clone(),
            );
            if let Some(thread) = self.open_thread.as_mut()
                && thread.conversation_id == conversation_id
            {
                let _ = upsert_chat_line(&mut thread.lines, line.clone());
            }
            if !line.body.is_empty()
                && let Some(chat) = self
                    .cached_conversations
                    .iter_mut()
                    .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
            {
                chat.latest_line = line.body;
                let stored = chat.clone();
                let _ = self.store.upsert_conversation(&stored);
            }
        }
        if event.kind == EventKind::NewMessage && is_new_message {
            let is_active_call_chat =
                self.call.active_call_conversation_id.as_deref() == Some(conversation_id);
            if is_active_call_chat {
                if !self.config.call_cockpit.chat.open {
                    self.call.call_chat_unread_count =
                        self.call.call_chat_unread_count.saturating_add(1);
                    if let Some(chat) = self
                        .cached_conversations
                        .iter_mut()
                        .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
                    {
                        chat.unread_count = chat.unread_count.saturating_add(1);
                        let stored = chat.clone();
                        let _ = self.store.upsert_conversation(&stored);
                    }
                }
            } else if self
                .open_thread
                .as_ref()
                .is_none_or(|thread| thread.conversation_id != conversation_id)
                && let Some(chat) = self
                    .cached_conversations
                    .iter_mut()
                    .find(|chat| chat.id == conversation_id && &chat.account_id == account_id)
            {
                chat.unread_count = chat.unread_count.saturating_add(1);
                let stored = chat.clone();
                let _ = self.store.upsert_conversation(&stored);
            }
        }
    }

    pub(crate) fn apply_org_typing(&mut self, hint: xbabel_core::TypingHint, active: bool) {
        let hints = self
            .live_typing_hints
            .entry(hint.conversation_or_channel_id.clone())
            .or_default();
        hints.retain(|existing| existing.participant_id != hint.participant_id);
        if active {
            hints.push(hint);
        }
    }

    pub(crate) fn apply_org_presence(
        &mut self,
        account_id: &AccountId,
        updates: Vec<xbabel_teams::org_realtime::OrgPresenceUpdate>,
    ) {
        for update in updates {
            let participant_id = Self::presence_participant_key(&update.participant_id);
            let key = (account_id.clone(), participant_id);
            self.live_participant_presence
                .insert(key.clone(), update.status);
            self.presence_seen.insert(key, (self.presence_clock, true));
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn presence_participant_key(participant_id: &str) -> String {
        if participant_id.starts_with("8:live:") {
            participant_id.to_string()
        } else {
            participant_id
                .strip_prefix("8:orgid:")
                .unwrap_or(participant_id)
                .to_string()
        }
    }

    #[cfg(test)]
    pub fn set_presence_clock(&mut self, now_epoch_secs: i64) {
        self.presence_clock = now_epoch_secs;
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn participant_presence(
        &self,
        account_id: &AccountId,
        participant_id: &str,
    ) -> Option<PresenceStatus> {
        if let Some(status) = self.live_participant_presence.get(&(
            account_id.clone(),
            Self::presence_participant_key(participant_id),
        )) {
            return Some(*status);
        }
        self.presence_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .and_then(|provider| provider.presence_for_participant(participant_id).ok())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn is_call_chat_open(&self) -> bool {
        self.config.call_cockpit.chat.open
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_chat_unread_count(&self) -> u32 {
        self.call.call_chat_unread_count
    }

    #[allow(dead_code)]
    pub fn active_call_conversation_id(&self) -> Option<&str> {
        self.call.active_call_conversation_id.as_deref()
    }

    #[allow(dead_code)]
    pub fn set_active_call_conversation(&mut self, conversation_id: Option<String>) {
        self.call.active_call_conversation_id = conversation_id;
        self.call.call_chat_unread_count = 0;
    }

    pub fn collapse_call_chat(&mut self) {
        self.config.call_cockpit.chat.open = false;
        let _ = self.persist_config();
    }

    pub fn expand_call_chat(&mut self) {
        self.config.call_cockpit.chat.open = true;
        self.clear_active_call_chat_unread();
        let _ = self.persist_config();
    }

    #[allow(dead_code)]
    pub fn toggle_call_chat(&mut self) {
        if self.config.call_cockpit.chat.open {
            self.collapse_call_chat();
        } else {
            self.expand_call_chat();
        }
    }

    pub(crate) fn clear_active_call_chat_unread(&mut self) {
        self.call.call_chat_unread_count = 0;
        if let Some(conversation_id) = self.call.active_call_conversation_id.as_deref()
            && let Some(chat) = self
                .cached_conversations
                .iter_mut()
                .find(|chat| chat.id == conversation_id)
        {
            chat.unread_count = 0;
            let stored = chat.clone();
            let _ = self.store.upsert_conversation(&stored);
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_chat_lines(&self) -> Vec<ChatLine> {
        let Some(conversation_id) = self.call.active_call_conversation_id.as_deref() else {
            return Vec::new();
        };
        let mut lines = self
            .conversation_for(conversation_id)
            .and_then(|chat| {
                self.chat_providers
                    .iter()
                    .find(|provider| provider.account_id() == &chat.account_id)
            })
            .and_then(|provider| provider.open_stream(conversation_id).ok())
            .unwrap_or_default();
        if let Some(extra) = self.live_conversation_lines.get(conversation_id) {
            for line in extra {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        if let Some(thread) = self.open_thread.as_ref()
            && thread.conversation_id == conversation_id
        {
            for line in &thread.lines {
                upsert_chat_line(&mut lines, line.clone());
            }
        }
        lines
    }

    fn open_target_account_id(&self, target_id: &str) -> Result<AccountId, ProviderError> {
        if let Some(chat) = self.conversation_for(target_id) {
            return Ok(chat.account_id.clone());
        }
        if let Some(channel) = self
            .cached_channels
            .iter()
            .find(|channel| channel.id == target_id)
        {
            return Ok(channel.account_id.clone());
        }
        Err(ProviderError::new(self.settings_conversation_missing()))
    }

    fn with_open_chat_provider_mut<R>(
        &mut self,
        target_id: &str,
        f: impl FnOnce(&mut dyn ChatProvider) -> Result<R, ProviderError>,
    ) -> Result<R, ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        match f(provider.as_mut()) {
            Ok(value) => {
                self.chat_error = None;
                Ok(value)
            }
            Err(err) => {
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    fn refresh_open_thread_lines(&mut self, target_id: &str) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        let lines = provider.open_stream(target_id)?;
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == target_id
        {
            thread.lines = lines;
        }
        Ok(())
    }

    /// Edit a message on the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn edit_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        self.with_open_chat_provider_mut(target_id, |provider| {
            provider.edit_message(target_id, message_id, text)
        })?;
        self.refresh_open_thread_lines(target_id)
    }

    /// Soft-delete a message on the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn soft_delete_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        self.with_open_chat_provider_mut(target_id, |provider| {
            provider.soft_delete_message(target_id, message_id)
        })?;
        self.refresh_open_thread_lines(target_id)
    }

    /// Undo a soft-delete on the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn undo_delete_open_message(
        &mut self,
        target_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        self.with_open_chat_provider_mut(target_id, |provider| {
            provider.undo_delete_message(target_id, message_id)
        })?;
        self.refresh_open_thread_lines(target_id)
    }

    /// Publish or clear typing on the open Conversation or Channel.
    /// A Personal account whose typing surface is still gated must not paint that gate over the chat list.
    pub fn set_open_typing(&mut self, target_id: &str, active: bool) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        match provider.set_typing(target_id, active) {
            Ok(()) => {
                self.chat_error = None;
                Ok(())
            }
            Err(err) if err.is_gated() => Err(err),
            Err(err) => {
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }

    /// Typing hints for the open Conversation or Channel.
    pub fn open_typing_hints(
        &self,
        target_id: &str,
    ) -> Result<Vec<xbabel_core::TypingHint>, ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        let mut hints = provider.typing_hints(target_id)?;
        if let Some(live) = self.live_typing_hints.get(target_id) {
            for hint in live {
                if !hints
                    .iter()
                    .any(|existing| existing.participant_id == hint.participant_id)
                {
                    hints.push(hint.clone());
                }
            }
        }
        Ok(hints)
    }

    /// Read receipts for the open Conversation or Channel.
    pub fn open_read_receipts(
        &self,
        target_id: &str,
    ) -> Result<Vec<xbabel_core::ReadReceipt>, ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        provider.read_receipts(target_id)
    }

    /// Add a reaction on a message in the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn add_open_reaction(
        &mut self,
        target_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        self.with_open_chat_provider_mut(target_id, |provider| {
            provider.add_reaction(target_id, message_id, reaction)
        })?;
        self.refresh_open_thread_lines(target_id)
    }

    /// Send a GIF into the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn send_open_gif(
        &mut self,
        target_id: &str,
        gif_url: &str,
        title: &str,
    ) -> Result<(), ProviderError> {
        self.with_open_chat_provider_mut(target_id, |provider| {
            provider.send_gif(target_id, gif_url, title)
        })?;
        self.refresh_open_thread_lines(target_id)
    }

    /// Invoke an Adaptive Card action on the open Conversation or Channel.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn invoke_open_card_action(
        &mut self,
        target_id: &str,
        message_id: &str,
        action_name: &str,
        action_value_json: &str,
    ) -> Result<(), ProviderError> {
        self.with_open_chat_provider_mut(target_id, |provider| {
            provider.invoke_card_action(target_id, message_id, action_name, action_value_json)
        })
    }

    /// Remember a chatsvc **ScheduledMessage** (Hub does not invent the send clock).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn remember_scheduled_message(&mut self, message: xbabel_core::ScheduledMessage) {
        self.scheduled_messages
            .retain(|row| !(row.id == message.id && row.account_id == message.account_id));
        self.scheduled_messages.push(message);
    }

    /// Cancel a remembered **ScheduledMessage** through the ChatProvider (Teams holds the clock).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn cancel_scheduled_message(
        &mut self,
        account_id: &AccountId,
        scheduled_message_id: &str,
    ) -> Result<(), ProviderError> {
        let Some(provider) = self
            .chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        match provider.cancel_scheduled_message(scheduled_message_id) {
            Ok(()) => {
                self.scheduled_messages.retain(|row| {
                    !(row.account_id == *account_id && row.id == scheduled_message_id)
                });
                self.chat_error = None;
                Ok(())
            }
            Err(err) => {
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }

    pub fn scheduled_messages(&self) -> &[xbabel_core::ScheduledMessage] {
        &self.scheduled_messages
    }

    #[allow(dead_code)]
    pub fn note_new_message(&mut self, conversation_id: &str, local_hour: u8) -> HubAlert {
        let stored = self
            .cached_conversations
            .iter_mut()
            .find(|chat| chat.id == conversation_id)
            .map(|chat| {
                chat.unread_count = chat.unread_count.saturating_add(1);
                chat.clone()
            });
        if let Some(stored) = stored {
            let _ = self.store.upsert_conversation(&stored);
        }
        let context = self
            .conversation_for(conversation_id)
            .map(|chat| chat.context)
            .unwrap_or(ContextKind::Work);
        let allowed = self.quiet_allows(context, local_hour);
        HubAlert {
            badge: true,
            sound: self.hub_notification_sound() && allowed,
            desktop: allowed,
        }
    }

    pub fn can_place_call(&self, conversation_id: &str) -> bool {
        self.conversation_for(conversation_id)
            .is_some_and(|chat| chat.kind == ConversationKind::Direct)
            && self.conversation_call_ready(conversation_id)
    }

    /// Whether a **Conversation** can be dialed onto the Calls surface.
    /// Anrufen and Video are offered only for a Direct; a Group can still be placed.
    fn conversation_call_ready(&self, conversation_id: &str) -> bool {
        self.conversation_place_ready(conversation_id)
    }

    fn personal_audio_call_ready(&self, account_id: &AccountId) -> bool {
        self.call_providers
            .iter()
            .any(|provider| provider.account_id() == account_id && provider.audio_call_ready())
    }

    fn personal_direct_call_actions(&self, account_id: &AccountId) -> DirectCallActions {
        let ready = self.personal_audio_call_ready(account_id);
        let can_dial = ready
            && self.session_use(account_id) == SessionUse::TeamsClient
            && !self.account_call_busy(account_id);
        DirectCallActions {
            can_dial,
            wave2_unavailable: !ready,
            audio_label: self.chats_place_call_label(),
            video_label: self.calls_video_label(),
        }
    }

    pub(crate) fn personal_wave2_block(&self, conversation_id: &str) -> Option<String> {
        let chat = self.conversation_for(conversation_id)?;
        let personal = self.config.accounts.iter().any(|account| {
            account.id == chat.account_id && account.provider == ProviderKind::TeamsPersonal
        });
        if personal
            && chat.kind == ConversationKind::Direct
            && !self.personal_audio_call_ready(&chat.account_id)
        {
            Some(self.personal_call_wave2_unavailable(&chat.title))
        } else {
            None
        }
    }

    /// Resolve a **DirectoryPerson**'s 1:1 **Conversation** and dial immediately (Audio or Video).
    pub fn call_directory_person(
        &mut self,
        person: &xbabel_core::DirectoryPerson,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        let is_personal = self.config.accounts.iter().any(|account| {
            account.id == person.account_id && account.provider == ProviderKind::TeamsPersonal
        });
        let personal_ready = is_personal && self.personal_audio_call_ready(&person.account_id);
        if is_personal && !personal_ready {
            let message = self.personal_call_wave2_unavailable(&person.display_name);
            self.chat_error = Some(message.clone());
            return Err(ProviderError::new(message));
        }
        let (conversation, _participant) = self.open_directory_person(person)?;
        self.place_call_with_media(&conversation.id, media)?;
        self.directory_dropdown_open = false;
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active_call_camera(&self) -> bool {
        self.call.active_call_camera
    }

    /// Direct **Anrufen** (Audio) and **Video** actions for a **DirectoryPerson** hit.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn directory_person_call_actions(
        &self,
        person: &xbabel_core::DirectoryPerson,
    ) -> Option<DirectCallActions> {
        let provider = self
            .config
            .accounts
            .iter()
            .find(|account| account.id == person.account_id)
            .map(|account| &account.provider)?;
        match provider {
            ProviderKind::TeamsOrg => {
                let can_dial = self.session_use(&person.account_id) == SessionUse::TeamsClient
                    && !self.account_call_busy(&person.account_id);
                Some(DirectCallActions {
                    can_dial,
                    wave2_unavailable: false,
                    audio_label: self.chats_place_call_label(),
                    video_label: self.calls_video_label(),
                })
            }
            ProviderKind::TeamsPersonal => {
                Some(self.personal_direct_call_actions(&person.account_id))
            }
            _ => None,
        }
    }

    /// Mail and status under the title of the open Teams 1:1.
    pub fn open_chat_peer(&self) -> Option<OpenChatPeer> {
        let conversation_id = &self.open_thread.as_ref()?.conversation_id;
        let chat = self
            .cached_conversations
            .iter()
            .find(|chat| &chat.id == conversation_id)?;
        if chat.kind != ConversationKind::Direct {
            return None;
        }
        if !matches!(
            self.provider_of_account(&chat.account_id),
            ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
        ) {
            return None;
        }
        let presence = chat
            .direct_participant_id
            .as_ref()
            .and_then(|id| {
                self.live_participant_presence
                    .get(&(chat.account_id.clone(), id.clone()))
                    .copied()
            })
            .or(chat.presence);
        Some(OpenChatPeer {
            email: chat.direct_participant_email.clone(),
            presence,
        })
    }

    /// Direct **Anrufen** (Audio) and **Video** actions for a 1:1 **Conversation** header.
    pub fn conversation_header_call_actions(
        &self,
        conversation_id: &str,
    ) -> Option<DirectCallActions> {
        let chat = self.conversation_for(conversation_id)?;
        if chat.kind != ConversationKind::Direct {
            return None;
        }
        let provider = self
            .config
            .accounts
            .iter()
            .find(|account| account.id == chat.account_id)
            .map(|account| &account.provider)?;
        let actions = DirectCallActions {
            can_dial: self.can_place_call(conversation_id),
            wave2_unavailable: false,
            audio_label: self.chats_place_call_label(),
            video_label: self.calls_video_label(),
        };
        match provider {
            ProviderKind::TeamsOrg => Some(actions),
            ProviderKind::TeamsPersonal => {
                Some(self.personal_direct_call_actions(&chat.account_id))
            }
            _ => None,
        }
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn can_place_sip_call(&self, endpoint_id: &str) -> bool {
        if self.media_busy() {
            return false;
        }
        let Some(endpoint) = self
            .config
            .sip_endpoints
            .iter()
            .find(|ep| ep.id == endpoint_id)
        else {
            return false;
        };
        endpoint.enabled
            && self.session_use(&endpoint.account_id) == SessionUse::TeamsClient
            && self
                .call_providers
                .iter()
                .any(|provider| provider.account_id() == &endpoint.account_id)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn place_sip_call(&mut self, endpoint_id: &str, target: &str) -> Result<(), ProviderError> {
        if !self.can_place_sip_call(endpoint_id) {
            return Err(ProviderError::new(self.settings_sip_call_unavailable()));
        }
        let missing_endpoint = self.settings_sip_endpoint_missing();
        let account_id = self
            .config
            .sip_endpoints
            .iter()
            .find(|ep| ep.id == endpoint_id)
            .map(|ep| ep.account_id.clone())
            .ok_or_else(|| ProviderError::new(missing_endpoint))?;
        self.call_provider_mut(&account_id)?.place_call(target)?;
        let state = self
            .call_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
            .and_then(|provider| provider.call_state());
        self.apply_reported_call(account_id.clone(), state);
        self.note_outgoing_call_history(
            &account_id,
            target,
            matches!(state, Some(CallState::Connected)),
        );
        Ok(())
    }

    /// True when this **Account** already has an active or ringing **Call**.
    pub fn account_call_busy(&self, account_id: &AccountId) -> bool {
        matches!(
            self.session_use(account_id),
            SessionUse::InCall | SessionUse::BorrowedByMeeting
        ) || self.call.call_banner.as_ref().is_some_and(|banner| {
            &banner.account_id == account_id
                && matches!(
                    banner.state,
                    CallState::Dialing | CallState::Connected | CallState::RingingIncoming
                )
        })
    }

    /// True when a Hub **Call** owns audio (blocks new calls and MeetingStage joins).
    pub fn active_call_media(&self) -> bool {
        self.call
            .session_use
            .values()
            .any(|use_state| matches!(use_state, SessionUse::InCall))
            || self.call.call_banner.as_ref().is_some_and(|banner| {
                matches!(
                    banner.state,
                    CallState::Dialing | CallState::Connected | CallState::RingingIncoming
                )
            })
    }

    /// True when placing another **Call** must wait (active call or open MeetingStage).
    pub fn media_busy(&self) -> bool {
        self.active_stage.is_some() || self.active_call_media()
    }

    pub fn follow_call_state(&mut self) {
        let dialing: Vec<AccountId> = self
            .call_providers
            .iter()
            .filter(|provider| provider.call_state() == Some(CallState::Connected))
            .map(|provider| provider.account_id().clone())
            .filter(|account_id| {
                self.call.call_banner.as_ref().is_some_and(|banner| {
                    banner.account_id == *account_id && banner.state == CallState::Dialing
                })
            })
            .collect();
        for account_id in dialing {
            self.finish_connected_call(account_id);
        }
    }

    pub fn poll_calls(&mut self, local_hour: u8) -> Option<HubAlert> {
        let incoming: Vec<(AccountId, xbabel_core::IncomingCallOffer)> = self
            .call_providers
            .iter_mut()
            .filter_map(|provider| {
                let account_id = provider.account_id().clone();
                provider
                    .take_incoming_offer()
                    .map(|offer| (account_id, offer))
            })
            .collect();
        let mut alert = None;
        for (account_id, offer) in incoming {
            alert = Some(self.receive_incoming_call_offer(&account_id, offer, local_hour));
        }
        let ringing: Vec<AccountId> = self
            .call_providers
            .iter()
            .filter(|provider| provider.call_state() == Some(CallState::RingingIncoming))
            .map(|provider| provider.account_id().clone())
            .collect();
        for account_id in ringing {
            let already = self.call.call_banner.as_ref().is_some_and(|banner| {
                banner.account_id == account_id && banner.state == CallState::RingingIncoming
            });
            if already {
                continue;
            }
            alert = Some(self.receive_incoming_call(&account_id, local_hour));
        }
        self.queued_ringtone = self.call_ringtone();
        alert
    }

    pub fn receive_incoming_call_offer(
        &mut self,
        account_id: &AccountId,
        offer: xbabel_core::IncomingCallOffer,
        local_hour: u8,
    ) -> HubAlert {
        self.incoming_offer = Some((account_id.clone(), offer));
        self.receive_incoming_call(account_id, local_hour)
    }

    pub fn incoming_call_banner(&self) -> Option<IncomingCallBanner> {
        let banner = self
            .call
            .call_banner
            .as_ref()
            .filter(|b| b.state == CallState::RingingIncoming)?;
        let offer = self
            .incoming_offer
            .as_ref()
            .filter(|(id, _)| id == &banner.account_id)
            .map(|(_, offer)| offer);
        let account_name = self.account_display_name(&banner.account_id);
        let caller_name = offer
            .map(|o| o.caller.display_name.clone())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| account_name.clone());
        let video = offer.is_some_and(|o| o.video);
        let is_group = offer.is_some_and(|o| o.is_group);
        let subject = offer.and_then(|o| o.subject.clone());
        Some(IncomingCallBanner {
            account_id: banner.account_id.clone(),
            caller_name: caller_name.clone(),
            video,
            media_indicator_label: self.calls_media_indicator_label(video),
            accept_audio_label: self.calls_accept_audio_label(),
            accept_video_label: self.calls_accept_video_label(),
            reject_label: self.calls_reject_label(),
            is_group,
            subject,
            title: self.incoming_call_banner_title(&caller_name, video, &account_name),
        })
    }

    pub fn receive_incoming_call(&mut self, account_id: &AccountId, local_hour: u8) -> HubAlert {
        if self.session_use(account_id) == SessionUse::BorrowedByMeeting {
            self.call.incoming_on_stage = true;
            return HubAlert {
                badge: false,
                sound: false,
                desktop: false,
            };
        }
        // Busy Account still shows the offer; accept ends the active Call, reject leaves it.
        self.set_call_banner(Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::RingingIncoming,
        }));
        self.ringing_local_hour = Some(local_hour);
        self.call.incoming_on_stage = false;
        let context = self
            .config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.context)
            .unwrap_or(ContextKind::Work);
        let counterpart = self
            .incoming_offer
            .as_ref()
            .filter(|(id, _)| id == account_id)
            .map(|(_, offer)| offer.caller.display_name.clone())
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| self.account_display_name(account_id));
        self.note_incoming_call_history(account_id, &counterpart);
        let allowed = self.quiet_allows(context, local_hour);
        HubAlert {
            badge: true,
            sound: self.hub_notification_sound() && allowed,
            desktop: allowed,
        }
    }

    /// The one ringtone the Hub ships, on the saved speaker, while a Call is ringing.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_ringtone(&self) -> Option<CallRingtone> {
        let ringing = self
            .call
            .call_banner
            .as_ref()
            .is_some_and(|banner| banner.state == CallState::RingingIncoming);
        if !ringing || !self.hub_notification_sound() {
            return None;
        }
        let account_id = self.call.call_banner.as_ref()?.account_id.clone();
        let hour = self.ringing_local_hour?;
        let context = self
            .config
            .accounts
            .iter()
            .find(|account| account.id == account_id)
            .map(|account| account.context)
            .unwrap_or(ContextKind::Work);
        if !self.quiet_allows(context, hour) {
            return None;
        }
        Some(CallRingtone {
            speaker: self.hub_call_devices().speaker,
            samples: HUB_RINGTONE_SAMPLES,
        })
    }

    /// Tone queued by the Hub poll for the saved speaker. Empty until that poll runs.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn queued_call_ringtone(&self) -> Option<CallRingtone> {
        self.queued_ringtone.clone()
    }

    pub fn mute_call(&mut self, account_id: &AccountId, muted: bool) -> Result<(), ProviderError> {
        self.call_provider_mut(account_id)?.set_muted(muted)?;
        self.call.call_muted = muted;
        Ok(())
    }

    pub fn is_call_muted(&self) -> bool {
        self.call.call_muted
    }

    /// Live self-view mirror for the **Call** that is up.
    pub fn call_self_view_mirrored(&self) -> bool {
        self.call_self_view_mirrored
    }

    /// Changes the live self-view mirror for this **Call** and leaves the saved mirror.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_call_self_view_mirrored(&mut self, mirrored: bool) {
        self.call_self_view_mirrored = mirrored;
    }

    /// Toggle microphone mute in both directions based on current local/server-synced state.
    pub fn toggle_mute(&mut self, account_id: &AccountId) -> Result<bool, ProviderError> {
        let next = !self.call.call_muted;
        self.mute_call(account_id, next)?;
        Ok(next)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_mic_settings(&self) -> xbabel_core::MicSettings {
        self.call_mic_settings
    }

    /// Apply explicit `MicSettings` to the active `CallProvider`.
    pub fn set_call_mic_settings(
        &mut self,
        account_id: &AccountId,
        settings: xbabel_core::MicSettings,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::SetMicSettings(settings))?;
            provider.drain_call_events()
        };
        self.call_mic_settings = settings;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Switch outgoing noise suppression between `Auto` (DeepFilterNet3), `Low` (WebRTC NS), and `Off` (music mode).
    pub fn set_call_noise_suppression(
        &mut self,
        account_id: &AccountId,
        mode: xbabel_core::NoiseSuppression,
    ) -> Result<(), ProviderError> {
        let settings = xbabel_core::MicSettings {
            noise_suppression: mode,
            music_mode: matches!(mode, xbabel_core::NoiseSuppression::Off),
        };
        self.set_call_mic_settings(account_id, settings)
    }

    /// Trigger `CallCommand::RefreshDevices` on the active `CallProvider` (Linux USB/Bluetooth hotplug).
    pub fn refresh_call_audio_devices(
        &mut self,
        account_id: &AccountId,
    ) -> Result<xbabel_core::DeviceLists, ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            if let Err(err) =
                provider.dispatch_call_command(xbabel_core::CallCommand::RefreshDevices)
            {
                self.call_audio_refreshed = false;
                return Err(err);
            }
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        self.call_audio_refreshed = true;
        Ok(self.call_audio_devices.clone())
    }

    /// Open the Call audio popover, triggering `RefreshDevices` for Linux hotplug first.
    pub fn open_call_audio_menu(
        &mut self,
        account_id: &AccountId,
    ) -> Result<CallAudioPopoverState, ProviderError> {
        self.refresh_call_audio_devices(account_id)?;
        Ok(self.call_audio_popover_state())
    }

    /// Select the active microphone device via `CallCommand::SelectInput`.
    /// On a SIP **Call** the choice lasts for that **Call** and is not saved.
    pub fn select_call_audio_input(
        &mut self,
        account_id: &AccountId,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), ProviderError> {
        if self.sip_call_is_up(account_id) {
            self.selected_audio_input = choice;
            return Ok(());
        }
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider
                .dispatch_call_command(xbabel_core::CallCommand::SelectInput(choice.clone()))?;
            provider.drain_call_events()
        };
        self.selected_audio_input = choice;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Select the active speaker device via `CallCommand::SelectOutput`.
    /// On a SIP **Call** the choice lasts for that **Call** and is not saved.
    pub fn select_call_audio_output(
        &mut self,
        account_id: &AccountId,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), ProviderError> {
        if self.sip_call_is_up(account_id) {
            self.selected_audio_output = choice;
            return Ok(());
        }
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider
                .dispatch_call_command(xbabel_core::CallCommand::SelectOutput(choice.clone()))?;
            provider.drain_call_events()
        };
        self.selected_audio_output = choice;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    fn audio_device_picker_options(
        &self,
        devices: &[xbabel_core::AudioDevice],
        selected: &xbabel_core::DeviceChoice,
    ) -> Vec<CallAudioDeviceOption> {
        const SYSTEM_ALIAS_PREFIXES: [&str; 3] = ["default", "communication", "sysdefault"];
        let mut options = vec![CallAudioDeviceOption {
            choice: xbabel_core::DeviceChoice::SystemDefault,
            label: self.calls_default_audio_device_label().to_owned(),
            selected: *selected == xbabel_core::DeviceChoice::SystemDefault,
        }];
        for device in devices {
            let trimmed = device.name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let lower_name = trimmed.to_lowercase();
            let lower_key = device.key.to_lowercase();
            if SYSTEM_ALIAS_PREFIXES
                .iter()
                .any(|prefix| lower_name.starts_with(prefix) || lower_key == *prefix)
            {
                continue;
            }
            let choice = xbabel_core::DeviceChoice::Device(device.key.clone());
            options.push(CallAudioDeviceOption {
                selected: *selected == choice,
                choice,
                label: device.name.clone(),
            });
        }
        options
    }

    /// State for the active **Call** audio popover (`Auto`/`Low`/`Off`, microphone & speaker pickers, refresh trigger).
    pub fn call_audio_popover_state(&self) -> CallAudioPopoverState {
        let active_mode = if self.call_mic_settings.music_mode {
            xbabel_core::NoiseSuppression::Off
        } else {
            self.call_mic_settings.noise_suppression
        };
        let noise_options = [
            xbabel_core::NoiseSuppression::Auto,
            xbabel_core::NoiseSuppression::Low,
            xbabel_core::NoiseSuppression::Off,
        ]
        .map(|mode| CallNoiseOption {
            mode,
            label: self.calls_noise_suppression_label(mode),
            selected: active_mode == mode,
        });
        let choice = self.in_call_devices();
        CallAudioPopoverState {
            button_label: self.calls_audio_button_label(),
            noise_heading: self.calls_noise_suppression_heading(),
            noise_options,
            microphone_heading: self.calls_microphone_heading(),
            inputs: self.audio_device_picker_options(self.call_picker_inputs(), &choice.microphone),
            speaker_heading: self.calls_speaker_heading(),
            outputs: self.audio_device_picker_options(self.call_picker_outputs(), &choice.speaker),
            refresh_label: self.calls_refresh_devices_label(),
        }
    }

    /// Live `CallHealth` badge for the Call bar (quality level, RTT ms, packet loss %).
    pub fn call_health_indicator(&self) -> Option<CallHealthIndicator> {
        let health = self.call.active_call_health.as_ref()?;
        Some(CallHealthIndicator {
            level: health.level,
            level_label: self.calls_health_level_label(health.level),
            round_trip_ms: health.round_trip_ms,
            packet_loss_tenths_percent: health.packet_loss_tenths_percent,
            cpu_limited: health.cpu_limited,
            limitation: health.limitation,
            summary: self.calls_health_summary(health),
        })
    }

    /// Enable or disable the local camera for an active Call via `CallCommand::SetCamera`.
    pub fn set_call_camera(
        &mut self,
        account_id: &AccountId,
        enabled: bool,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::SetCamera(enabled))?;
            provider.drain_call_events()
        };
        self.call.active_call_camera = enabled;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Toggle the local camera on or off for the active Call.
    pub fn toggle_camera(&mut self, account_id: &AccountId) -> Result<bool, ProviderError> {
        let next = !self.call.active_call_camera;
        self.set_call_camera(account_id, next)?;
        Ok(next)
    }

    /// Enumerate available camera devices on the active CallProvider.
    pub fn refresh_call_cameras(
        &mut self,
        account_id: &AccountId,
    ) -> Result<Vec<xbabel_core::CameraDevice>, ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            if let Err(err) = provider.dispatch_call_command(xbabel_core::CallCommand::ListCameras)
            {
                self.call_cameras_refreshed = false;
                return Err(err);
            }
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        self.call_cameras_refreshed = true;
        Ok(self.call_cameras.clone())
    }

    /// Select a camera device (live-restarting capture if the camera is currently active).
    pub fn select_call_camera(
        &mut self,
        account_id: &AccountId,
        choice: xbabel_core::DeviceChoice,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider
                .dispatch_call_command(xbabel_core::CallCommand::SelectCamera(choice.clone()))?;
            provider.drain_call_events()
        };
        self.selected_camera = choice;
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn call_cameras(&self) -> &[xbabel_core::CameraDevice] {
        &self.call_cameras
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn selected_camera(&self) -> &xbabel_core::DeviceChoice {
        &self.selected_camera
    }

    fn call_picker_inputs(&self) -> &[xbabel_core::AudioDevice] {
        if self.computer_call_devices.is_some() {
            &self.hub_listed_inputs
        } else {
            &self.call_audio_devices.inputs
        }
    }

    fn call_picker_outputs(&self) -> &[xbabel_core::AudioDevice] {
        if self.computer_call_devices.is_some() {
            &self.hub_listed_outputs
        } else {
            &self.call_audio_devices.outputs
        }
    }

    fn call_picker_cameras(&self) -> &[xbabel_core::CameraDevice] {
        if self.computer_call_devices.is_some() {
            &self.hub_listed_cameras
        } else {
            &self.call_cameras
        }
    }

    /// Camera picker entries for the Call controls (`SystemDefault` plus discovered cameras).
    pub fn call_camera_picker_options(&self) -> Vec<CallCameraOption> {
        let selected = self.in_call_devices().camera;
        let mut options = vec![CallCameraOption {
            choice: xbabel_core::DeviceChoice::SystemDefault,
            label: self.calls_default_camera_label().to_owned(),
            selected: selected == xbabel_core::DeviceChoice::SystemDefault,
        }];
        for camera in self.call_picker_cameras() {
            let choice = xbabel_core::DeviceChoice::Device(camera.key.clone());
            options.push(CallCameraOption {
                selected: selected == choice,
                choice,
                label: camera.name.clone(),
            });
        }
        options
    }

    /// Toolbar state for mid-call screen sharing (Wayland portal vs X11 list).
    pub fn call_share_toolbar_state(&self) -> CallShareToolbarState {
        let sharing = self.call.active_call_local_share.is_some()
            || self
                .call
                .active_video_keys
                .contains(&xbabel_core::VideoKey::LocalScreen);
        let toggle_label = if sharing {
            self.calls_stop_share_label()
        } else {
            self.calls_share_screen_label()
        };
        CallShareToolbarState {
            sharing,
            picker: self.call_share_picker,
            toggle_label,
            portal_screen_label: self.calls_share_entire_screen_label(),
            portal_window_label: self.calls_share_window_label(),
            sources: self.call.call_share_sources.clone(),
            local_share_label: self.call.active_call_local_share.clone(),
            computer_audio_disabled: cfg!(target_os = "linux"),
        }
    }

    /// Query `SharePicker` (`Portal` on Wayland, `List` on X11) and enumerate sources only for `List`.
    pub fn refresh_call_share_sources(
        &mut self,
        account_id: &AccountId,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::RefreshShareSources)?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Start mid-call Wayland/macOS portal screen sharing (`Screen` or `Window`).
    pub fn start_portal_screen_share(
        &mut self,
        account_id: &AccountId,
        kind: xbabel_core::ShareKind,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::StartPortalShare(kind))?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Start mid-call X11 screen sharing for an enumerated `ShareSource`.
    pub fn start_screen_share_source(
        &mut self,
        account_id: &AccountId,
        source: xbabel_core::ShareSource,
    ) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::StartShare(source))?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Stop an active local screen share mid-call.
    pub fn stop_screen_share(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::StopShare)?;
            provider.drain_call_events()
        };
        self.call.active_call_local_share = None;
        self.call
            .active_video_keys
            .remove(&xbabel_core::VideoKey::LocalScreen);
        self.call
            .pending_video_frames
            .remove(&xbabel_core::VideoKey::LocalScreen);
        self.call
            .pending_stopped_video_keys
            .push(xbabel_core::VideoKey::LocalScreen);
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// Enable or disable computer-audio sharing during screen share (disabled on Linux in V1).
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    pub fn set_call_share_sound(
        &mut self,
        account_id: &AccountId,
        enabled: bool,
    ) -> Result<(), ProviderError> {
        if cfg!(target_os = "linux") && enabled {
            return Err(ProviderError::new(
                "Computer-Audio-Freigabe ist unter Linux in V1 deaktiviert",
            ));
        }
        let events = {
            let provider = self.call_provider_mut(account_id)?;
            provider.dispatch_call_command(xbabel_core::CallCommand::SetShareSound(enabled))?;
            provider.drain_call_events()
        };
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
        Ok(())
    }

    /// View model for the active **Call** media stage (remote HD Participant tiles, shared screen, mirrored self-view PiP).
    pub fn call_stage_view_model(&self) -> Option<CallStageViewModel> {
        let account_id = self.call.call_video_account.clone().or_else(|| {
            self.call
                .call_banner
                .as_ref()
                .filter(|b| matches!(b.state, CallState::Connected | CallState::Dialing))
                .map(|b| b.account_id.clone())
        })?;
        let media = self.call_media_surface();
        let mut remote_tiles = Vec::new();
        let mut seen_ids = HashSet::new();
        if let Some(surface) = &media {
            for tile in &surface.tiles {
                let key = xbabel_core::VideoKey::Participant(tile.participant.id.clone());
                let has_video = self.call.active_video_keys.contains(&key);
                seen_ids.insert(tile.participant.id.clone());
                remote_tiles.push(CallRemoteTile {
                    participant_id: tile.participant.id.clone(),
                    display_name: tile.participant.display_name.clone(),
                    video_key: key,
                    has_video,
                });
            }
        }
        for key in &self.call.active_video_keys {
            if let xbabel_core::VideoKey::Participant(id) = key
                && seen_ids.insert(id.clone())
            {
                remote_tiles.push(CallRemoteTile {
                    participant_id: id.clone(),
                    display_name: id.clone(),
                    video_key: key.clone(),
                    has_video: true,
                });
            }
        }
        let local_shared_screen = if self.call.active_call_local_share.is_some()
            || self
                .call
                .active_video_keys
                .contains(&xbabel_core::VideoKey::LocalScreen)
        {
            let sharer_name = match self.call.active_call_local_share.as_deref() {
                Some(label) if !label.trim().is_empty() => {
                    format!("{} ({})", self.calls_local_share_label(), label)
                }
                _ => self.calls_local_share_label().to_owned(),
            };
            Some(CallSharedScreenStage {
                video_key: xbabel_core::VideoKey::LocalScreen,
                sharer_name,
                is_local: true,
            })
        } else {
            None
        };
        let shared_screen = local_shared_screen
            .or_else(|| {
                media
                    .as_ref()
                    .and_then(|m| m.shared_screen.as_ref())
                    .map(|share| CallSharedScreenStage {
                        video_key: xbabel_core::VideoKey::Screen,
                        sharer_name: share.participant.display_name.clone(),
                        is_local: false,
                    })
            })
            .or_else(|| {
                self.call.active_call_remote_share.as_ref().map(|sharer| {
                    let display = remote_tiles
                        .iter()
                        .find(|tile| tile.participant_id == *sharer)
                        .map(|tile| tile.display_name.clone())
                        .unwrap_or_else(|| sharer.clone());
                    CallSharedScreenStage {
                        video_key: xbabel_core::VideoKey::Screen,
                        sharer_name: display,
                        is_local: false,
                    }
                })
            })
            .or_else(|| {
                self.call
                    .active_video_keys
                    .contains(&xbabel_core::VideoKey::Screen)
                    .then(|| CallSharedScreenStage {
                        video_key: xbabel_core::VideoKey::Screen,
                        sharer_name: self.calls_shared_screen_heading().to_owned(),
                        is_local: false,
                    })
            });
        let layout = if shared_screen.is_some() {
            CallStageLayout::CameraStripAboveShare
        } else {
            CallStageLayout::TileGrid
        };
        let self_view_pip = self.call.active_call_camera.then(|| CallSelfViewPip {
            video_key: xbabel_core::VideoKey::LocalCamera,
            label: self.calls_self_view_label().to_owned(),
            mirrored: self.call_self_view_mirrored(),
        });
        Some(CallStageViewModel {
            account_id,
            layout,
            remote_tiles,
            shared_screen,
            self_view_pip,
        })
    }

    /// Flush queued video frame uploads, stopped streams, and hangup clears into `CallPictures`.
    pub(crate) fn flush_call_pictures(
        &mut self,
        pictures: &mut crate::call_pictures::CallPictures,
        now: std::time::Instant,
        drop_hook: &mut impl crate::call_pictures::ImageDropHook,
    ) {
        if std::mem::take(&mut self.call.pending_clear_video_pictures) {
            pictures.clear(drop_hook);
        }
        for key in std::mem::take(&mut self.call.pending_stopped_video_keys) {
            pictures.forget(&key, drop_hook);
        }
        let frames = std::mem::take(&mut self.call.pending_video_frames);
        if !frames.is_empty() {
            pictures.apply_frames(frames, now, drop_hook);
        }
    }

    /// Apply a `CallEvent` from an async calling runtime or provider into Hub state.
    pub fn apply_call_event(&mut self, account_id: AccountId, event: xbabel_core::CallEvent) {
        match event {
            xbabel_core::CallEvent::State(state) => match state {
                CallState::Ended => self.end_call(&account_id),
                other => self.apply_reported_call(account_id, Some(other)),
            },
            xbabel_core::CallEvent::Muted(muted) => {
                self.call.call_muted = muted;
            }
            xbabel_core::CallEvent::MicSettings(settings) => {
                self.call_mic_settings = settings;
            }
            xbabel_core::CallEvent::Devices(lists) => {
                self.call_audio_devices = lists;
            }
            xbabel_core::CallEvent::SelectedAudioDevices { input, output } => {
                self.selected_audio_input = input;
                self.selected_audio_output = output;
            }
            xbabel_core::CallEvent::Health(health) => {
                self.call.active_call_health = Some(health);
            }
            xbabel_core::CallEvent::Camera(camera) => {
                self.call.active_call_camera = camera;
                if !camera {
                    self.call
                        .active_video_keys
                        .remove(&xbabel_core::VideoKey::LocalCamera);
                    self.call
                        .pending_video_frames
                        .remove(&xbabel_core::VideoKey::LocalCamera);
                    self.call
                        .pending_stopped_video_keys
                        .push(xbabel_core::VideoKey::LocalCamera);
                }
            }
            xbabel_core::CallEvent::Cameras(cameras) => {
                self.call_cameras = cameras;
            }
            xbabel_core::CallEvent::SharePicker(picker) => {
                self.call_share_picker = picker;
            }
            xbabel_core::CallEvent::ShareSources(sources) => {
                self.call.call_share_sources = sources;
            }
            xbabel_core::CallEvent::LocalShare(label) => {
                let stopped = label.is_none();
                self.call.active_call_local_share = label;
                if stopped {
                    self.call
                        .active_video_keys
                        .remove(&xbabel_core::VideoKey::LocalScreen);
                    self.call
                        .pending_video_frames
                        .remove(&xbabel_core::VideoKey::LocalScreen);
                    self.call
                        .pending_stopped_video_keys
                        .push(xbabel_core::VideoKey::LocalScreen);
                }
            }
            xbabel_core::CallEvent::ScreenShare(sharer) => {
                let stopped = sharer.is_none();
                self.call.active_call_remote_share = sharer;
                if stopped {
                    self.call
                        .active_video_keys
                        .remove(&xbabel_core::VideoKey::Screen);
                    self.call
                        .pending_video_frames
                        .remove(&xbabel_core::VideoKey::Screen);
                    self.call
                        .pending_stopped_video_keys
                        .push(xbabel_core::VideoKey::Screen);
                }
            }
            xbabel_core::CallEvent::VideoReady(frames) => {
                for (key, picture) in frames {
                    self.call.active_video_keys.insert(key.clone());
                    self.call.pending_video_frames.insert(key, picture);
                }
            }
            xbabel_core::CallEvent::VideoStopped(key) => {
                self.call.active_video_keys.remove(&key);
                self.call.pending_video_frames.remove(&key);
                self.call.pending_stopped_video_keys.push(key);
            }
            xbabel_core::CallEvent::Failed(message) => {
                self.chat_error = Some(message);
            }
            xbabel_core::CallEvent::IncomingRing(offer) => {
                let alert =
                    self.receive_incoming_call_offer(&account_id, offer, Local::now().hour() as u8);
                self.message_alerts.push(alert);
            }
            xbabel_core::CallEvent::RingEnded { ring_id, .. } => {
                let matches = self
                    .incoming_offer
                    .as_ref()
                    .is_some_and(|(id, offer)| id == &account_id && offer.ring_id == ring_id);
                if matches {
                    self.finish_unanswered_incoming(&account_id);
                    self.incoming_offer = None;
                    self.call.incoming_on_stage = false;
                    if self.session_use(&account_id) == SessionUse::InCall {
                        self.set_call_banner(Some(CallBanner {
                            account_id,
                            state: CallState::Connected,
                        }));
                    } else if self.call.call_banner.as_ref().is_some_and(|b| {
                        b.account_id == account_id && b.state == CallState::RingingIncoming
                    }) {
                        self.set_call_banner(None);
                        self.call.call_started_epoch_secs = None;
                    }
                }
            }
            xbabel_core::CallEvent::Media(surface) => {
                self.call.call_media_override = Some(surface);
            }
            xbabel_core::CallEvent::Progress(progress) => {
                self.call.outgoing_call_progress = Some(progress);
            }
            xbabel_core::CallEvent::Renegotiating { .. } | xbabel_core::CallEvent::Notice(_) => {}
        }
    }

    pub(crate) fn session_use(&self, account_id: &AccountId) -> SessionUse {
        self.call
            .session_use
            .get(account_id)
            .copied()
            .unwrap_or(SessionUse::Down)
    }

    pub(crate) fn blocks_teams_join(&self, account_id: &AccountId) -> bool {
        self.session_use(account_id) == SessionUse::InCall
    }

    pub(crate) fn mark_session_borrowed(&mut self, account_id: &AccountId) {
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::BorrowedByMeeting);
    }

    pub(crate) fn mark_session_teams_client(&mut self, account_id: &AccountId) {
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::TeamsClient);
    }

    pub(crate) fn restore_session_use(&mut self, account_id: &AccountId, previous: SessionUse) {
        self.call.session_use.insert(account_id.clone(), previous);
    }

    pub(crate) fn apply_reported_call(&mut self, account_id: AccountId, state: Option<CallState>) {
        match state {
            Some(CallState::Connected) => {
                self.call.outgoing_call_progress = None;
                self.finish_connected_call(account_id)
            }
            Some(CallState::Dialing) => {
                self.call.call_video_account = None;
                self.call.call_started_epoch_secs = None;
                self.call_audio_refreshed = false;
                self.call_cameras_refreshed = false;
                self.set_call_banner(Some(CallBanner {
                    account_id,
                    state: CallState::Dialing,
                }));
            }
            _ => {}
        }
    }

    pub(crate) fn finish_connected_call(&mut self, account_id: AccountId) {
        if self.session_use(&account_id) == SessionUse::BorrowedByMeeting {
            return;
        }
        self.call
            .session_use
            .insert(account_id.clone(), SessionUse::InCall);
        self.set_call_banner(Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::Connected,
        }));
        if self.call.call_started_epoch_secs.is_none() {
            self.call.call_started_epoch_secs = Some(Utc::now().timestamp());
        }
        self.call.call_video_account = Some(account_id.clone());
        self.set_section(HubSection::Calls);
        // Hub-owned Call media (tiles / shared screen) stays in-window — no second Teams window.
        let hub_media = self
            .call_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
            .and_then(|provider| provider.call_media())
            .is_some();
        if !hub_media {
            self.show_teams_client_call_window(&account_id);
        }
        self.stop_device_check();
        if self.computer_call_devices.is_some() {
            let _ = self.refresh_hub_call_devices();
        }
        self.apply_saved_hub_call_devices_once(&account_id);
    }

    fn sip_call_is_up(&self, account_id: &AccountId) -> bool {
        self.account_is_sip(account_id)
            && self.call.call_banner.as_ref().is_some_and(|banner| {
                &banner.account_id == account_id
                    && matches!(banner.state, CallState::Dialing | CallState::Connected)
            })
    }

    pub(super) fn account_is_sip(&self, account_id: &AccountId) -> bool {
        self.config
            .accounts
            .iter()
            .any(|account| &account.id == account_id && account.provider == ProviderKind::Sip)
    }

    pub(crate) fn call_provider_mut(
        &mut self,
        account_id: &AccountId,
    ) -> Result<&mut Box<dyn CallProvider>, ProviderError> {
        let missing = self.settings_call_provider_missing();
        self.call_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)
            .ok_or_else(|| ProviderError::new(missing))
    }

    fn merge_newest_page_conversations(
        &mut self,
        account_id: &AccountId,
        list: Vec<ConversationSummary>,
        presence: Option<PresenceStatus>,
        local_hour: u8,
    ) {
        if let Some(presence) = presence {
            self.presence_by_account
                .insert(account_id.clone(), presence);
        }
        for chat in list {
            if !chat.kind.is_stored() {
                continue;
            }
            let prior_unread = self
                .cached_conversations
                .iter()
                .find(|item| item.id == chat.id && item.account_id == chat.account_id)
                .map(|item| item.unread_count)
                .unwrap_or(0);
            if chat.unread_count > prior_unread {
                let allowed = self.quiet_allows(chat.context, local_hour);
                let muted = self.conversation_is_muted(&chat);
                self.message_alerts.push(HubAlert {
                    badge: true,
                    sound: self.hub_notification_sound() && allowed && !muted,
                    desktop: allowed,
                });
            }
            let _ = self.store.upsert_conversation(&chat);
            if let Some(existing) = self
                .cached_conversations
                .iter_mut()
                .find(|item| item.id == chat.id && item.account_id == chat.account_id)
            {
                *existing = chat;
            } else {
                self.cached_conversations.push(chat);
            }
        }
    }

    fn replace_account_conversations(
        &mut self,
        account_id: &AccountId,
        list: Vec<ConversationSummary>,
        presence: Option<PresenceStatus>,
        local_hour: u8,
    ) {
        if let Some(presence) = presence {
            self.presence_by_account
                .insert(account_id.clone(), presence);
        }
        let previous: Vec<ConversationSummary> = self
            .cached_conversations
            .iter()
            .filter(|chat| &chat.account_id == account_id)
            .cloned()
            .collect();
        self.cached_conversations
            .retain(|chat| &chat.account_id != account_id);
        for chat in list {
            if !chat.kind.is_stored() {
                continue;
            }
            let prior_unread = previous
                .iter()
                .find(|item| item.id == chat.id && item.account_id == chat.account_id)
                .map(|item| item.unread_count)
                .unwrap_or(0);
            if chat.unread_count > prior_unread {
                let allowed = self.quiet_allows(chat.context, local_hour);
                let muted = self.conversation_is_muted(&chat);
                self.message_alerts.push(HubAlert {
                    badge: true,
                    sound: self.hub_notification_sound() && allowed && !muted,
                    desktop: allowed,
                });
            }
            let _ = self.store.upsert_conversation(&chat);
            self.cached_conversations.push(chat);
        }
    }

    fn append_account_conversations(
        &mut self,
        account_id: &AccountId,
        list: Vec<ConversationSummary>,
    ) {
        for chat in list {
            if &chat.account_id != account_id || !chat.kind.is_stored() {
                continue;
            }
            if self
                .cached_conversations
                .iter()
                .any(|existing| existing.id == chat.id && existing.account_id == chat.account_id)
            {
                continue;
            }
            let _ = self.store.upsert_conversation(&chat);
            self.cached_conversations.push(chat);
        }
    }

    fn replace_account_channels(&mut self, account_id: &AccountId, list: Vec<ChannelSummary>) {
        self.cached_channels
            .retain(|channel| &channel.account_id != account_id);
        for channel in list {
            let _ = self.store.upsert_channel(&channel);
            self.cached_channels.push(channel);
        }
    }

    fn chat_linked_row_disabled<T>(
        rows: &[T],
        account_id: &AccountId,
        row_account_id: impl Fn(&T) -> &AccountId,
        row_enabled: impl Fn(&T) -> bool,
    ) -> bool {
        rows.iter()
            .find(|row| row_account_id(row) == account_id)
            .is_some_and(|row| !row_enabled(row))
    }

    pub(crate) fn chat_account_disabled(&self, account_id: &AccountId) -> bool {
        Self::chat_linked_row_disabled(
            &self.config.matrix_accounts,
            account_id,
            |a| &a.account_id,
            |a| a.enabled,
        ) || Self::chat_linked_row_disabled(
            &self.config.slack_accounts,
            account_id,
            |a| &a.account_id,
            |a| a.enabled,
        ) || Self::chat_linked_row_disabled(
            &self.config.talk_accounts,
            account_id,
            |a| &a.account_id,
            |a| a.enabled,
        ) || Self::chat_linked_row_disabled(
            &self.config.plugin_accounts,
            account_id,
            |a| &a.account_id,
            |a| a.enabled,
        )
    }

    pub(crate) fn teams_client_url(&self, account_id: &AccountId) -> String {
        self.config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| match account.provider {
                ProviderKind::TeamsPersonal => "https://teams.live.com/v2/",
                _ => "https://teams.cloud.microsoft/",
            })
            .unwrap_or("https://teams.cloud.microsoft/")
            .to_string()
    }

    fn quiet_allows(&self, context: ContextKind, local_hour: u8) -> bool {
        let config = match context {
            ContextKind::Work => &self.config.work_quiet_hours,
            ContextKind::Personal => &self.config.personal_quiet_hours,
        };
        QuietHoursWindow {
            enabled: config.enabled,
            active_start_hour: config.active_start_hour,
            active_end_hour: config.active_end_hour,
        }
        .allows(local_hour)
    }
}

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

fn chat_list_preview(latest_line: &str, unlabeled_code: &str) -> String {
    let split = xbabel_core::split_message_code_blocks(latest_line);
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
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use xbabel_core::{
        AccountId, ChannelSummary, ChatLine, ChatProvider, ContextKind, ConversationKind,
        ConversationSummary, ProviderKind,
    };
    use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    use super::*;

    #[test]
    fn the_hub_passes_the_rail_icon_and_the_context_to_the_stream() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Groups);
        hub.set_chat_filter_query("fam");
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(hub.conversation_stream().filter(), "fam");
        assert_eq!(hub.conversation_stream().context(), ContextFilter::Personal);
        hub.set_section(HubSection::Channels);
        assert_eq!(hub.conversation_stream().filter(), "");
        hub.set_chat_filter_query("ops");
        hub.set_section(HubSection::Groups);
        assert_eq!(hub.conversation_stream().filter(), "fam");
        hub.set_section(HubSection::Channels);
        assert_eq!(hub.conversation_stream().filter(), "ops");
    }

    struct RecordingChat {
        account_id: AccountId,
        conversations: Vec<ConversationSummary>,
        channels: Vec<ChannelSummary>,
        sent: Rc<RefCell<Vec<(String, String)>>>,
    }

    impl ChatProvider for RecordingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> xbabel_core::SessionHealth {
            xbabel_core::SessionHealth::Connected
        }

        fn list_conversations(
            &self,
        ) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
            Ok(self.conversations.clone())
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn list_channels(&self) -> Result<Vec<ChannelSummary>, xbabel_core::ProviderError> {
            Ok(self.channels.clone())
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(
            &mut self,
            conversation_id: &str,
            text: &str,
        ) -> Result<(), xbabel_core::ProviderError> {
            self.sent
                .borrow_mut()
                .push((conversation_id.to_string(), text.to_string()));
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn the_open_channel_send_stays_on_that_channel() {
        let channel_account = AccountId("teams-org".into());
        let conversation_account = AccountId("teams-personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: channel_account.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: conversation_account.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let channel_sent = Rc::new(RefCell::new(Vec::new()));
        let conversation_sent = Rc::new(RefCell::new(Vec::new()));
        hub.attach_chat_provider(Box::new(RecordingChat {
            account_id: conversation_account.clone(),
            conversations: vec![ConversationSummary {
                id: "ops".into(),
                account_id: conversation_account.clone(),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Ops chat".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            channels: Vec::new(),
            sent: Rc::clone(&conversation_sent),
        }));
        hub.attach_chat_provider(Box::new(RecordingChat {
            account_id: channel_account.clone(),
            conversations: Vec::new(),
            channels: vec![ChannelSummary {
                id: "ops".into(),
                account_id: channel_account.clone(),
                title: "Ops".into(),
                unread_count: 0,
                latest_line: String::new(),
            }],
            sent: Rc::clone(&channel_sent),
        }));
        hub.refresh_live_inbox();
        hub.set_section(HubSection::Channels);
        hub.open_channel("ops").expect("open channel");

        hub.send_open_text("ops", "hello").expect("send");

        assert_eq!(
            channel_sent.borrow().as_slice(),
            [("ops".to_string(), "hello".to_string())]
        );
        assert!(conversation_sent.borrow().is_empty());
    }

    #[test]
    fn an_org_walk_does_not_count_a_page_on_the_hub() {
        struct WalkingChat {
            account_id: AccountId,
            walked: std::sync::atomic::AtomicBool,
        }

        impl ChatProvider for WalkingChat {
            fn account_id(&self) -> &AccountId {
                &self.account_id
            }

            fn session_health(&self) -> xbabel_core::SessionHealth {
                xbabel_core::SessionHealth::Connected
            }

            fn list_conversations(
                &self,
            ) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
                Ok(vec![ConversationSummary {
                    id: "newest".into(),
                    account_id: self.account_id.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Newest".into(),
                    unread_count: 0,
                    latest_line: String::new(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }])
            }

            fn has_conversation_list(&self) -> bool {
                true
            }

            fn syncs_older_conversation_pages(&self) -> bool {
                true
            }

            fn has_older_conversations(&self) -> bool {
                !self.walked.load(std::sync::atomic::Ordering::Acquire)
            }

            fn load_more_conversations(
                &self,
            ) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
                self.walked
                    .store(true, std::sync::atomic::Ordering::Release);
                Ok(vec![ConversationSummary {
                    id: "older".into(),
                    account_id: self.account_id.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Older".into(),
                    unread_count: 0,
                    latest_line: String::new(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }])
            }

            fn latest_messages(
                &self,
                _: &str,
            ) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
                Ok(Vec::new())
            }

            fn send_text(&mut self, _: &str, _: &str) -> Result<(), xbabel_core::ProviderError> {
                Ok(())
            }

            fn mark_read(&mut self, _: &str) -> Result<(), xbabel_core::ProviderError> {
                Ok(())
            }
        }

        let account_id = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(WalkingChat {
            account_id: account_id.clone(),
            walked: std::sync::atomic::AtomicBool::new(false),
        }));
        hub.refresh_live_inbox();
        assert_eq!(hub.listed_conversation_pages(&account_id), 1);

        hub.ask_conversation_list();

        let titles: Vec<_> = hub
            .visible_conversations()
            .iter()
            .map(|chat| chat.title.clone())
            .collect();
        assert_eq!(titles, vec!["Newest".to_string(), "Older".to_string()]);
        assert_eq!(hub.listed_conversation_pages(&account_id), 1);
    }

    #[test]
    fn hangup_and_a_remote_end_clear_the_incoming_call_a_meeting_stage_reads() {
        let (mut hung_up, account_id) = quiet_incoming_on_a_borrowed_session();
        hung_up.hangup_call(&account_id).expect("hangup");
        assert!(!hung_up.incoming_call_on_meeting_stage());

        let (mut ended, account_id) = quiet_incoming_on_a_borrowed_session();
        ended.apply_call_event(account_id, xbabel_core::CallEvent::State(CallState::Ended));
        assert!(!ended.incoming_call_on_meeting_stage());
    }

    fn quiet_incoming_on_a_borrowed_session() -> (HubController, AccountId) {
        let account_id = AccountId("work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account_id.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_call_provider(Box::new(HangupOnlyCall {
            account_id: account_id.clone(),
        }));
        hub.mark_session_borrowed(&account_id);
        hub.receive_incoming_call(&account_id, 12);
        assert!(
            hub.incoming_call_on_meeting_stage(),
            "a borrowed Session keeps the incoming Call on the MeetingStage"
        );
        (hub, account_id)
    }

    struct HangupOnlyCall {
        account_id: AccountId,
    }

    impl CallProvider for HangupOnlyCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }
        fn call_state(&self) -> Option<CallState> {
            None
        }
        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            Ok(())
        }
        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }
        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn stale_direct_presence_is_requested_again_after_a_minute() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: Some("ada-guid".into()),
                }],
            )
            .with_canned_direct_presence("ada-guid", PresenceStatus::Available),
        );
        hub.refresh_live_inbox();
        hub.set_presence_clock(1_000);
        hub.request_missing_direct_presence();
        assert!(hub.apply_background_direct_presence());
        hub.set_presence_clock(1_030);
        hub.request_missing_direct_presence();
        assert!(
            !hub.apply_background_direct_presence(),
            "thirty seconds is still fresh"
        );
        hub.set_presence_clock(1_061);
        hub.request_missing_direct_presence();
        assert!(hub.apply_background_direct_presence());
    }

    #[test]
    fn realtime_org_prefix_paints_the_bare_participant_row() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: Some("ada-guid".into()),
            }],
        ));
        hub.refresh_live_inbox();
        hub.set_context_filter(ContextFilter::Work);
        hub.apply_org_presence(
            &org,
            vec![xbabel_teams::org_realtime::OrgPresenceUpdate {
                participant_id: "8:orgid:ada-guid".into(),
                status: PresenceStatus::InCall,
            }],
        );
        let row = hub
            .chat_list_rows()
            .into_iter()
            .find(|row| row.title == "Ada")
            .expect("ada");
        assert_eq!(row.presence, Some(PresenceStatus::InCall));
    }

    #[test]
    fn loading_older_lines_prepends_them() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org,
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: AccountId("teams-org".into()),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine::plain("2", "new")],
                2000,
            )
            .with_older_page(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine::plain("1", "old")],
            ),
        );
        hub.refresh_live_inbox();
        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open");
        hub.load_older_open_lines().expect("older");
        let bodies: Vec<_> = hub
            .open_thread()
            .expect("open")
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect();
        assert_eq!(bodies, ["old", "new"]);
    }

    #[test]
    fn personal_listing_polls_every_eight_seconds() {
        assert!(!HubController::personal_listing_poll_due(0));
        assert!(!HubController::personal_listing_poll_due(7));
        assert!(HubController::personal_listing_poll_due(8));
        assert!(HubController::personal_listing_poll_due(16));
    }

    #[test]
    fn personal_unread_growth_raises_a_desktop_alert() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
        let row = |unread: u32| ConversationSummary {
            id: conversation_id.into(),
            account_id: personal.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Mia Keller".into(),
            unread_count: unread,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        let chat = TeamsPersonalLibraryChat::connected(personal.clone(), vec![row(0)]);
        hub.attach_personal_library_chat(chat.clone());
        hub.refresh_live_inbox();
        let _ = hub.take_message_alerts();
        chat.stage_background_listing(vec![row(1)]);
        hub.apply_background_inbox_refresh(12);
        assert!(
            hub.take_message_alerts().iter().any(|alert| alert.desktop),
            "a Personal unread increase raises a desktop notice"
        );
    }

    #[test]
    fn list_preview_prefixes_my_last_line() {
        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: true,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.refresh_live_inbox();
        let row = hub
            .chat_list_rows()
            .into_iter()
            .find(|row| row.title == "Ada")
            .expect("ada");
        assert_eq!(row.preview, "Du: hi");
    }

    #[test]
    fn hidden_conversation_leaves_the_list_and_pinned_sorts_first() {
        let org = AccountId("teams-org".into());
        let row = |id: &str, title: &str| ConversationSummary {
            id: id.into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![
                    row("19:zed_me@unq.gbl.spaces", "Zed"),
                    row("19:ada_me@unq.gbl.spaces", "Ada"),
                    row("19:hide_me@unq.gbl.spaces", "Hidden"),
                ],
            )
            .with_list_flags(vec![
                ("19:zed_me@unq.gbl.spaces".into(), true, false, false),
                ("19:hide_me@unq.gbl.spaces".into(), false, false, true),
            ]),
        );
        hub.refresh_live_inbox();
        let titles: Vec<_> = hub
            .visible_conversations()
            .into_iter()
            .map(|chat| chat.title.as_str())
            .collect();
        assert_eq!(titles, ["Zed", "Ada"]);
    }

    #[test]
    fn muted_conversation_growth_raises_no_sound() {
        let org = AccountId("teams-org".into());
        let row = |unread: u32| ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: unread,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let flags = vec![("19:ada_me@unq.gbl.spaces".into(), false, true, false)];
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), vec![row(0)])
                .with_list_flags(flags.clone()),
        );
        hub.refresh_live_inbox();
        let _ = hub.take_message_alerts();
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), vec![row(1)]).with_list_flags(flags),
        );
        hub.refresh_live_inbox();
        let alerts = hub.take_message_alerts();
        assert!(alerts.iter().any(|alert| alert.desktop && !alert.sound));
    }

    fn hub_with_org_call_and_chats() -> (HubController, AccountId) {
        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![
                    ConversationSummary {
                        id: "19:ada_me@unq.gbl.spaces".into(),
                        account_id: org.clone(),
                        context: ContextKind::Work,
                        kind: ConversationKind::Direct,
                        title: "Ada".into(),
                        unread_count: 0,
                        latest_line: "hi".into(),
                        latest_from_self: false,
                        presence: None,
                        direct_participant_email: None,
                        direct_participant_id: None,
                    },
                    ConversationSummary {
                        id: "19:bob_me@unq.gbl.spaces".into(),
                        account_id: org.clone(),
                        context: ContextKind::Work,
                        kind: ConversationKind::Direct,
                        title: "Bob".into(),
                        unread_count: 0,
                        latest_line: "hey".into(),
                        latest_from_self: false,
                        presence: None,
                        direct_participant_email: None,
                        direct_participant_id: None,
                    },
                ],
            )
            .with_conversation_messages(
                "19:ada_me@unq.gbl.spaces",
                vec![ChatLine::plain("1000", "hi")],
                1000,
            ),
        );
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();
        (hub, org)
    }

    #[test]
    fn rejected_send_sets_the_chat_error_and_keeps_the_line_unsent() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![ConversationSummary {
                    id: "19:ada_me@unq.gbl.spaces".into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_send_error("post failed"),
        );
        hub.refresh_live_inbox();
        hub.note_live_session(org, 9222);
        let draft = "ping an gb";
        let err = hub
            .send_conversation_text("19:ada_me@unq.gbl.spaces", draft)
            .expect_err("rejected send");
        assert_eq!(err.message, "post failed");
        assert_eq!(hub.chat_error(), Some("post failed"));
        assert!(
            hub.open_thread()
                .is_none_or(|thread| thread.lines.iter().all(|line| line.body != draft)),
            "a rejected send must leave {draft:?} out of the transcript"
        );
    }

    #[test]
    fn sending_in_active_call_conversation_succeeds_while_in_call() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        assert_eq!(hub.session_use(&org), SessionUse::InCall);

        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open in-call conversation");
        hub.send_conversation_text("19:ada_me@unq.gbl.spaces", "on my way")
            .expect("sending in active Call Conversation must succeed while InCall");

        let lines = &hub.open_thread().expect("open").lines;
        assert_eq!(lines.last().map(|l| l.body.as_str()), Some("on my way"));
    }

    #[test]
    fn sending_in_other_conversation_succeeds_while_in_call() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        assert_eq!(hub.session_use(&org), SessionUse::InCall);

        hub.send_conversation_text("19:bob_me@unq.gbl.spaces", "ping bob")
            .expect("sending in another Conversation must succeed while InCall");
    }

    #[test]
    fn incoming_live_message_event_appends_to_matching_conversation() {
        use chrono::Utc;
        use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.open_conversation("19:ada_me@unq.gbl.spaces")
            .expect("open");

        let event = MessageEvent {
            resource_type: "NewMessage".into(),
            kind: EventKind::NewMessage,
            conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
            message_id: Some("1700000002000".into()),
            received_at: Utc::now(),
        };
        let incoming = ChatLine::plain("1700000002000", "incoming ping");
        hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: org.clone(),
            event: event.clone(),
            line: Some(incoming.clone()),
        });
        hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: org,
            event,
            line: Some(incoming),
        });

        let lines = &hub.open_thread().expect("open").lines;
        assert_eq!(
            lines.len(),
            2,
            "duplicate MessageEvent id must not duplicate"
        );
        assert_eq!(lines[1].body, "incoming ping");

        let ada = hub
            .visible_conversations()
            .into_iter()
            .find(|c| c.id == "19:ada_me@unq.gbl.spaces")
            .expect("ada summary");
        assert_eq!(ada.latest_line, "incoming ping");
    }

    #[test]
    fn incoming_call_chat_message_increments_unread_when_collapsed_and_clears_on_expand() {
        use chrono::Utc;
        use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        assert!(hub.is_call_chat_open());
        assert_eq!(hub.call_chat_unread_count(), 0);

        hub.collapse_call_chat();
        assert!(!hub.is_call_chat_open());

        for (id, text) in [("m-live-1", "first"), ("m-live-2", "second")] {
            hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
                account_id: org.clone(),
                event: MessageEvent {
                    resource_type: "NewMessage".into(),
                    kind: EventKind::NewMessage,
                    conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
                    message_id: Some(id.into()),
                    received_at: Utc::now(),
                },
                line: Some(ChatLine::plain(id, text)),
            });
        }
        assert_eq!(hub.call_chat_unread_count(), 2);

        hub.expand_call_chat();
        assert!(hub.is_call_chat_open());
        assert_eq!(hub.call_chat_unread_count(), 0);
        assert_eq!(
            hub.call_chat_lines().last().map(|l| l.body.as_str()),
            Some("second")
        );
    }

    #[test]
    fn incoming_call_chat_message_does_not_increment_toggle_unread_when_expanded() {
        use chrono::Utc;
        use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};

        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        assert!(hub.is_call_chat_open());

        hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: org.clone(),
            event: MessageEvent {
                resource_type: "NewMessage".into(),
                kind: EventKind::NewMessage,
                conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
                message_id: Some("m-live-open".into()),
                received_at: Utc::now(),
            },
            line: Some(ChatLine::plain("m-live-open", "seen live")),
        });
        assert_eq!(hub.call_chat_unread_count(), 0);

        // Unrelated conversation message also does not increment the Call Chat toggle unread count.
        hub.collapse_call_chat();
        hub.apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: org,
            event: MessageEvent {
                resource_type: "NewMessage".into(),
                kind: EventKind::NewMessage,
                conversation_id: Some("19:bob_me@unq.gbl.spaces".into()),
                message_id: Some("m-bob-1".into()),
                received_at: Utc::now(),
            },
            line: Some(ChatLine::plain("m-bob-1", "other chat")),
        });
        assert_eq!(hub.call_chat_unread_count(), 0);
    }

    #[test]
    fn incoming_live_typing_event_updates_open_typing_hints() {
        use xbabel_core::TypingHint;

        let (mut hub, org) = hub_with_org_call_and_chats();
        let hint = TypingHint {
            conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
            participant_id: "ada-guid".into(),
            display_name: "Ada".into(),
        };

        hub.apply_live_teams_event(LiveTeamsEvent::OrgTyping {
            account_id: org.clone(),
            hint: hint.clone(),
            active: true,
        });
        assert_eq!(
            hub.open_typing_hints("19:ada_me@unq.gbl.spaces")
                .expect("typing hints"),
            vec![hint.clone()]
        );

        hub.apply_live_teams_event(LiveTeamsEvent::OrgTyping {
            account_id: org,
            hint,
            active: false,
        });
        assert!(
            hub.open_typing_hints("19:ada_me@unq.gbl.spaces")
                .expect("typing hints")
                .is_empty()
        );
    }

    #[test]
    fn incoming_live_presence_update_updates_participant_presence() {
        use xbabel_teams::org_realtime::OrgPresenceUpdate;

        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.apply_live_teams_event(LiveTeamsEvent::OrgPresence {
            account_id: org.clone(),
            updates: vec![OrgPresenceUpdate {
                participant_id: "ada-guid".into(),
                status: PresenceStatus::InCall,
            }],
        });

        assert_eq!(
            hub.participant_presence(&org, "ada-guid"),
            Some(PresenceStatus::InCall)
        );
    }

    #[test]
    fn return_sends_the_trimmed_draft_and_shift_return_does_not() {
        assert_eq!(
            composer_text_on_enter(false, "  hello  ").as_deref(),
            Some("hello")
        );
        assert!(composer_text_on_enter(false, "   ").is_none());
        assert!(composer_text_on_enter(true, "hello").is_none());
    }

    #[test]
    fn visible_directs_take_the_participant_status_not_the_account_offline() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.presence_by_account
            .insert(org.clone(), PresenceStatus::Offline);
        let chat = TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("ada@contoso.example".into()),
                direct_participant_id: Some("ada-guid".into()),
            }],
        )
        .with_canned_direct_presence("ada-guid", PresenceStatus::Available);
        hub.attach_org_library_chat(chat);
        hub.refresh_live_inbox();

        hub.request_missing_direct_presence();
        assert!(hub.apply_background_direct_presence());

        let row = hub
            .chat_list_rows()
            .into_iter()
            .find(|row| row.conversation_id == "19:ada_me@unq.gbl.spaces")
            .expect("ada row");
        assert_eq!(row.presence, Some(PresenceStatus::Available));
    }

    #[test]
    fn chat_row_names_away_and_available() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        let ada = ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@contoso.example".into()),
            direct_participant_id: Some("ada-guid".into()),
        };
        let ben = ConversationSummary {
            id: "19:ben_me@unq.gbl.spaces".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ben".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ben@contoso.example".into()),
            direct_participant_id: Some("ben-guid".into()),
        };
        let chat = TeamsOrgLibraryChat::connected(org, vec![ada, ben])
            .with_canned_direct_presence("ada-guid", PresenceStatus::Away)
            .with_canned_direct_presence("ben-guid", PresenceStatus::Available);
        hub.attach_org_library_chat(chat);
        hub.refresh_live_inbox();
        hub.request_missing_direct_presence();
        assert!(hub.apply_background_direct_presence());

        let rows = hub.chat_list_rows();
        let ada = rows
            .iter()
            .find(|row| row.conversation_id == "19:ada_me@unq.gbl.spaces")
            .expect("ada row");
        let ben = rows
            .iter()
            .find(|row| row.conversation_id == "19:ben_me@unq.gbl.spaces")
            .expect("ben row");
        assert_eq!(ada.presence_label, Some("Abwesend"));
        assert_eq!(ben.presence_label, Some("Verfügbar"));
    }

    #[test]
    fn open_teams_direct_header_names_the_peer_mail_and_status() {
        use xbabel_teams::org_realtime::OrgPresenceUpdate;

        let (mut hub, org) = hub_with_org_call_and_chats();
        for chat in &mut hub.cached_conversations {
            if chat.id == "19:ada_me@unq.gbl.spaces" {
                chat.direct_participant_id = Some("ada-guid".into());
                chat.direct_participant_email = Some("joe@example.net".into());
            }
        }
        hub.apply_live_teams_event(LiveTeamsEvent::OrgPresence {
            account_id: org,
            updates: vec![OrgPresenceUpdate {
                participant_id: "ada-guid".into(),
                status: PresenceStatus::InCall,
            }],
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:ada_me@unq.gbl.spaces".into(),
            lines: Vec::new(),
        });

        let peer = hub.open_chat_peer().expect("open direct peer");
        assert_eq!(peer.email.as_deref(), Some("joe@example.net"));
        assert_eq!(peer.presence, Some(PresenceStatus::InCall));
    }

    #[test]
    fn chat_row_and_inspector_show_presence_for_the_participant_id() {
        use xbabel_teams::org_realtime::OrgPresenceUpdate;

        let (mut hub, org) = hub_with_org_call_and_chats();
        for chat in &mut hub.cached_conversations {
            if chat.id == "19:ada_me@unq.gbl.spaces" {
                chat.direct_participant_id = Some("ada-guid".into());
                chat.direct_participant_email = None;
            }
        }
        hub.apply_live_teams_event(LiveTeamsEvent::OrgPresence {
            account_id: org,
            updates: vec![OrgPresenceUpdate {
                participant_id: "ada-guid".into(),
                status: PresenceStatus::InCall,
            }],
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:ada_me@unq.gbl.spaces".into(),
            lines: Vec::new(),
        });

        let row = hub
            .chat_list_rows()
            .into_iter()
            .find(|row| row.conversation_id == "19:ada_me@unq.gbl.spaces")
            .expect("ada row");
        assert_eq!(row.presence, Some(PresenceStatus::InCall));
        let inspector = hub
            .open_context_inspector(1_700_000_000)
            .expect("inspector");
        assert_eq!(inspector.presence, Some(PresenceStatus::InCall));
    }

    #[test]
    fn tokio_live_teams_bridge_forwards_org_realtime_events_to_hub_controller() {
        use serde_json::{Value, json};
        use std::sync::Arc;
        use std::time::Duration;
        use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
        use xbabel_teams::org_realtime::org_chat_realtime_config;
        use xbabel_teams::session::TeamsSessionManager;
        use xbabel_teams::teams_engine::chatsvc::RealtimeConfig;
        use xbabel_teams::teams_engine::session::{
            App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, TabChannel, TabEvent,
            Transport,
        };

        struct RealtimeHubFakeTransport;

        impl Transport for RealtimeHubFakeTransport {
            fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }

            fn open(
                &self,
                _app: App,
                with_events: bool,
            ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
                Box::pin(async move {
                    let mut channel = TabChannel::new(with_events);
                    let sink = channel.event_sink.clone();
                    tokio::spawn(async move {
                        while let Some(cmd) = channel.commands.recv().await {
                            let answer = match cmd.method.as_str() {
                                "Runtime.evaluate" => {
                                    let expr = cmd
                                        .params
                                        .get("expression")
                                        .and_then(Value::as_str)
                                        .unwrap_or("");
                                    if expr.contains("__xbabelChatTrouter") {
                                        json!({"result": {"type": "string", "value": "ready"}})
                                    } else {
                                        json!({
                                            "result": {
                                                "type": "object",
                                                "value": {
                                                    "results": [{
                                                        "status": 200,
                                                        "body": {
                                                            "id": "m-rt-1",
                                                            "content": "live from bridge",
                                                            "messagetype": "RichText/Html"
                                                        }
                                                    }]
                                                }
                                            }
                                        })
                                    }
                                }
                                "Page.addScriptToEvaluateOnNewDocument" => {
                                    json!({"identifier": "1"})
                                }
                                "Runtime.addBinding" => {
                                    if let (Some(name), Some(sink)) =
                                        (cmd.params.get("name").and_then(Value::as_str), &sink)
                                    {
                                        let payloads = [
                                            json!({
                                                "channel": "event",
                                                "resourceType": "NewMessage",
                                                "eventKind": "new_message",
                                                "conversationId": "19:ada_me@unq.gbl.spaces",
                                                "messageId": "m-rt-1",
                                                "receivedAt": 1700000005000i64
                                            }),
                                            json!({
                                                "channel": "event",
                                                "resourceType": "NewMessage",
                                                "eventKind": "typing",
                                                "conversationId": "19:ada_me@unq.gbl.spaces",
                                                "messageId": null,
                                                "receivedAt": 1700000005100i64,
                                                "typing": "start",
                                                "senderId": "ada-guid",
                                                "senderName": "Ada"
                                            }),
                                            json!({
                                                "channel": "presence",
                                                "entries": [{
                                                    "mri": "8:orgid:ada-guid",
                                                    "availability": "Busy",
                                                    "activity": "InACall"
                                                }]
                                            }),
                                        ];
                                        for payload in payloads {
                                            let _ = sink.send(TabEvent {
                                                method: "Runtime.bindingCalled".into(),
                                                params: json!({
                                                    "name": name,
                                                    "payload": payload.to_string(),
                                                }),
                                            });
                                        }
                                    }
                                    json!({})
                                }
                                _ => json!({}),
                            };
                            cmd.respond(Ok(answer));
                        }
                    });
                    Ok(Some((channel.control, channel.events)))
                })
            }

            fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
                Box::pin(async { Ok(()) })
            }

            fn diagnose(&self) -> BoxFuture<'_, SessionResult<Diagnosis>> {
                Box::pin(async { Ok(Diagnosis::default()) })
            }
        }

        let (mut hub, org) = hub_with_org_call_and_chats();
        let dir = tempfile::tempdir().expect("tempdir");
        let runtime_mgr = TeamsSessionManager::with_runtime(
            dir.path().to_path_buf(),
            Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default())),
            Box::new(RecordingProcessSpawner::with_binary("chromium-test")),
            Duration::from_secs(5),
        );
        hub.attach_teams_runtime(runtime_mgr);

        let rt = Arc::new(
            tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("tokio"),
        );
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let bridge = session_lifecycle::TokioLiveTeamsBridge::with_connector(
            rt.handle().clone(),
            tx,
            Arc::new(|spec, _port| {
                Box::pin(async move {
                    let t: Arc<dyn Transport> = Arc::new(RealtimeHubFakeTransport);
                    xbabel_teams::library_sessions::TeamsLibrarySession::connect_org_with_transports(
                        spec.account_id,
                        Arc::clone(&t),
                        t,
                    )
                    .await
                })
            }),
        )
        .with_realtime_config(RealtimeConfig {
            ensure_interval: Duration::from_secs(3600),
            native: false,
            discover_host: false,
            ..org_chat_realtime_config()
        });
        hub.attach_live_teams_bridge(Box::new(bridge), rx);

        hub.open_hub(session_lifecycle::HubOpenMode::Interactive);
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        hub.collapse_call_chat();

        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            hub.pump_live_teams_events();
            if hub.participant_presence(&org, "ada-guid") == Some(PresenceStatus::InCall)
                && hub.call_chat_unread_count() >= 1
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }

        assert_eq!(
            hub.participant_presence(&org, "ada-guid"),
            Some(PresenceStatus::InCall)
        );
        assert_eq!(hub.call_chat_unread_count(), 1);
        assert_eq!(
            hub.call_chat_lines().last().map(|l| l.body.as_str()),
            Some("live from bridge")
        );
        assert_eq!(
            hub.open_typing_hints("19:ada_me@unq.gbl.spaces")
                .expect("hints")
                .len(),
            1
        );
    }

    fn hub_with_org_and_personal_directory() -> (HubController, AccountId, AccountId) {
        use xbabel_core::DirectoryPerson;
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        use xbabel_teams::personal_chat::{TeamsPersonalLibraryCall, TeamsPersonalLibraryChat};

        let org = AccountId("teams-org".into());
        let personal = AccountId("teams-personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: org.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.note_live_session(org.clone(), 9222);
        hub.note_live_session(personal.clone(), 9223);
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
                .with_my_user_id("me-org")
                .with_directory_hits(vec![DirectoryPerson {
                    id: "ada-org".into(),
                    account_id: org.clone(),
                    display_name: "Ada Lovelace".into(),
                    email: Some("ada@contoso.example".into()),
                }]),
        );
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(personal.clone(), Vec::new())
                .with_my_user_id("me-personal")
                .with_directory_hits(vec![DirectoryPerson {
                    id: "mia-personal".into(),
                    account_id: personal.clone(),
                    display_name: "Mia Keller".into(),
                    email: Some("mia@example.test".into()),
                }]),
        );
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::new(personal.clone()));
        (hub, org, personal)
    }

    #[test]
    fn org_direct_from_the_list_dials_the_participant_not_an_empty_roster() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState, ConversationKind, ConversationSummary};

        let (mut hub, org, _personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me_ada@unq.gbl.spaces";
        let participant_id = "8:orgid:ada-guid";
        hub.cached_conversations = vec![ConversationSummary {
            id: conversation_id.into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@contoso.example".into()),
            direct_participant_id: Some(participant_id.into()),
        }];
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_call_provider(Box::new(RecordingDial {
            account_id: org,
            log: Rc::clone(&log),
            state: None,
        }));

        hub.place_call_with_media(conversation_id, CallStartMedia::Audio)
            .expect("Anrufen from the open 1:1");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );
        assert_eq!(log.borrow().as_slice(), [participant_id.to_string()]);
    }

    #[test]
    fn personal_direct_anrufen_shows_dialing_and_posts_the_live_callee() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallState, ConversationKind, ConversationSummary};
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct RecordingPage {
            calls: Rc<RefCell<Vec<String>>>,
        }
        impl PersonalPageExchange for RecordingPage {
            fn exchange(
                &mut self,
                method: &str,
                url: &str,
                body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                self.calls
                    .borrow_mut()
                    .push(format!("{method} {url} {body}"));
                if url == "https://edge.skype.com/trap/tokens" {
                    return Ok(serde_json::json!({
                        "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                    }));
                }
                Ok(serde_json::json!({}))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me-personal_ada@unq.gbl.spaces";
        hub.cached_conversations = vec![ConversationSummary {
            id: conversation_id.into(),
            account_id: personal.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: Some("8:live:ada".into()),
        }];
        let calls = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal,
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(RecordingPage {
                calls: Rc::clone(&calls),
            })))),
        ));

        hub.place_call(conversation_id)
            .expect("Anrufen on the Personal 1:1");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );
        let posted = calls.borrow().join("\n");
        assert!(
            posted.contains("POST https://api.flightproxy.skype.com/api/v2/cpconv")
                && posted.contains("8:live:ada"),
            "Hub Anrufen posts the live callee, got {posted}"
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn personal_incoming_progress_shows_the_hub_banner() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct QuietPage;
        impl PersonalPageExchange for QuietPage {
            fn exchange(
                &mut self,
                _method: &str,
                _url: &str,
                _body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                Ok(serde_json::json!({}))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let mut call = TeamsPersonalLibraryCall::with_transport(
            personal,
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(QuietPage)))),
        );
        call.ingest_incoming_progress(&serde_json::json!({
            "participants": {
                "from": { "id": "8:live:ada", "displayName": "Ada" }
            }
        }))
        .expect("progress rings");
        hub.attach_personal_library_call(call);
        hub.poll_calls(9);
        let banner = hub
            .incoming_call_banner()
            .expect("incoming progress uses the Hub banner");
        assert_eq!(banner.caller_name, "Ada");
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn personal_page_progress_shows_the_hub_banner() {
        use std::cell::Cell;
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct ProgressPage {
            given: Cell<bool>,
        }
        impl PersonalPageExchange for ProgressPage {
            fn exchange(
                &mut self,
                _method: &str,
                _url: &str,
                _body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                Ok(serde_json::json!({}))
            }

            fn last_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
                if self.given.get() {
                    return Ok(None);
                }
                self.given.set(true);
                Ok(Some(serde_json::json!({
                    "participants": {
                        "from": { "id": "8:live:ada", "displayName": "Ada" }
                    },
                    "turnPassword": "TURN-PASSWORD-FAKE"
                })))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal,
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(ProgressPage {
                given: Cell::new(false),
            })))),
        ));

        hub.poll_calls(9);
        let banner = hub
            .incoming_call_banner()
            .expect("a page progress frame uses the Hub banner");
        assert_eq!(banner.caller_name, "Ada");
        assert!(
            !banner.title.contains("TURN-PASSWORD-FAKE"),
            "the banner must not show the TURN password, got {}",
            banner.title
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn personal_group_anrufen_does_not_start_a_1to1() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        struct RecordingPage {
            calls: Rc<RefCell<Vec<String>>>,
        }
        impl PersonalPageExchange for RecordingPage {
            fn exchange(
                &mut self,
                method: &str,
                url: &str,
                body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                self.calls
                    .borrow_mut()
                    .push(format!("{method} {url} {body}"));
                Ok(serde_json::json!({}))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:personal-group@thread.v2";
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![ConversationSummary {
                    id: conversation_id.into(),
                    account_id: personal.clone(),
                    context: ContextKind::Personal,
                    kind: ConversationKind::Group,
                    title: "Familie".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: Some("8:live:ada".into()),
                }],
            )
            .with_my_user_id("me-personal"),
        );
        let calls = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal,
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(RecordingPage {
                calls: Rc::clone(&calls),
            })))),
        ));
        hub.refresh_live_inbox();

        let placed = hub.place_call(conversation_id);
        assert!(placed.is_err(), "a Personal group must not start a 1:1");
        assert!(hub.call_banner().is_none());
        assert!(
            !calls.borrow().iter().any(|line| line.contains("cpconv")),
            "a Personal group must not post a 1:1 invitation, got {:?}",
            calls.borrow()
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn personal_1to1_leaves_the_org_call_up() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct TurnPage;
        impl PersonalPageExchange for TurnPage {
            fn exchange(
                &mut self,
                _method: &str,
                url: &str,
                _body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                if url == "https://edge.skype.com/trap/tokens" {
                    return Ok(serde_json::json!({
                        "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                    }));
                }
                Ok(serde_json::json!({}))
            }
        }

        let (mut hub, org, personal) = hub_with_org_and_personal_directory();
        let org_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&org_log)),
        ));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(TurnPage)))),
        ));

        let org_rows = hub
            .search_directory_in_context("Ada")
            .expect("Org DirectoryPerson");
        hub.call_directory_person(&org_rows[0].directory_person, CallStartMedia::Audio)
            .expect("Org Call connects");
        assert_eq!(hub.session_use(&org), SessionUse::InCall);

        let personal_rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal DirectoryPerson");
        let mia = personal_rows
            .iter()
            .find(|row| row.directory_person.id == "mia-personal")
            .expect("Mia is the Personal DirectoryPerson")
            .directory_person
            .clone();
        hub.call_directory_person(&mia, CallStartMedia::Audio)
            .expect("Personal 1:1 dials beside the Org Call");

        assert_eq!(hub.session_use(&org), SessionUse::InCall);
        assert!(
            !org_log.borrow().iter().any(|entry| entry == "hangup"),
            "the Org Call on the other Account stays up, log={:?}",
            org_log.borrow()
        );
        assert_eq!(
            hub.call_banner()
                .map(|banner| (banner.account_id.0.as_str(), banner.state)),
            Some(("teams-personal", CallState::Dialing))
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn answering_personal_page_progress_connects_on_the_call_surface() {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;
        use xbabel_core::CallState;
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct ProgressPage {
            calls: Rc<RefCell<Vec<String>>>,
            given: Cell<bool>,
        }
        impl PersonalPageExchange for ProgressPage {
            fn exchange(
                &mut self,
                method: &str,
                url: &str,
                body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                self.calls
                    .borrow_mut()
                    .push(format!("{method} {url} {body}"));
                if url == "https://edge.skype.com/trap/tokens" {
                    return Ok(serde_json::json!({
                        "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                    }));
                }
                Ok(serde_json::json!({}))
            }

            fn last_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
                if self.given.get() {
                    return Ok(None);
                }
                self.given.set(true);
                Ok(Some(serde_json::json!({
                    "participants": {
                        "from": { "id": "8:live:ada", "displayName": "Ada" }
                    },
                    "groupChat": { "threadId": "19:me-personal_ada@unq.gbl.spaces" },
                    "turnPassword": "TURN-PASSWORD-FAKE"
                })))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let calls = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(ProgressPage {
                calls: Rc::clone(&calls),
                given: Cell::new(false),
            })))),
        ));
        hub.poll_calls(9);
        assert_eq!(
            hub.incoming_call_banner().map(|banner| banner.caller_name),
            Some("Ada".to_string())
        );

        hub.answer_call(&personal)
            .expect("Annehmen connects the Personal Call");

        assert!(hub.incoming_call_banner().is_none());
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        let posted = calls.borrow().join("\n");
        assert!(
            posted.contains("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/19%3Ame-personal_ada%40unq.gbl.spaces/updateEndpointMetadata"),
            "Annehmen posts the Personal metadata path, got {posted}"
        );
        assert!(
            !posted.contains("epconv") && !posted.contains("TURN-PASSWORD-FAKE"),
            "Annehmen stays off the Org route and out of the TURN password, got {posted}"
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn rejecting_personal_page_progress_stops_the_ring() {
        use std::cell::{Cell, RefCell};
        use std::rc::Rc;
        use xbabel_core::CallState;
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct ProgressPage {
            calls: Rc<RefCell<Vec<String>>>,
            given: Cell<bool>,
        }
        impl PersonalPageExchange for ProgressPage {
            fn exchange(
                &mut self,
                method: &str,
                url: &str,
                body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                self.calls
                    .borrow_mut()
                    .push(format!("{method} {url} {body}"));
                Ok(serde_json::json!({}))
            }

            fn last_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
                if self.given.get() {
                    return Ok(None);
                }
                self.given.set(true);
                Ok(Some(serde_json::json!({
                    "participants": {
                        "from": { "id": "8:live:ada", "displayName": "Ada" }
                    },
                    "groupChat": { "threadId": "19:me-personal_ada@unq.gbl.spaces" }
                })))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let calls = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(ProgressPage {
                calls: Rc::clone(&calls),
                given: Cell::new(false),
            })))),
        ));
        hub.poll_calls(9);

        hub.reject_call(&personal)
            .expect("Ablehnen stops the Personal ring");

        assert!(hub.incoming_call_banner().is_none());
        assert_ne!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        let posted = calls.borrow().join("\n");
        assert!(
            posted.contains("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/19%3Ame-personal_ada%40unq.gbl.spaces/leave"),
            "Ablehnen posts Personal leave, got {posted}"
        );
        assert!(
            !posted.contains("epconv"),
            "Ablehnen must not use the Org route, got {posted}"
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn hanging_up_a_personal_1to1_clears_the_call_surface() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallState, ConversationKind, ConversationSummary};
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct RecordingPage {
            calls: Rc<RefCell<Vec<String>>>,
        }
        impl PersonalPageExchange for RecordingPage {
            fn exchange(
                &mut self,
                method: &str,
                url: &str,
                body: &serde_json::Value,
            ) -> Result<serde_json::Value, ProviderError> {
                self.calls
                    .borrow_mut()
                    .push(format!("{method} {url} {body}"));
                if url == "https://edge.skype.com/trap/tokens" {
                    return Ok(serde_json::json!({
                        "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                    }));
                }
                Ok(serde_json::json!({}))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me-personal_ada@unq.gbl.spaces";
        hub.cached_conversations = vec![ConversationSummary {
            id: conversation_id.into(),
            account_id: personal.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: Some("8:live:ada".into()),
        }];
        let calls = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(RecordingPage {
                calls: Rc::clone(&calls),
            })))),
        ));
        hub.place_call(conversation_id)
            .expect("Anrufen on the Personal 1:1");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );

        hub.hangup_call(&personal)
            .expect("Auflegen leaves the Personal Call");

        assert!(hub.call_banner().is_none());
        let posted = calls.borrow().join("\n");
        assert!(
            posted.contains("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/19%3Ame-personal_ada%40unq.gbl.spaces/leave"),
            "Auflegen posts Personal leave, got {posted}"
        );
        assert!(
            !posted.contains("epconv"),
            "Auflegen must not use the Org route, got {posted}"
        );
        assert!(hub.active_stage().is_none());
    }

    use xbabel_core::{CallCommand, CallStartMedia, CallState, CallTarget};

    struct RecordingDial {
        account_id: AccountId,
        log: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        state: Option<CallState>,
    }

    impl CallProvider for RecordingDial {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn call_state(&self) -> Option<CallState> {
            self.state
        }

        fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
            self.log.borrow_mut().push("place-without-callee".into());
            self.state = Some(CallState::Dialing);
            Ok(())
        }

        fn place_call_with_media(
            &mut self,
            conversation_id: &str,
            media: CallStartMedia,
        ) -> Result<(), ProviderError> {
            let _ = media;
            self.place_call(conversation_id)
        }

        fn dispatch_call_command(&mut self, command: CallCommand) -> Result<(), ProviderError> {
            if let CallCommand::Dial {
                target: CallTarget::People { callees, .. },
                ..
            } = command
            {
                self.log
                    .borrow_mut()
                    .extend(callees.into_iter().map(|callee| callee.id));
                self.state = Some(CallState::Dialing);
                return Ok(());
            }
            Err(ProviderError::unsupported("dispatch_call_command"))
        }

        fn answer(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn reject(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn hangup(&mut self) -> Result<(), ProviderError> {
            Ok(())
        }

        fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    #[test]
    fn directory_dropdown_searches_across_org_and_personal_filtered_by_context() {
        let (mut hub, _org, _personal) = hub_with_org_and_personal_directory();
        assert!(!hub.directory_dropdown_open());

        let all_rows = hub
            .search_directory_in_context("a")
            .expect("All context should search Org and Personal");
        assert!(hub.directory_dropdown_open());
        assert_eq!(all_rows.len(), 2);

        hub.set_context_filter(ContextFilter::Work);
        let work_rows = hub.visible_directory_dropdown_rows();
        assert_eq!(work_rows.len(), 1);
        assert_eq!(work_rows[0].directory_person.id, "ada-org");
        assert_eq!(work_rows[0].context, ContextKind::Work);

        hub.set_context_filter(ContextFilter::Personal);
        let personal_rows = hub.visible_directory_dropdown_rows();
        assert_eq!(personal_rows.len(), 1);
        assert_eq!(personal_rows[0].directory_person.id, "mia-personal");
        assert_eq!(personal_rows[0].context, ContextKind::Personal);

        hub.close_directory_dropdown();
        assert!(!hub.directory_dropdown_open());
    }

    #[derive(Clone)]
    struct LiveOrgDirectoryFakeTransport {
        answers: std::sync::Arc<std::sync::Mutex<std::collections::VecDeque<serde_json::Value>>>,
        urls: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    }

    impl xbabel_teams::teams_engine::chatsvc::messages::MessageTransport
        for LiveOrgDirectoryFakeTransport
    {
        async fn send(
            &self,
            request: xbabel_teams::teams_engine::session::Request,
        ) -> xbabel_teams::teams_engine::chatsvc::Result<
            xbabel_teams::teams_engine::session::ApiResponse,
        > {
            self.urls.lock().unwrap().push(request.url);
            let body = self
                .answers
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or(serde_json::Value::Null);
            Ok(xbabel_teams::teams_engine::session::ApiResponse {
                status: 200,
                body,
                retry_after: None,
            })
        }
    }

    impl xbabel_teams::teams_engine::chatsvc::pins::CsaTransport for LiveOrgDirectoryFakeTransport {
        async fn send(
            &self,
            request: xbabel_teams::teams_engine::session::Request,
        ) -> xbabel_teams::teams_engine::chatsvc::Result<
            xbabel_teams::teams_engine::session::ApiResponse,
        > {
            xbabel_teams::teams_engine::chatsvc::messages::MessageTransport::send(self, request)
                .await
        }
    }

    #[test]
    fn directory_dropdown_open_chat_resolves_live_org_conversation_and_closes_dropdown() {
        use std::sync::{Arc, Mutex};
        use xbabel_core::{AddressBookEntry, PersonId};
        use xbabel_teams::org_chat::{OrgChatsvcDirectoryTransport, TeamsOrgLibraryChat};
        use xbabel_teams::teams_engine::chatsvc::SearchIdentity;

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let transport = LiveOrgDirectoryFakeTransport {
            answers: Arc::new(Mutex::new(
                vec![
                    serde_json::json!({
                        "Groups": [{
                            "Type": "People",
                            "Suggestions": [{
                                "DisplayName": "Grace Hopper",
                                "EmailAddresses": ["grace@contoso.example"],
                                "MRI": "8:orgid:grace-id",
                                "ExternalDirectoryObjectId": "grace-id",
                                "PeopleType": "Person"
                            }]
                        }]
                    }),
                    serde_json::json!({
                        "location": "https://emea.ng.msg.teams.microsoft.com/v1/threads/19%3Acanonical-live-open%40unq.gbl.spaces"
                    }),
                ]
                .into(),
            )),
            urls: Arc::new(Mutex::new(Vec::new())),
        };
        let urls = Arc::clone(&transport.urls);

        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.person_mail_index_mut()
            .ingest_address_book(vec![AddressBookEntry {
                source_id: "carddav-1".into(),
                display_name: "Grace Hopper".into(),
                emails: vec!["grace@contoso.example".into()],
                phones: Vec::new(),
                context: ContextKind::Work,
            }]);
        let sources_before = hub.config.address_book_sources.len();
        hub.note_live_session(org.clone(), 9222);
        let live = OrgChatsvcDirectoryTransport::new(
            transport,
            SearchIdentity {
                user_id: "me-aad".into(),
                tenant_id: "tenant".into(),
            },
            "me-aad",
            "emea",
        );
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
                .with_live_directory(runtime.handle().clone(), Arc::new(live)),
        );
        hub.set_section(HubSection::Calls);

        let rows = hub
            .search_directory_in_context("Grace")
            .expect("live Org dropdown search");
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].linked_person_id,
            Some(PersonId("person:grace@contoso.example".into()))
        );
        assert_eq!(hub.config.address_book_sources.len(), sources_before);

        let (conversation, _participant) = hub
            .open_directory_person_from_dropdown(&rows[0].directory_person)
            .expect("open from dropdown must create canonical 1:1 Conversation");
        assert_eq!(conversation.id, "19:canonical-live-open@unq.gbl.spaces");
        assert_eq!(
            hub.open_thread().map(|t| t.conversation_id.as_str()),
            Some("19:canonical-live-open@unq.gbl.spaces")
        );
        assert!(!hub.directory_dropdown_open());
        assert_eq!(hub.section(), HubSection::Chats);
        assert!(
            urls.lock()
                .unwrap()
                .iter()
                .any(|u| u.ends_with("/v1/threads")),
            "expected ThreadMembers::create_one_to_one call"
        );
    }

    #[test]
    fn directory_dropdown_org_anrufen_resolves_live_conversation_before_dialing() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use std::sync::{Arc, Mutex};
        use xbabel_core::CallStartMedia;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::org_chat::{OrgChatsvcDirectoryTransport, TeamsOrgLibraryChat};
        use xbabel_teams::teams_engine::chatsvc::SearchIdentity;

        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let transport = LiveOrgDirectoryFakeTransport {
            answers: Arc::new(Mutex::new(
                vec![
                    serde_json::json!({
                        "Groups": [{
                            "Type": "People",
                            "Suggestions": [{
                                "DisplayName": "Grace Hopper",
                                "EmailAddresses": ["grace@contoso.example"],
                                "MRI": "8:orgid:grace-id",
                                "ExternalDirectoryObjectId": "grace-id",
                                "PeopleType": "Person"
                            }]
                        }]
                    }),
                    serde_json::json!({
                        "location": "https://emea.ng.msg.teams.microsoft.com/v1/threads/19%3Acanonical-call-id%40unq.gbl.spaces"
                    }),
                ]
                .into(),
            )),
            urls: Arc::new(Mutex::new(Vec::new())),
        };

        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.note_live_session(org.clone(), 9222);
        let live = OrgChatsvcDirectoryTransport::new(
            transport,
            SearchIdentity {
                user_id: "me-aad".into(),
                tenant_id: "tenant".into(),
            },
            "me-aad",
            "emea",
        );
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), Vec::new())
                .with_live_directory(runtime.handle().clone(), Arc::new(live)),
        );
        let call_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&call_log)),
        ));

        let rows = hub
            .search_directory_in_context("Grace")
            .expect("live Org dropdown search");
        assert!(hub.directory_dropdown_open());
        let actions = rows[0].call_actions.expect("Org row exposes call actions");
        assert!(actions.can_dial);
        assert!(!actions.wave2_unavailable);

        hub.call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
            .expect("Org Anrufen resolves canonical 1:1 Conversation and dials");

        assert_eq!(
            hub.active_call_conversation_id(),
            Some("19:canonical-call-id@unq.gbl.spaces")
        );
        assert_eq!(
            call_log.borrow().first().map(String::as_str),
            Some("place:19:canonical-call-id@unq.gbl.spaces")
        );
        assert!(!hub.directory_dropdown_open());
    }

    #[test]
    fn directory_dropdown_personal_anrufen_surfaces_wave2_notice_without_crashing() {
        use xbabel_core::CallStartMedia;

        let (mut hub, _org, _personal) = hub_with_org_and_personal_directory();
        hub.set_context_filter(ContextFilter::Personal);

        let rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal directory search");
        assert_eq!(rows.len(), 1);
        let actions = rows[0]
            .call_actions
            .expect("Personal row must expose parity Anrufen/Video layout");
        assert!(!actions.can_dial);
        assert!(actions.wave2_unavailable);
        assert_eq!(actions.audio_label, "Anrufen");
        assert_eq!(actions.video_label, "Video");

        let person = rows[0].directory_person.clone();
        let err = hub
            .call_directory_person(&person, CallStartMedia::Audio)
            .expect_err("Personal Anrufen must report Wave-2 unavailable without dialing");
        assert!(
            err.message.contains("Welle 2") && err.message.contains("Mia Keller"),
            "German Wave-2 message expected, got {}",
            err.message
        );
        assert_eq!(hub.chat_error(), Some(err.message.as_str()));
        assert!(hub.active_call_account().is_none());
        assert!(hub.active_stage().is_none());

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("switch to English");
        let en_err = hub
            .call_directory_person(&person, CallStartMedia::Video)
            .expect_err("Personal Video must report Wave-2 unavailable in English");
        let shown = hub.settings_shown_message(&en_err.message);
        assert!(
            shown.contains("Wave 2") && shown.contains("Mia Keller"),
            "English shell Wave-2 message expected, got {shown}"
        );
        assert!(hub.active_call_account().is_none());
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn personal_anrufen_keeps_wave2_notice_until_live_commands_succeed() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::CallStartMedia;
        use xbabel_teams::personal_call::{LivePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        hub.set_context_filter(ContextFilter::Personal);
        let rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal directory search");
        let blocked = rows[0]
            .call_actions
            .expect("Anrufen without live signalling");
        assert!(blocked.wave2_unavailable);
        assert!(hub.active_stage().is_none());

        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal,
            LivePersonalCallTransport::recording(Rc::clone(&log)),
        ));
        let rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal directory search after a URL-only transport");
        let actions = rows[0]
            .call_actions
            .expect("Anrufen stays visible while live commands cannot succeed");
        assert!(
            actions.wave2_unavailable,
            "Wave-2 notice stays until place, answer, reject, hang up, and mute succeed"
        );
        assert!(!actions.can_dial);
        let err = hub
            .call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
            .expect_err("URL logging is not a Personal place");
        assert!(
            err.message.contains("Welle 2"),
            "Wave-2 notice expected, got {}",
            err.message
        );
        assert!(hub.call_banner().is_none());
        assert!(hub.active_stage().is_none());
        assert!(
            log.borrow().is_empty(),
            "a URL log must not stand in for signalling, got {:?}",
            log.borrow()
        );
    }

    #[test]
    fn directory_dropdown_personal_anrufen_places_audio_call_dialing_then_connected() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let log = Rc::new(RefCell::new(Vec::new()));
        let transport = FakePersonalCallTransport::recording(Rc::clone(&log));
        let remote_answered = transport.remote_answered();
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            transport,
        ));
        hub.set_context_filter(ContextFilter::Personal);

        let rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal directory search");
        assert_eq!(rows.len(), 1);
        let actions = rows[0].call_actions.expect("Personal row exposes Anrufen");
        assert!(actions.can_dial);
        assert!(!actions.wave2_unavailable);

        hub.call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
            .expect("Personal Anrufen places an audio Call");

        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );
        assert!(hub.active_stage().is_none());
        assert_eq!(
            log.borrow().as_slice(),
            ["place:19:me-personal_mia-personal@unq.gbl.spaces".to_string()]
        );

        remote_answered.set(true);
        hub.follow_call_state();
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert!(hub.active_stage().is_none());
        assert!(!hub.active_call_camera());
    }

    #[test]
    fn directory_dropdown_personal_video_starts_call_with_camera_on() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let log = Rc::new(RefCell::new(Vec::new()));
        let transport = FakePersonalCallTransport::recording(Rc::clone(&log));
        let remote_answered = transport.remote_answered();
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            transport,
        ));
        hub.set_context_filter(ContextFilter::Personal);

        let rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal directory search");
        let person = rows[0].directory_person.clone();
        hub.call_directory_person(&person, CallStartMedia::Video)
            .expect("Personal Video places a Call with the camera on");

        assert!(hub.active_call_camera());
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );
        assert!(hub.active_stage().is_none());
        assert_eq!(
            log.borrow().as_slice(),
            ["video:19:me-personal_mia-personal@unq.gbl.spaces".to_string()]
        );

        remote_answered.set(true);
        hub.follow_call_state();
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert!(hub.active_call_camera());
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn personal_anrufen_drops_wave2_notice_when_page_commands_succeed() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState};
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct OkPage;
        impl PersonalPageExchange for OkPage {
            fn exchange(
                &mut self,
                _method: &str,
                url: &str,
                _body: &serde_json::Value,
            ) -> Result<serde_json::Value, xbabel_core::ProviderError> {
                if url == "https://edge.skype.com/trap/tokens" {
                    return Ok(serde_json::json!({
                        "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                    }));
                }
                Ok(serde_json::json!({}))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        hub.set_context_filter(ContextFilter::Personal);
        let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
            Rc::new(RefCell::new(Box::new(OkPage)));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal,
            LivePersonalCallTransport::on_page(page),
        ));
        let rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal directory search");
        let actions = rows[0].call_actions.expect("Anrufen");
        assert!(actions.can_dial);
        assert!(!actions.wave2_unavailable);
        hub.call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
            .expect("Anrufen places the Personal Call");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );
        assert!(hub.active_stage().is_none());
        assert!(hub.chat_error().is_none());
    }

    #[test]
    fn personal_dead_signalling_shows_the_provider_error_without_dialing() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::CallStartMedia;
        use xbabel_teams::personal_call::{
            LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
        };

        struct DeadPage;
        impl PersonalPageExchange for DeadPage {
            fn exchange(
                &mut self,
                _method: &str,
                _url: &str,
                _body: &serde_json::Value,
            ) -> Result<serde_json::Value, xbabel_core::ProviderError> {
                Err(xbabel_core::ProviderError::new("flightproxy unreachable"))
            }
        }

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        hub.set_context_filter(ContextFilter::Personal);
        let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
            Rc::new(RefCell::new(Box::new(DeadPage)));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal,
            LivePersonalCallTransport::on_page(page),
        ));
        let rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal directory search");
        let err = hub
            .call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
            .expect_err("a dead route is not Dialing");
        assert!(
            err.message.contains("flightproxy unreachable"),
            "Hub must show the provider error, got {}",
            err.message
        );
        assert!(hub.call_banner().is_none());
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn personal_direct_conversation_header_offers_anrufen_and_video_and_starts_call() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState, ConversationKind, ConversationSummary};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![ConversationSummary {
                    id: conversation_id.into(),
                    account_id: personal.clone(),
                    context: ContextKind::Personal,
                    kind: ConversationKind::Direct,
                    title: "Mia Keller".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_my_user_id("me-personal"),
        );
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::clone(&log)),
        ));
        hub.refresh_live_inbox();

        let actions = hub
            .conversation_header_call_actions(conversation_id)
            .expect("Personal 1:1 header offers Anrufen and Video");
        assert!(actions.can_dial);
        assert_eq!(actions.audio_label, "Anrufen");
        assert_eq!(actions.video_label, "Video");

        hub.place_call_with_media(conversation_id, CallStartMedia::Audio)
            .expect("Anrufen from the Personal 1:1 header starts the Call");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Dialing)
        );
        assert!(!hub.active_call_camera());
        assert!(hub.active_stage().is_none());
        assert_eq!(
            log.borrow().as_slice(),
            [format!("place:{conversation_id}")]
        );
    }

    #[test]
    fn opening_a_personal_chat_shows_its_messages_when_org_has_the_same_id() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, org, personal) = hub_with_org_and_personal_directory();
        let notes = |account_id: &AccountId, context| ConversationSummary {
            id: "48:notes".into(),
            account_id: account_id.clone(),
            context,
            kind: ConversationKind::Direct,
            title: "Notizen".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), vec![notes(&org, ContextKind::Work)])
                .with_conversation_messages(
                    "48:notes",
                    vec![ChatLine::plain("m-org", "Arbeit-Notiz")],
                    1,
                ),
        );
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![notes(&personal, ContextKind::Personal)],
            )
            .with_messages(
                "48:notes",
                vec![ChatLine::plain("m-personal", "Privat-Notiz")],
            ),
        );
        hub.refresh_live_inbox();

        hub.open_account_conversation(&personal, "48:notes")
            .expect("open personal notes");

        let bodies: Vec<&str> = hub
            .open_thread()
            .expect("open thread")
            .lines
            .iter()
            .map(|line| line.body.as_str())
            .collect();
        assert_eq!(bodies, vec!["Privat-Notiz"]);
    }

    #[test]
    fn sending_in_an_open_personal_chat_uses_personal_when_org_has_the_same_id() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, org, personal) = hub_with_org_and_personal_directory();
        let notes = |account_id: &AccountId, context| ConversationSummary {
            id: "48:notes".into(),
            account_id: account_id.clone(),
            context,
            kind: ConversationKind::Direct,
            title: "Notizen".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), vec![notes(&org, ContextKind::Work)])
                .with_conversation_messages("48:notes", Vec::new(), 1)
                .with_send_error("Org darf nicht senden"),
        );
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![notes(&personal, ContextKind::Personal)],
            )
            .with_messages("48:notes", Vec::new()),
        );
        hub.refresh_live_inbox();
        hub.open_account_conversation(&personal, "48:notes")
            .expect("open personal notes");

        let sent = hub.send_conversation_text("48:notes", "Hoi");

        assert_eq!(sent.map_err(|err| err.message), Ok(()));
    }

    #[test]
    fn chat_list_marks_only_the_opened_account_row_when_ids_repeat() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, org, personal) = hub_with_org_and_personal_directory();
        let notes = |account_id: &AccountId, context| ConversationSummary {
            id: "48:notes".into(),
            account_id: account_id.clone(),
            context,
            kind: ConversationKind::Direct,
            title: "Notizen".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(org.clone(), vec![notes(&org, ContextKind::Work)])
                .with_conversation_messages("48:notes", Vec::new(), 1),
        );
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![notes(&personal, ContextKind::Personal)],
            )
            .with_messages("48:notes", Vec::new()),
        );
        hub.refresh_live_inbox();
        hub.open_account_conversation(&personal, "48:notes")
            .expect("open personal notes");

        let selected: Vec<String> = hub
            .chat_list_rows()
            .into_iter()
            .filter(|row| row.selected)
            .map(|row| row.account_badge)
            .collect();
        assert_eq!(selected, vec!["Privat".to_string()]);
    }

    #[test]
    fn clearing_personal_typing_leaves_the_chat_list_clear() {
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
        hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![ConversationSummary {
                id: conversation_id.into(),
                account_id: personal,
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Mia Keller".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.refresh_live_inbox();

        let cleared = hub.set_open_typing(conversation_id, false);

        assert!(cleared.is_err());
        assert!(hub.chat_error().is_none());
    }

    #[test]
    fn personal_direct_conversation_header_keeps_wave2_notice_while_the_path_is_down() {
        use xbabel_core::{CallStartMedia, ConversationKind, ConversationSummary};
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![ConversationSummary {
                    id: conversation_id.into(),
                    account_id: personal,
                    context: ContextKind::Personal,
                    kind: ConversationKind::Direct,
                    title: "Mia Keller".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_my_user_id("me-personal"),
        );
        hub.refresh_live_inbox();

        let actions = hub
            .conversation_header_call_actions(conversation_id)
            .expect("1:1 header keeps Anrufen visible while the path is down");
        assert!(actions.wave2_unavailable);
        assert!(!actions.can_dial);
        let err = hub
            .place_call_with_media(conversation_id, CallStartMedia::Audio)
            .expect_err("header Anrufen keeps the Wave-2 notice");
        assert!(
            err.message.contains("Welle 2") && err.message.contains("Mia Keller"),
            "Wave-2 notice expected, got {}",
            err.message
        );
        assert!(hub.active_stage().is_none());
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn personal_group_conversation_offers_no_call_action() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ConversationKind, ConversationSummary};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:personal-group@thread.v2";
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![ConversationSummary {
                    id: conversation_id.into(),
                    account_id: personal.clone(),
                    context: ContextKind::Personal,
                    kind: ConversationKind::Group,
                    title: "Familie".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_my_user_id("me-personal"),
        );
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal,
            FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.refresh_live_inbox();

        let group = hub
            .visible_conversations()
            .into_iter()
            .find(|chat| chat.id == conversation_id)
            .expect("Personal group Conversation is listed");
        assert_eq!(group.kind, ConversationKind::Group);
        assert!(
            hub.conversation_header_call_actions(conversation_id)
                .is_none()
        );
    }

    #[test]
    fn incoming_personal_call_shows_banner_with_caller_and_video() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{IncomingCallOffer, Participant};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let mut call = TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        );
        call.ring_incoming(IncomingCallOffer {
            ring_id: 7,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
            video: true,
            is_group: false,
            subject: None,
        });
        hub.attach_personal_library_call(call);

        hub.poll_calls(14);

        let banner = hub
            .incoming_call_banner()
            .expect("incoming Personal Call uses the existing banner");
        assert_eq!(banner.caller_name, "Mia Keller");
        assert!(banner.video);
        assert_eq!(banner.media_indicator_label, "Video");
        assert_eq!(banner.title, "Eingehender Video-Call · Mia Keller · Privat");
        assert_eq!(banner.accept_audio_label, "Annehmen (Audio)");
        assert_eq!(banner.accept_video_label, "Annehmen (Video)");
        assert_eq!(banner.reject_label, "Ablehnen");
    }

    #[test]
    fn answering_personal_call_with_audio_connects() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallState, IncomingCallOffer, Participant};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let mut call = TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        );
        call.ring_incoming(IncomingCallOffer {
            ring_id: 8,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
            video: false,
            is_group: false,
            subject: None,
        });
        hub.attach_personal_library_call(call);
        hub.poll_calls(14);

        hub.answer_call(&personal)
            .expect("Annehmen with audio connects the Personal Call");

        assert!(hub.incoming_call_banner().is_none());
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert!(!hub.active_call_camera());
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn answering_personal_call_with_video_connects_with_camera_on() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState, IncomingCallOffer, Participant};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut call = TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::clone(&log)),
        );
        call.ring_incoming(IncomingCallOffer {
            ring_id: 9,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
            video: true,
            is_group: false,
            subject: None,
        });
        hub.attach_personal_library_call(call);
        hub.poll_calls(14);

        hub.answer_call_with_media(&personal, CallStartMedia::Video)
            .expect("Annehmen with video connects the Personal Call");

        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert!(hub.active_call_camera());
        assert!(hub.incoming_call_banner().is_none());
        assert_eq!(
            log.borrow().as_slice(),
            ["ring:9".to_string(), "answer:video".to_string()]
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn rejecting_personal_call_stops_ring_without_connected_call() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallState, IncomingCallOffer, Participant};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let mut call = TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        );
        call.ring_incoming(IncomingCallOffer {
            ring_id: 10,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
            video: false,
            is_group: false,
            subject: None,
        });
        hub.attach_personal_library_call(call);
        let alert = hub.poll_calls(14).expect("Personal Call rings");
        assert!(alert.sound);
        assert!(hub.incoming_call_banner().is_some());

        hub.reject_call(&personal)
            .expect("Ablehnen stops the Personal ring");

        assert!(hub.incoming_call_banner().is_none());
        assert_ne!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert!(hub.active_call_account().is_none());
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn hanging_up_connected_personal_call_ends_it() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{IncomingCallOffer, Participant};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let mut call = TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        );
        call.ring_incoming(IncomingCallOffer {
            ring_id: 11,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
            video: false,
            is_group: false,
            subject: None,
        });
        hub.attach_personal_library_call(call);
        hub.poll_calls(14);
        hub.answer_call(&personal).expect("connected Personal Call");

        hub.hangup_call(&personal)
            .expect("Auflegen ends the connected Personal Call");

        assert!(hub.call_banner().is_none());
        assert!(hub.incoming_call_banner().is_none());
        assert!(hub.active_call_account().is_none());
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn mute_and_unmute_on_connected_personal_call_follow_org_control() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{IncomingCallOffer, Participant};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut call = TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::clone(&log)),
        );
        call.ring_incoming(IncomingCallOffer {
            ring_id: 12,
            caller: Participant {
                id: "mia-personal".into(),
                display_name: "Mia Keller".into(),
                email: Some("mia@example.test".into()),
            },
            conversation_id: Some("19:me-personal_mia-personal@unq.gbl.spaces".into()),
            video: false,
            is_group: false,
            subject: None,
        });
        hub.attach_personal_library_call(call);
        hub.poll_calls(14);
        hub.answer_call(&personal).expect("connected Personal Call");
        assert!(!hub.is_call_muted());
        assert_eq!(hub.call_mute_toggle_label(), "Stumm");

        assert!(hub.toggle_mute(&personal).expect("mute"));
        assert!(hub.is_call_muted());
        assert_eq!(hub.call_mute_toggle_label(), "Stumm aufheben");

        assert!(!hub.toggle_mute(&personal).expect("unmute"));
        assert!(!hub.is_call_muted());
        assert_eq!(hub.call_mute_toggle_label(), "Stumm");

        let mute_log: Vec<String> = log
            .borrow()
            .iter()
            .filter(|entry| entry.starts_with("mute:"))
            .cloned()
            .collect();
        assert_eq!(
            mute_log,
            ["mute:true".to_string(), "mute:false".to_string()]
        );
    }

    #[test]
    fn personal_call_leaves_the_org_call_on_the_other_account() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, org, personal) = hub_with_org_and_personal_directory();
        let org_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&org_log)),
        ));
        let personal_log = Rc::new(RefCell::new(Vec::new()));
        let personal_transport = FakePersonalCallTransport::recording(Rc::clone(&personal_log));
        let remote_answered = personal_transport.remote_answered();
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            personal_transport,
        ));

        let org_rows = hub
            .search_directory_in_context("Ada")
            .expect("Org DirectoryPerson");
        hub.call_directory_person(&org_rows[0].directory_person, CallStartMedia::Audio)
            .expect("Org Call connects");
        assert_eq!(
            hub.call_banner()
                .map(|banner| { (banner.account_id.0.as_str(), banner.state,) }),
            Some(("teams-org", CallState::Connected))
        );
        assert_eq!(hub.session_use(&org), SessionUse::InCall);

        let personal_rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal DirectoryPerson");
        let mia = personal_rows
            .iter()
            .find(|row| row.directory_person.id == "mia-personal")
            .expect("Mia is the Personal DirectoryPerson")
            .directory_person
            .clone();
        hub.call_directory_person(&mia, CallStartMedia::Audio)
            .expect("Personal Call dials beside the Org Call");
        remote_answered.set(true);
        hub.follow_call_state();

        assert_eq!(hub.session_use(&org), SessionUse::InCall);
        assert_eq!(hub.session_use(&personal), SessionUse::InCall);
        assert!(hub.account_call_busy(&org));
        assert!(hub.blocks_teams_join(&org));
        assert!(
            !org_log.borrow().iter().any(|entry| entry == "hangup"),
            "Personal Call must not hang up the Org Call, log={:?}",
            org_log.borrow()
        );
        assert_eq!(
            hub.call_banner()
                .map(|banner| { (banner.account_id.0.as_str(), banner.state) }),
            Some(("teams-personal", CallState::Connected))
        );
    }

    #[test]
    fn answering_incoming_on_the_busy_account_ends_only_that_accounts_call() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState, IncomingCallOffer, Participant};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, org, personal) = hub_with_org_and_personal_directory();
        let org_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&org_log)),
        ));
        let personal_log = Rc::new(RefCell::new(Vec::new()));
        let personal_transport = FakePersonalCallTransport::recording(Rc::clone(&personal_log));
        let remote_answered = personal_transport.remote_answered();
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            personal_transport,
        ));

        let org_rows = hub
            .search_directory_in_context("Ada")
            .expect("Org DirectoryPerson");
        let ada = org_rows
            .iter()
            .find(|row| row.directory_person.id == "ada-org")
            .expect("Ada is the Org DirectoryPerson")
            .directory_person
            .clone();
        hub.call_directory_person(&ada, CallStartMedia::Audio)
            .expect("Org Call connects");
        let mia_rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal DirectoryPerson");
        let mia = mia_rows
            .iter()
            .find(|row| row.directory_person.id == "mia-personal")
            .expect("Mia is the Personal DirectoryPerson")
            .directory_person
            .clone();
        hub.call_directory_person(&mia, CallStartMedia::Audio)
            .expect("Personal Call connects");
        remote_answered.set(true);
        hub.follow_call_state();
        assert_eq!(hub.session_use(&org), SessionUse::InCall);
        assert_eq!(hub.session_use(&personal), SessionUse::InCall);

        hub.receive_incoming_call_offer(
            &personal,
            IncomingCallOffer {
                ring_id: 21,
                caller: Participant {
                    id: "mia-personal".into(),
                    display_name: "Mia Keller".into(),
                    email: Some("mia@example.test".into()),
                },
                conversation_id: Some("19:me-personal_new@unq.gbl.spaces".into()),
                video: false,
                is_group: false,
                subject: None,
            },
            14,
        );
        hub.answer_call(&personal)
            .expect("Annehmen ends only the busy Account's active Call");

        assert!(
            !org_log.borrow().iter().any(|entry| entry == "hangup"),
            "the Org Call on the other Account stays up, log={:?}",
            org_log.borrow()
        );
        assert_eq!(hub.session_use(&org), SessionUse::InCall);
        assert!(hub.account_call_busy(&org));
        assert!(
            personal_log.borrow().iter().any(|entry| entry == "hangup"),
            "the busy Account's active Call ends, log={:?}",
            personal_log.borrow()
        );
        assert_eq!(hub.session_use(&personal), SessionUse::InCall);
        assert_eq!(
            hub.call_banner()
                .map(|banner| { (banner.account_id.0.as_str(), banner.state) }),
            Some(("teams-personal", CallState::Connected))
        );
        assert!(hub.incoming_call_banner().is_none());
    }

    #[test]
    fn rejecting_incoming_on_the_busy_account_leaves_the_active_call() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallStartMedia, CallState, IncomingCallOffer, Participant};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};

        let (mut hub, org, personal) = hub_with_org_and_personal_directory();
        let org_log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&org_log)),
        ));
        let personal_log = Rc::new(RefCell::new(Vec::new()));
        let personal_transport = FakePersonalCallTransport::recording(Rc::clone(&personal_log));
        let remote_answered = personal_transport.remote_answered();
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            personal_transport,
        ));

        let org_rows = hub
            .search_directory_in_context("Ada")
            .expect("Org DirectoryPerson");
        let ada = org_rows
            .iter()
            .find(|row| row.directory_person.id == "ada-org")
            .expect("Ada is the Org DirectoryPerson")
            .directory_person
            .clone();
        hub.call_directory_person(&ada, CallStartMedia::Audio)
            .expect("Org Call connects");
        let mia_rows = hub
            .search_directory_in_context("Mia")
            .expect("Personal DirectoryPerson");
        let mia = mia_rows
            .iter()
            .find(|row| row.directory_person.id == "mia-personal")
            .expect("Mia is the Personal DirectoryPerson")
            .directory_person
            .clone();
        hub.call_directory_person(&mia, CallStartMedia::Audio)
            .expect("Personal Call connects");
        remote_answered.set(true);
        hub.follow_call_state();

        hub.receive_incoming_call_offer(
            &personal,
            IncomingCallOffer {
                ring_id: 22,
                caller: Participant {
                    id: "mia-personal".into(),
                    display_name: "Mia Keller".into(),
                    email: Some("mia@example.test".into()),
                },
                conversation_id: Some("19:me-personal_new@unq.gbl.spaces".into()),
                video: false,
                is_group: false,
                subject: None,
            },
            14,
        );
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );

        hub.reject_call(&personal)
            .expect("Ablehnen leaves the active Call on the busy Account");

        assert!(
            !personal_log.borrow().iter().any(|entry| entry == "hangup"),
            "reject must not hang up the active Personal Call, log={:?}",
            personal_log.borrow()
        );
        assert!(
            personal_log.borrow().iter().any(|entry| entry == "reject"),
            "the incoming Call is declined, log={:?}",
            personal_log.borrow()
        );
        assert_eq!(hub.session_use(&personal), SessionUse::InCall);
        assert_eq!(
            hub.call_banner()
                .map(|banner| { (banner.account_id.0.as_str(), banner.state) }),
            Some(("teams-personal", CallState::Connected))
        );
        assert!(hub.incoming_call_banner().is_none());
        assert_eq!(hub.session_use(&org), SessionUse::InCall);
        assert!(
            !org_log.borrow().iter().any(|entry| entry == "hangup"),
            "the Org Call on the other Account stays up, log={:?}",
            org_log.borrow()
        );
    }

    #[test]
    fn hub_call_toolbar_starts_and_stops_wayland_portal_share_mid_call() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ShareKind, SharePicker};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                org.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_share_picker(SharePicker::Portal),
        );
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

        hub.refresh_call_share_sources(&org)
            .expect("refresh share sources");
        let idle = hub.call_share_toolbar_state();
        assert_eq!(idle.picker, SharePicker::Portal);
        assert!(idle.sources.is_empty());
        assert!(!idle.sharing);
        assert_eq!(idle.toggle_label, "Bildschirm teilen");
        assert!(
            !log.borrow()
                .iter()
                .any(|entry| entry == "list_share_sources")
        );

        hub.start_portal_screen_share(&org, ShareKind::Screen)
            .expect("start portal share");
        let sharing = hub.call_share_toolbar_state();
        assert!(sharing.sharing);
        assert_eq!(sharing.toggle_label, "Freigabe beenden");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        assert_eq!(hub.call_share_toolbar_state().toggle_label, "Stop sharing");

        hub.stop_screen_share(&org).expect("stop share");
        let stopped = hub.call_share_toolbar_state();
        assert!(!stopped.sharing);
        assert_eq!(stopped.toggle_label, "Share screen");
        assert!(
            log.borrow()
                .iter()
                .any(|e| e == "start_portal_share:screen")
        );
        assert!(log.borrow().iter().any(|e| e == "stop_share"));
    }

    #[test]
    fn hub_call_toolbar_lists_x11_sources_and_stops_share_mid_call() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{ShareKind, SharePicker, ShareSource};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        let log = Rc::new(RefCell::new(Vec::new()));
        let terminal = ShareSource {
            id: 42,
            kind: ShareKind::Window,
            title: "Terminal".into(),
        };
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                org.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_share_picker(SharePicker::List)
            .with_share_sources_fixture(vec![terminal.clone()]),
        );
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

        hub.refresh_call_share_sources(&org)
            .expect("refresh share sources");
        let state = hub.call_share_toolbar_state();
        assert_eq!(state.picker, SharePicker::List);
        assert_eq!(state.sources, vec![terminal.clone()]);
        assert!(log.borrow().iter().any(|e| e == "list_share_sources"));

        hub.start_screen_share_source(&org, terminal)
            .expect("start x11 share");
        let sharing = hub.call_share_toolbar_state();
        assert!(sharing.sharing);
        assert_eq!(sharing.local_share_label.as_deref(), Some("Terminal"));
        assert!(log.borrow().iter().any(|e| e == "start_share:42:Terminal"));

        hub.stop_screen_share(&org).expect("stop share");
        assert!(!hub.call_share_toolbar_state().sharing);
        assert!(log.borrow().iter().any(|e| e == "stop_share"));
    }

    #[test]
    fn hub_disables_linux_computer_audio_share_in_v1() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

        if cfg!(target_os = "linux") {
            assert!(hub.call_share_toolbar_state().computer_audio_disabled);
            assert!(hub.set_call_share_sound(&org, true).is_err());
            assert!(!log.borrow().iter().any(|e| e == "set_share_sound:true"));
        }
    }

    #[test]
    fn hub_stage_renders_remote_screen_share_large_with_camera_strip_above() {
        use xbabel_core::{
            CallEvent, CallMediaSurface, CallTile, Participant, VideoKey, VideoPicture,
        };
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

        let ada = Participant {
            id: "8:orgid:ada".into(),
            display_name: "Ada Lovelace".into(),
            email: None,
        };
        hub.apply_call_event(
            org.clone(),
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile {
                    participant: ada.clone(),
                }],
                shared_screen: None,
            }),
        );
        hub.apply_call_event(
            org.clone(),
            CallEvent::VideoReady(vec![(
                VideoKey::Participant(ada.id.clone()),
                VideoPicture {
                    width: 2,
                    height: 2,
                    bgra: vec![0; 16],
                },
            )]),
        );

        let before = hub.call_stage_view_model().expect("stage before share");
        assert_eq!(before.layout, CallStageLayout::TileGrid);
        assert!(before.shared_screen.is_none());
        assert_eq!(before.remote_tiles.len(), 1);

        hub.apply_call_event(org.clone(), CallEvent::ScreenShare(Some(ada.id.clone())));
        hub.apply_call_event(
            org.clone(),
            CallEvent::VideoReady(vec![(
                VideoKey::Screen,
                VideoPicture {
                    width: 4,
                    height: 2,
                    bgra: vec![255; 32],
                },
            )]),
        );

        let during = hub.call_stage_view_model().expect("stage during share");
        assert_eq!(during.layout, CallStageLayout::CameraStripAboveShare);
        assert_eq!(
            during.shared_screen,
            Some(CallSharedScreenStage {
                video_key: VideoKey::Screen,
                sharer_name: "Ada Lovelace".into(),
                is_local: false,
            })
        );
        assert_eq!(during.remote_tiles.len(), 1);
        assert_eq!(
            during.remote_tiles[0].video_key,
            VideoKey::Participant(ada.id.clone())
        );

        hub.apply_call_event(org.clone(), CallEvent::ScreenShare(None));
        hub.apply_call_event(org, CallEvent::VideoStopped(VideoKey::Screen));

        let after = hub.call_stage_view_model().expect("stage after share");
        assert_eq!(after.layout, CallStageLayout::TileGrid);
        assert!(after.shared_screen.is_none());
        assert_eq!(after.remote_tiles.len(), 1);
    }

    #[test]
    fn hub_stage_renders_local_screen_share_large_with_camera_strip_above() {
        use xbabel_core::{
            CallEvent, CallMediaSurface, CallTile, Participant, ShareKind, SharePicker, VideoKey,
            VideoPicture,
        };
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                org.clone(),
                FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
            )
            .with_share_picker(SharePicker::Portal),
        );
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

        let ada = Participant {
            id: "8:orgid:ada".into(),
            display_name: "Ada Lovelace".into(),
            email: None,
        };
        hub.apply_call_event(
            org.clone(),
            CallEvent::Media(CallMediaSurface {
                tiles: vec![CallTile { participant: ada }],
                shared_screen: None,
            }),
        );

        hub.start_portal_screen_share(&org, ShareKind::Screen)
            .expect("start portal share");
        hub.apply_call_event(
            org.clone(),
            CallEvent::VideoReady(vec![(
                VideoKey::LocalScreen,
                VideoPicture {
                    width: 4,
                    height: 2,
                    bgra: vec![128; 32],
                },
            )]),
        );

        let sharing = hub
            .call_stage_view_model()
            .expect("stage during local share");
        assert_eq!(sharing.layout, CallStageLayout::CameraStripAboveShare);
        assert_eq!(
            sharing.shared_screen,
            Some(CallSharedScreenStage {
                video_key: VideoKey::LocalScreen,
                sharer_name: "Eigener Bildschirm (Entire screen)".into(),
                is_local: true,
            })
        );
        assert_eq!(sharing.remote_tiles.len(), 1);

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        let sharing_en = hub.call_stage_view_model().expect("stage en");
        assert_eq!(
            sharing_en
                .shared_screen
                .as_ref()
                .map(|s| s.sharer_name.as_str()),
            Some("Your screen (Entire screen)")
        );

        hub.stop_screen_share(&org).expect("stop share");
        let stopped = hub.call_stage_view_model().expect("stage after stop");
        assert_eq!(stopped.layout, CallStageLayout::TileGrid);
        assert!(stopped.shared_screen.is_none());
        assert_eq!(stopped.remote_tiles.len(), 1);
    }

    #[test]
    fn hub_audio_popover_defaults_to_auto_deepfilternet_and_switches_low_and_off_music_mode() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{MicSettings, NoiseSuppression};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::clone(&log)),
        ));
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

        assert_eq!(
            hub.call_mic_settings(),
            MicSettings {
                noise_suppression: NoiseSuppression::Auto,
                music_mode: false,
            }
        );

        let popover_de = hub.call_audio_popover_state();
        assert_eq!(popover_de.refresh_label, "Geräte aktualisieren");
        assert_eq!(popover_de.noise_options.len(), 3);
        assert_eq!(popover_de.noise_options[0].mode, NoiseSuppression::Auto);
        assert_eq!(popover_de.noise_options[0].label, "Auto (DeepFilterNet3)");
        assert!(popover_de.noise_options[0].selected);
        assert_eq!(popover_de.noise_options[1].mode, NoiseSuppression::Low);
        assert!(!popover_de.noise_options[1].selected);
        assert_eq!(popover_de.noise_options[2].mode, NoiseSuppression::Off);
        assert_eq!(popover_de.noise_options[2].label, "Off (Musikmodus)");
        assert!(!popover_de.noise_options[2].selected);

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        let popover_en = hub.call_audio_popover_state();
        assert_eq!(popover_en.refresh_label, "Refresh devices");
        assert_eq!(popover_en.noise_options[2].label, "Off (Music mode)");

        hub.set_call_noise_suppression(&org, NoiseSuppression::Low)
            .expect("low");
        assert_eq!(
            hub.call_mic_settings(),
            MicSettings {
                noise_suppression: NoiseSuppression::Low,
                music_mode: false,
            }
        );
        assert!(hub.call_audio_popover_state().noise_options[1].selected);

        hub.set_call_noise_suppression(&org, NoiseSuppression::Off)
            .expect("off music mode");
        assert_eq!(
            hub.call_mic_settings(),
            MicSettings {
                noise_suppression: NoiseSuppression::Off,
                music_mode: true,
            }
        );
        assert!(hub.call_audio_popover_state().noise_options[2].selected);
        assert!(
            log.borrow()
                .iter()
                .any(|entry| entry == "set_mic_settings:low:false")
        );
        assert!(
            log.borrow()
                .iter()
                .any(|entry| entry == "set_mic_settings:off:true")
        );
    }

    #[test]
    fn hub_audio_devices_refresh_on_call_start_menu_open_and_explicit_trigger_and_select_mic_speaker()
     {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{AudioDevice, DeviceChoice, DeviceLists};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_org_library_call(
            TeamsOrgLibraryCall::connected(
                org.clone(),
                FakeOrgCallTransport::recording(Rc::clone(&log)),
            )
            .with_devices_fixture(DeviceLists {
                inputs: vec![
                    AudioDevice {
                        index: 0,
                        key: "default".into(),
                        name: "default".into(),
                    },
                    AudioDevice {
                        index: 1,
                        key: "mic-usb".into(),
                        name: "Shure MV7".into(),
                    },
                ],
                outputs: vec![
                    AudioDevice {
                        index: 0,
                        key: "sysdefault".into(),
                        name: "sysdefault:CARD=PCH".into(),
                    },
                    AudioDevice {
                        index: 1,
                        key: "spk-usb".into(),
                        name: "Jabra Evolve2 Speakers".into(),
                    },
                ],
            }),
        );

        // Call start triggers RefreshDevices automatically (Linux hotplug) and populates pickers.
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        assert_eq!(
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == "refresh_devices")
                .count(),
            1
        );

        let initial = hub.call_audio_popover_state();
        assert_eq!(initial.inputs.len(), 2);
        assert_eq!(initial.inputs[0].choice, DeviceChoice::SystemDefault);
        assert!(initial.inputs[0].selected);
        assert_eq!(
            initial.inputs[1].choice,
            DeviceChoice::Device("mic-usb".into())
        );
        assert_eq!(initial.inputs[1].label, "Shure MV7");
        assert_eq!(initial.outputs.len(), 2);
        assert_eq!(
            initial.outputs[1].choice,
            DeviceChoice::Device("spk-usb".into())
        );
        assert_eq!(initial.outputs[1].label, "Jabra Evolve2 Speakers");

        // Opening the audio menu triggers RefreshDevices again.
        let opened = hub.open_call_audio_menu(&org).expect("open audio menu");
        assert_eq!(opened.inputs.len(), 2);
        assert_eq!(
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == "refresh_devices")
                .count(),
            2
        );

        // Explicit "Geräte aktualisieren" triggers RefreshDevices again.
        hub.refresh_call_audio_devices(&org)
            .expect("manual refresh devices");
        assert_eq!(
            log.borrow()
                .iter()
                .filter(|entry| entry.as_str() == "refresh_devices")
                .count(),
            3
        );

        // Selecting microphone and speaker dispatches SelectInput/SelectOutput and updates selected state.
        hub.select_call_audio_input(&org, DeviceChoice::Device("mic-usb".into()))
            .expect("select mic");
        hub.select_call_audio_output(&org, DeviceChoice::Device("spk-usb".into()))
            .expect("select speaker");
        let after = hub.call_audio_popover_state();
        assert!(after.inputs[1].selected);
        assert!(!after.inputs[0].selected);
        assert!(after.outputs[1].selected);
        assert!(!after.outputs[0].selected);
        assert!(log.borrow().iter().any(|e| e == "select_input:mic-usb"));
        assert!(log.borrow().iter().any(|e| e == "select_output:spk-usb"));
    }

    #[test]
    fn hub_call_bar_displays_live_call_health_quality_rtt_and_packet_loss_localized() {
        use std::cell::RefCell;
        use std::rc::Rc;
        use xbabel_core::{CallEvent, CallHealth, CallHealthLimitation, NetworkLevel};
        use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
            org.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        ));
        hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
        assert!(hub.call_health_indicator().is_none());

        hub.apply_call_event(
            org.clone(),
            CallEvent::Health(CallHealth {
                level: NetworkLevel::Poor,
                round_trip_ms: 420,
                packet_loss_tenths_percent: 65,
                jitter_ms: 34,
                cpu_limited: false,
                limitation: CallHealthLimitation::Bandwidth,
            }),
        );
        let de = hub.call_health_indicator().expect("health de");
        assert_eq!(de.level, NetworkLevel::Poor);
        assert_eq!(de.level_label, "Schwach");
        assert_eq!(de.round_trip_ms, 420);
        assert_eq!(de.packet_loss_tenths_percent, 65);
        assert_eq!(
            de.summary,
            "Qualität: Schwach · RTT 420 ms · Verlust 6.5% · Bandbreite"
        );

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("en");
        let en = hub.call_health_indicator().expect("health en");
        assert_eq!(en.level_label, "Poor");
        assert_eq!(
            en.summary,
            "Quality: Poor · RTT 420 ms · Loss 6.5% · Bandwidth"
        );

        hub.apply_call_event(
            org.clone(),
            CallEvent::Health(CallHealth {
                level: NetworkLevel::Bad,
                round_trip_ms: 610,
                packet_loss_tenths_percent: 120,
                jitter_ms: 50,
                cpu_limited: true,
                limitation: CallHealthLimitation::Cpu,
            }),
        );
        let bad = hub.call_health_indicator().expect("health bad");
        assert_eq!(bad.level, NetworkLevel::Bad);
        assert_eq!(bad.level_label, "Bad");
        assert_eq!(bad.summary, "Quality: Bad · RTT 610 ms · Loss 12.0% · CPU");

        hub.hangup_call(&org).expect("hangup");
        assert!(hub.call_health_indicator().is_none());
    }

    #[derive(Clone)]
    struct OrgPageScript(std::sync::Arc<OrgPageAnswers>);

    struct OrgPageAnswers {
        answers: std::sync::Mutex<std::collections::VecDeque<(u16, serde_json::Value)>>,
    }

    impl xbabel_teams::teams_engine::chatsvc::messages::MessageTransport for OrgPageScript {
        async fn send(
            &self,
            _request: xbabel_teams::teams_engine::session::Request,
        ) -> xbabel_teams::teams_engine::chatsvc::Result<
            xbabel_teams::teams_engine::session::ApiResponse,
        > {
            let (status, body) = self
                .0
                .answers
                .lock()
                .expect("answers")
                .pop_front()
                .unwrap_or((500, serde_json::json!({"error": "no scripted answer"})));
            Ok(xbabel_teams::teams_engine::session::ApiResponse {
                status,
                body,
                retry_after: None,
            })
        }
    }

    #[test]
    fn hub_sync_appends_the_org_providers_older_direct() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        let transport = OrgPageScript(std::sync::Arc::new(OrgPageAnswers {
            answers: std::sync::Mutex::new(
                vec![
                    (
                        200,
                        serde_json::json!({
                            "conversations": [{
                                "id": "19:ada_me@unq.gbl.spaces",
                                "threadProperties": {
                                    "productThreadType": "OneToOneChat",
                                    "topic": "Ada Lovelace"
                                },
                                "properties": { "alerts": "0" },
                                "lastMessage": { "content": "hello", "imdisplayname": "Ada Lovelace" }
                            }],
                            "_metadata": { "backwardLink": "https://chatsvc.test/older" }
                        }),
                    ),
                    (200, serde_json::json!({"value": []})),
                    (
                        200,
                        serde_json::json!({
                            "conversations": [{
                                "id": "19:ada_me@unq.gbl.spaces",
                                "threadProperties": {
                                    "productThreadType": "OneToOneChat",
                                    "topic": "Ada Lovelace"
                                },
                                "properties": { "alerts": "0" },
                                "lastMessage": { "content": "hello", "imdisplayname": "Ada Lovelace" }
                            }],
                            "_metadata": { "backwardLink": "https://chatsvc.test/older" }
                        }),
                    ),
                    (200, serde_json::json!({"value": []})),
                    (
                        200,
                        serde_json::json!({
                            "conversations": [{
                                "id": "19:grace_me@unq.gbl.spaces",
                                "threadProperties": {
                                    "productThreadType": "OneToOneChat",
                                    "topic": "Grace Hopper"
                                },
                                "properties": { "alerts": "0" },
                                "lastMessage": { "content": "older", "imdisplayname": "Grace Hopper" },
                                "members": [{ "id": "8:orgid:grace-guid" }]
                            }],
                            "_metadata": {}
                        }),
                    ),
                    (
                        200,
                        serde_json::json!({"value": [{
                            "mri": "8:orgid:grace-guid",
                            "objectId": "grace-guid",
                            "email": "grace@example.com"
                        }]}),
                    ),
                ]
                .into(),
            ),
        }));
        let provider = runtime
            .block_on(TeamsOrgLibraryChat::fetch_with_transport(
                transport,
                AccountId("teams-org".into()),
                "emea",
                "account-mri",
            ))
            .expect("Org provider");
        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(provider);
        hub.refresh_live_inbox();
        hub.continue_older_conversations();

        assert_eq!(hub.older_chats_label(), None);
        assert_eq!(hub.load_more_conversations_label(), None);
        assert_eq!(
            hub.visible_conversations()
                .iter()
                .map(|chat| chat.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Ada Lovelace", "Grace Hopper"]
        );
        let grace = hub
            .visible_conversations()
            .into_iter()
            .find(|chat| chat.id == "19:grace_me@unq.gbl.spaces")
            .expect("grace")
            .clone();
        assert_eq!(
            HubController::direct_participant_email_line(&grace).as_deref(),
            Some("grace@example.com")
        );
    }

    #[test]
    fn interface_language_switches_tray_missing_sentence_without_clearing_shortcuts() {
        use xbabel_core::RecordingHotkeys;

        let keys = RecordingHotkeys::default();
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.attach_hotkeys(Box::new(keys.clone()));
        hub.install_default_call_hotkeys().expect("shortcuts");
        let bound = keys.bindings();

        assert_eq!(
            hub.tray_service_missing(),
            Some("Kein Tray-Dienst gebunden")
        );
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.tray_service_missing(), Some("No tray service is bound"));
        assert_eq!(keys.bindings(), bound);
    }

    #[test]
    fn missing_tray_service_still_places_a_call_with_the_existing_hotkey_sentence() {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        let endpoint_id = hub
            .add_sip_account(
                "Home",
                "sip:pbx.example.test",
                "1001",
                "pw",
                ContextKind::Work,
                SipTransport::Udp,
            )
            .expect("sip");

        assert_eq!(
            hub.tray_service_missing(),
            Some("Kein Tray-Dienst gebunden")
        );
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        let missing = hub
            .install_default_call_hotkeys()
            .expect_err("no shortcut surface");
        assert_eq!(missing.message, "Keine Hotkey-Oberfläche gebunden");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let missing_en = hub
            .install_default_call_hotkeys()
            .expect_err("no shortcut surface");
        assert_eq!(missing_en.message, "No hotkey surface is bound");
    }

    #[test]
    fn one_rejected_shortcut_leaves_the_other_two_default_bindings() {
        use std::sync::{Arc, Mutex};

        use xbabel_core::{HotkeyBinding, HotkeyId, Hotkeys, ProviderError, RecordingHotkeys};

        struct RejectMediaMute {
            log: RecordingHotkeys,
            requested: Arc<Mutex<Vec<HotkeyBinding>>>,
        }

        impl Hotkeys for RejectMediaMute {
            fn bind(&mut self, binding: HotkeyBinding) -> Result<(), ProviderError> {
                self.requested
                    .lock()
                    .expect("requested")
                    .push(binding.clone());
                if binding.chord == "AudioMute" {
                    return Err(ProviderError::new("rejected"));
                }
                self.log.bind(binding)
            }

            fn note_fired(&mut self, id: HotkeyId) {
                self.log.note_fired(id);
            }
        }

        let log = RecordingHotkeys::default();
        let requested = Arc::new(Mutex::new(Vec::new()));
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.attach_hotkeys(Box::new(RejectMediaMute {
            log: log.clone(),
            requested: Arc::clone(&requested),
        }));
        hub.install_default_call_hotkeys()
            .expect("rejected mute leaves answer and hangup");

        let requested = requested.lock().expect("requested").clone();
        assert_eq!(
            requested,
            vec![
                HotkeyBinding {
                    id: HotkeyId::Mute,
                    chord: "AudioMute".into(),
                },
                HotkeyBinding {
                    id: HotkeyId::Answer,
                    chord: "Super+Shift+A".into(),
                },
                HotkeyBinding {
                    id: HotkeyId::Hangup,
                    chord: "Super+Shift+H".into(),
                },
            ]
        );
        assert_eq!(
            log.bindings(),
            vec![
                HotkeyBinding {
                    id: HotkeyId::Answer,
                    chord: "Super+Shift+A".into(),
                },
                HotkeyBinding {
                    id: HotkeyId::Hangup,
                    chord: "Super+Shift+H".into(),
                },
            ]
        );
    }

    #[test]
    fn hub_places_own_messages_on_the_right_and_other_messages_on_the_left() {
        let org = AccountId("teams-org".into());
        let direct = "19:ada_me@unq.gbl.spaces";
        let group = "19:family@unq.gbl.spaces";
        let channel = "19:channel-general@thread.tacv2";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected_with_channels(
                org.clone(),
                vec![
                    ConversationSummary {
                        id: direct.into(),
                        account_id: org.clone(),
                        context: ContextKind::Work,
                        kind: ConversationKind::Direct,
                        title: "Ada".into(),
                        unread_count: 0,
                        latest_line: "theirs".into(),
                        latest_from_self: false,
                        presence: None,
                        direct_participant_email: None,
                        direct_participant_id: None,
                    },
                    ConversationSummary {
                        id: group.into(),
                        account_id: org.clone(),
                        context: ContextKind::Work,
                        kind: ConversationKind::Group,
                        title: "Familie".into(),
                        unread_count: 0,
                        latest_line: "mine".into(),
                        latest_from_self: false,
                        presence: None,
                        direct_participant_email: None,
                        direct_participant_id: None,
                    },
                ],
                vec![ChannelSummary {
                    id: channel.into(),
                    account_id: org,
                    title: "General".into(),
                    unread_count: 0,
                    latest_line: "theirs".into(),
                }],
            )
            .with_conversation_messages(
                direct,
                vec![
                    ChatLine::plain("1", "theirs").with_from_self(false),
                    ChatLine::plain("2", "mine").with_from_self(true),
                ],
                2,
            )
            .with_conversation_messages(
                group,
                vec![
                    ChatLine::plain("3", "mine").with_from_self(true),
                    ChatLine::plain("4", "theirs").with_from_self(false),
                ],
                4,
            )
            .with_conversation_messages(
                channel,
                vec![
                    ChatLine::plain("5", "theirs").with_from_self(false),
                    ChatLine::plain("6", "mine").with_from_self(true),
                ],
                6,
            ),
        );
        hub.refresh_live_inbox();

        hub.open_conversation(direct).expect("direct Conversation");
        assert_eq!(
            hub.open_message_placements(),
            vec![MessagePlacement::Left, MessagePlacement::Right]
        );
        hub.open_conversation(group).expect("group Conversation");
        assert_eq!(
            hub.open_message_placements(),
            vec![MessagePlacement::Right, MessagePlacement::Left]
        );
        hub.open_channel(channel).expect("Channel");
        assert_eq!(
            hub.open_message_placements(),
            vec![MessagePlacement::Left, MessagePlacement::Right]
        );
    }

    #[test]
    fn hub_exposes_code_block_source_language_and_copy_on_an_open_conversation() {
        use xbabel_core::MessagePart;

        let org = AccountId("teams-org".into());
        let direct = "19:ada_me@unq.gbl.spaces";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![ConversationSummary {
                    id: direct.into(),
                    account_id: org,
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "See this".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                direct,
                vec![ChatLine {
                    id: "1".into(),
                    body: "See this".into(),
                    parts: vec![MessagePart::CodeBlock {
                        source: "let x = 1;".into(),
                        language: Some("rust".into()),
                    }],
                    edited: false,
                    deleted: false,
                    from_self: false,
                }],
                1,
            ),
        );
        hub.refresh_live_inbox();
        hub.open_conversation(direct).expect("Conversation");

        let blocks = hub.open_code_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].source, "let x = 1;");
        assert_eq!(blocks[0].language.as_deref(), Some("rust"));
        assert_eq!(blocks[0].copy_source, "let x = 1;");
    }

    #[test]
    fn copying_an_open_code_block_uses_its_copy_source() {
        use xbabel_core::MessagePart;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:ada".into(),
            lines: vec![ChatLine {
                id: "1".into(),
                body: String::new(),
                parts: vec![MessagePart::CodeBlock {
                    source: "let x = 1;".into(),
                    language: Some("rust".into()),
                }],
                edited: false,
                deleted: false,
                from_self: false,
            }],
        });

        let blocks = hub.open_code_blocks();
        assert_eq!(hub.code_block_clipboard_text(&blocks[0]), "let x = 1;");
    }

    #[test]
    fn hub_exposes_a_code_block_without_a_language_on_an_open_channel() {
        use xbabel_core::MessagePart;

        let org = AccountId("teams-org".into());
        let channel = "19:channel-general@thread.tacv2";
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected_with_channels(
                org.clone(),
                Vec::new(),
                vec![ChannelSummary {
                    id: channel.into(),
                    account_id: org,
                    title: "General".into(),
                    unread_count: 0,
                    latest_line: "notes".into(),
                }],
            )
            .with_conversation_messages(
                channel,
                vec![ChatLine {
                    id: "9".into(),
                    body: "notes".into(),
                    parts: vec![MessagePart::CodeBlock {
                        source: "print(1)".into(),
                        language: None,
                    }],
                    edited: false,
                    deleted: false,
                    from_self: true,
                }],
                9,
            ),
        );
        hub.refresh_live_inbox();
        hub.open_channel(channel).expect("Channel");

        let blocks = hub.open_code_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].source, "print(1)");
        assert_eq!(blocks[0].language, None);
        assert_eq!(blocks[0].copy_source, "print(1)");
    }

    struct ListedConversations {
        account_id: AccountId,
        conversations: Vec<ConversationSummary>,
        image: Option<String>,
        latest_at: Option<i64>,
    }

    impl ChatProvider for ListedConversations {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> xbabel_core::SessionHealth {
            xbabel_core::SessionHealth::Connected
        }

        fn list_conversations(
            &self,
        ) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
            Ok(self.conversations.clone())
        }

        fn latest_messages(
            &self,
            _conversation_id: &str,
        ) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(
            &mut self,
            _conversation_id: &str,
            _text: &str,
        ) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _conversation_id: &str) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
            if self
                .conversations
                .iter()
                .any(|chat| chat.id == conversation_id)
            {
                self.latest_at
            } else {
                None
            }
        }

        fn supplied_conversation_image(&self, conversation_id: &str) -> Option<String> {
            if self
                .conversations
                .iter()
                .any(|chat| chat.id == conversation_id)
            {
                self.image.clone()
            } else {
                None
            }
        }
    }

    #[test]
    fn chat_list_row_keeps_the_account_badge_and_direct_participant_email() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let ada = ConversationSummary {
            id: "ada".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 1,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        };
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org,
            conversations: vec![ada],
            image: None,
            latest_at: None,
        }));
        hub.refresh_live_inbox();

        let row = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(row.account_badge, "Arbeit");
        assert_eq!(
            row.direct_participant_email.as_deref(),
            Some("ada@example.com")
        );
        assert_eq!(row.preview, "Ship the hub");
    }

    #[test]
    fn chat_list_puts_the_most_recent_conversation_first() {
        let org = AccountId("teams:org:1".into());
        let personal = AccountId("teams:personal:1".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: org.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let summary =
            |id: &str, account_id: &AccountId, context, title: &str| ConversationSummary {
                id: id.into(),
                account_id: account_id.clone(),
                context,
                kind: ConversationKind::Direct,
                title: title.into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            };
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![summary("ada", &org, ContextKind::Work, "Ada Lovelace")],
            image: None,
            latest_at: Some(100),
        }));
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: personal.clone(),
            conversations: vec![summary("zed", &personal, ContextKind::Personal, "Zed Shaw")],
            image: None,
            latest_at: Some(200),
        }));
        hub.refresh_live_inbox();

        let titles: Vec<&str> = hub
            .visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect();
        assert_eq!(titles, vec!["Zed Shaw", "Ada Lovelace"]);
    }

    #[test]
    fn chats_list_keeps_direct_and_bot_only() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let account = AccountId("work".into());
        let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
            id: id.into(),
            account_id: account.clone(),
            context: ContextKind::Work,
            kind,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.cached_conversations
            .push(row("ada", ConversationKind::Direct, "Ada"));
        hub.cached_conversations
            .push(row("bot", ConversationKind::Bot, "Deploy bot"));
        hub.cached_conversations
            .push(row("fam", ConversationKind::Group, "Family"));
        hub.cached_conversations
            .push(row("meet", ConversationKind::MeetingChat, "Sprint"));

        let titles: Vec<String> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(titles, vec!["Ada".to_string(), "Deploy bot".to_string()]);
    }

    #[test]
    fn groups_list_keeps_group_and_meeting_chat_only() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let account = AccountId("work".into());
        let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
            id: id.into(),
            account_id: account.clone(),
            context: ContextKind::Work,
            kind,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.cached_conversations
            .push(row("ada", ConversationKind::Direct, "Ada"));
        hub.cached_conversations
            .push(row("bot", ConversationKind::Bot, "Deploy bot"));
        hub.cached_conversations
            .push(row("fam", ConversationKind::Group, "Family"));
        hub.cached_conversations
            .push(row("meet", ConversationKind::MeetingChat, "Sprint"));

        let titles: Vec<String> = hub
            .group_list_rows()
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(titles, vec!["Family".to_string(), "Sprint".to_string()]);
    }

    #[test]
    fn channels_list_shows_title_account_badge_latest_line_and_unread() {
        let work = AccountId("work".into());
        let personal = AccountId("personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: work,
            title: "Ops".into(),
            unread_count: 4,
            latest_line: "Deploy landed".into(),
        });
        hub.cached_channels.push(ChannelSummary {
            id: "family".into(),
            account_id: personal,
            title: "Family".into(),
            unread_count: 9,
            latest_line: "Dinner".into(),
        });
        hub.set_context_filter(ContextFilter::Work);

        let shown: Vec<(String, String, String, u32)> = hub
            .channel_list_rows()
            .into_iter()
            .map(|row| {
                (
                    row.title,
                    row.account_badge,
                    row.latest_line,
                    row.unread_count,
                )
            })
            .collect();
        assert_eq!(
            shown,
            vec![(
                "Ops".to_string(),
                "Arbeit".to_string(),
                "Deploy landed".to_string(),
                4
            )]
        );
    }

    #[test]
    fn chats_and_groups_omit_channel_rows() {
        let account = AccountId("work".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: account.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
            id: id.into(),
            account_id: account.clone(),
            context: ContextKind::Work,
            kind,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.cached_conversations
            .push(row("ada", ConversationKind::Direct, "Ada"));
        hub.cached_conversations
            .push(row("fam", ConversationKind::Group, "Family"));
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: account,
            title: "Ops".into(),
            unread_count: 2,
            latest_line: "Deploy landed".into(),
        });

        let chats: Vec<String> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.title)
            .collect();
        let groups: Vec<String> = hub
            .group_list_rows()
            .into_iter()
            .map(|row| row.title)
            .collect();
        assert_eq!(chats, vec!["Ada".to_string()]);
        assert_eq!(groups, vec!["Family".to_string()]);
    }

    #[test]
    fn active_icon_restores_its_last_opened_row_and_hides_it_on_the_other_icons() {
        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let conversation = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
            id: id.into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected_with_channels(
                org.clone(),
                vec![
                    conversation("ada", ConversationKind::Direct, "Ada"),
                    conversation("fam", ConversationKind::Group, "Family"),
                ],
                vec![ChannelSummary {
                    id: "ops".into(),
                    account_id: org,
                    title: "Ops".into(),
                    unread_count: 0,
                    latest_line: String::new(),
                }],
            )
            .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "from ada")], 1)
            .with_conversation_messages("fam", vec![ChatLine::plain("m-fam", "from family")], 2)
            .with_conversation_messages(
                "ops",
                vec![ChatLine::plain("m-ops", "from ops")],
                3,
            ),
        );
        hub.refresh_live_inbox();

        let stream = |hub: &HubController| {
            hub.open_thread()
                .and_then(|open| open.lines.first())
                .map(|line| line.body.clone())
        };

        hub.set_section(HubSection::Chats);
        hub.open_conversation("ada").expect("open Direct");
        assert_eq!(stream(&hub).as_deref(), Some("from ada"));

        hub.set_section(HubSection::Groups);
        assert_eq!(stream(&hub), None);

        hub.open_conversation("fam").expect("open Group");
        assert_eq!(stream(&hub).as_deref(), Some("from family"));

        hub.set_section(HubSection::Channels);
        assert_eq!(stream(&hub), None);

        hub.open_channel("ops").expect("open Channel");
        assert_eq!(stream(&hub).as_deref(), Some("from ops"));

        hub.set_section(HubSection::Chats);
        assert_eq!(stream(&hub).as_deref(), Some("from ada"));

        hub.set_section(HubSection::Groups);
        assert_eq!(stream(&hub).as_deref(), Some("from family"));

        hub.set_section(HubSection::Channels);
        assert_eq!(stream(&hub).as_deref(), Some("from ops"));
    }

    #[test]
    fn the_hub_keeps_each_icons_open_on_the_stream() {
        let org = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let conversation = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
            id: id.into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![
                    conversation("ada", ConversationKind::Direct, "Ada"),
                    conversation("fam", ConversationKind::Group, "Family"),
                ],
            )
            .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "from ada")], 1)
            .with_conversation_messages(
                "fam",
                vec![ChatLine::plain("m-fam", "from family")],
                2,
            ),
        );
        hub.refresh_live_inbox();
        hub.set_section(HubSection::Chats);
        hub.open_conversation("ada").expect("open Direct");
        hub.set_section(HubSection::Groups);
        hub.open_conversation("fam").expect("open Group");

        hub.set_section(HubSection::Chats);
        assert_eq!(hub.conversation_stream().open_id(), Some("ada"));
        hub.set_section(HubSection::Groups);
        assert_eq!(hub.conversation_stream().open_id(), Some("fam"));
    }

    #[test]
    fn chats_and_groups_keep_separate_triage_and_channels_keep_a_filter_without_triage() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let row = |id: &str, kind: ConversationKind, title: &str, unread: u32, latest: &str| {
            ConversationSummary {
                id: id.into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind,
                title: title.into(),
                unread_count: unread,
                latest_line: latest.into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }
        };
        hub.cached_conversations = vec![
            row("ada", ConversationKind::Direct, "Ada", 2, "@joe ship"),
            row("ben", ConversationKind::Direct, "Ben", 0, "hello"),
            row("fam", ConversationKind::Group, "Family", 4, "@joe dinner"),
            row("quiet", ConversationKind::Group, "Quiet", 0, "ok"),
        ];
        hub.cached_channels = vec![
            ChannelSummary {
                id: "ops".into(),
                account_id: work.clone(),
                title: "Ops".into(),
                unread_count: 1,
                latest_line: "Deploy".into(),
            },
            ChannelSummary {
                id: "random".into(),
                account_id: work,
                title: "Random".into(),
                unread_count: 0,
                latest_line: "Noise".into(),
            },
        ];

        hub.set_section(HubSection::Chats);
        hub.set_chat_filter_query("ada");
        hub.set_chat_triage_tab(ChatTriageTab::Unread);
        assert!(hub.list_shows_triage());
        assert_eq!(
            hub.chat_triage_counts(),
            ChatTriageCounts {
                all: 1,
                unread: 1,
                mentions: 1,
            }
        );
        assert_eq!(
            hub.chat_list_rows()
                .into_iter()
                .map(|row| row.conversation_id)
                .collect::<Vec<_>>(),
            vec!["ada".to_string()]
        );

        hub.set_section(HubSection::Groups);
        assert!(hub.list_shows_triage());
        assert_eq!(hub.chat_filter_query(), "");
        assert_eq!(hub.chat_triage_tab(), ChatTriageTab::All);
        assert_eq!(
            hub.chat_triage_counts(),
            ChatTriageCounts {
                all: 2,
                unread: 1,
                mentions: 1,
            }
        );
        hub.set_chat_filter_query("qui");
        hub.set_chat_triage_tab(ChatTriageTab::Mentions);
        assert_eq!(
            hub.chat_triage_counts(),
            ChatTriageCounts {
                all: 1,
                unread: 0,
                mentions: 0,
            }
        );

        hub.set_section(HubSection::Channels);
        assert!(!hub.list_shows_triage());
        assert_eq!(hub.chat_filter_query(), "");
        hub.set_chat_filter_query("ops");
        hub.set_chat_triage_tab(ChatTriageTab::Mentions);
        assert_eq!(
            hub.channel_list_rows()
                .into_iter()
                .map(|row| row.channel_id)
                .collect::<Vec<_>>(),
            vec!["ops".to_string()]
        );

        hub.set_section(HubSection::Chats);
        assert!(hub.list_shows_triage());
        assert_eq!(hub.chat_filter_query(), "ada");
        assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Unread);
        assert_eq!(
            hub.chat_list_rows()
                .into_iter()
                .map(|row| row.conversation_id)
                .collect::<Vec<_>>(),
            vec!["ada".to_string()]
        );

        hub.set_section(HubSection::Groups);
        assert_eq!(hub.chat_filter_query(), "qui");
        assert_eq!(hub.chat_triage_tab(), ChatTriageTab::Mentions);

        hub.set_section(HubSection::Channels);
        assert!(!hub.list_shows_triage());
        assert_eq!(hub.chat_filter_query(), "ops");
        assert_eq!(hub.chat_triage_tab(), ChatTriageTab::All);
    }

    #[test]
    fn list_heading_and_filter_placeholder_name_the_active_icon() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        hub.set_section(HubSection::Chats);
        assert_eq!(hub.list_pane_heading(), "Chats");
        assert_eq!(hub.list_filter_placeholder(), "Chats filtern…");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.list_pane_heading(), "Chats");
        assert_eq!(hub.list_filter_placeholder(), "Filter chats…");

        hub.set_section(HubSection::Groups);
        assert_eq!(hub.list_pane_heading(), "Groups");
        assert_eq!(hub.list_filter_placeholder(), "Filter groups…");

        hub.set_interface_language(InterfaceLanguage::German)
            .expect("german");
        assert_eq!(hub.list_pane_heading(), "Gruppen");
        assert_eq!(hub.list_filter_placeholder(), "Gruppen filtern…");

        hub.set_section(HubSection::Channels);
        assert_eq!(hub.list_pane_heading(), "Kanäle");
        assert_eq!(hub.list_filter_placeholder(), "Kanäle filtern…");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.list_pane_heading(), "Channels");
        assert_eq!(hub.list_filter_placeholder(), "Filter channels…");
    }

    #[test]
    fn the_hub_prepares_the_open_stream_with_the_title_and_the_code_block() {
        let work = AccountId("teams-org".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let mut line = ChatLine::plain("m-ada", "see");
        line.parts.push(xbabel_core::MessagePart::CodeBlock {
            source: "fn main() {}".into(),
            language: Some("rust".into()),
        });
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                work.clone(),
                vec![ConversationSummary {
                    id: "ada".into(),
                    account_id: work,
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 1,
                    latest_line: "see".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages("ada", vec![line], 1),
        );
        hub.refresh_live_inbox();
        hub.set_section(HubSection::Chats);
        hub.open_conversation("ada").expect("open");

        let prepared = hub.prepared_stream().expect("prepared stream");
        assert_eq!(prepared.title, "Ada");
        assert_eq!(prepared.messages.len(), 1);
        assert_eq!(prepared.messages[0].body, "see");
        match &prepared.messages[0].parts[..] {
            [xbabel_core::MessagePart::CodeBlock { source, language }] => {
                assert_eq!(source, "fn main() {}");
                assert_eq!(language.as_deref(), Some("rust"));
            }
            other => panic!("code block was not on the message: {other:?}"),
        }
    }

    #[test]
    fn context_change_hides_a_remembered_row_until_the_context_includes_it() {
        let work = AccountId("teams-org".into());
        let personal = AccountId("teams-home".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                work.clone(),
                vec![ConversationSummary {
                    id: "ada".into(),
                    account_id: work,
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 1,
                    latest_line: "from ada".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages(
                "ada",
                vec![ChatLine::plain("m-ada", "from ada")],
                1,
            ),
        );
        hub.refresh_live_inbox();
        hub.set_section(HubSection::Chats);
        hub.open_conversation("ada").expect("open Direct");
        assert_eq!(
            hub.open_thread()
                .and_then(|open| open.lines.first())
                .map(|line| line.body.as_str()),
            Some("from ada")
        );

        hub.set_context_filter(ContextFilter::Personal);
        assert!(
            hub.chat_list_rows()
                .iter()
                .all(|row| row.conversation_id != "ada")
        );
        assert!(hub.open_thread().is_none());

        hub.set_context_filter(ContextFilter::Work);
        assert_eq!(
            hub.open_thread()
                .and_then(|open| open.lines.first())
                .map(|line| line.body.as_str()),
            Some("from ada")
        );
        assert!(
            hub.chat_list_rows()
                .iter()
                .any(|row| row.conversation_id == "ada")
        );
    }

    #[test]
    fn chat_list_row_marks_a_meeting_chat() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "19:meet@thread.v2".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::MeetingChat,
                title: "Sprint".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            image: None,
            latest_at: None,
        }));
        hub.refresh_live_inbox();

        let row = hub.group_list_rows().into_iter().next().expect("row");
        assert_eq!(row.meeting_label.as_deref(), Some("Meeting"));
    }

    #[test]
    fn chat_list_row_exposes_initials_from_the_title() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            image: None,
            latest_at: None,
        }));
        hub.refresh_live_inbox();

        let row = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(row.initials, "AL");
    }

    #[test]
    fn chat_list_row_has_no_image_when_the_provider_supplied_none() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            image: None,
            latest_at: None,
        }));
        hub.refresh_live_inbox();

        let row = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(row.image, None);
    }

    #[test]
    fn chat_list_row_exposes_an_image_the_provider_already_supplied() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Group,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            image: Some("https://cdn.example/ada.png".into()),
            latest_at: None,
        }));
        hub.refresh_live_inbox();

        let row = hub.group_list_rows().into_iter().next().expect("row");
        assert_eq!(row.image.as_deref(), Some("https://cdn.example/ada.png"));
    }

    #[test]
    fn chat_list_row_previews_a_code_block_by_its_language_name() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let raw = "```rust\nfn main() {}\n```\n";
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: raw.into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("ada@example.com".into()),
                direct_participant_id: None,
            }],
            image: None,
            latest_at: None,
        }));
        hub.refresh_live_inbox();

        let row = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(row.preview, "rust");
    }

    #[test]
    fn chat_list_row_previews_a_code_block_without_a_language_as_the_catalog_label() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let raw = "```\nprint(1)\n```\n";
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: raw.into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
            image: None,
            latest_at: None,
        }));
        hub.refresh_live_inbox();

        let row = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(row.preview, "Codeblock");
        assert!(!row.preview.contains("print(1)"));
        assert!(!row.preview.contains("```"));
    }

    #[test]
    fn chat_list_row_exposes_the_time_of_the_latest_message() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let at = chrono::Local
            .with_ymd_and_hms(2026, 3, 14, 14, 5, 0)
            .single()
            .expect("14:05 local");
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("ada@example.com".into()),
                direct_participant_id: None,
            }],
            image: None,
            latest_at: Some(at.timestamp()),
        }));
        hub.refresh_live_inbox();

        let row = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(row.time, "14:05");
    }

    #[test]
    fn switching_interface_language_changes_the_code_label_and_keeps_badge_email_and_time() {
        let org = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: org.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let at = chrono::Local
            .with_ymd_and_hms(2026, 3, 14, 14, 5, 0)
            .single()
            .expect("14:05 local");
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: org.clone(),
            conversations: vec![ConversationSummary {
                id: "ada".into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "```\nprint(1)\n```\n".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("ada@example.com".into()),
                direct_participant_id: None,
            }],
            image: None,
            latest_at: Some(at.timestamp()),
        }));
        hub.refresh_live_inbox();

        let german = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(german.preview, "Codeblock");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let english = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(english.preview, "Code block");
        assert_eq!(english.account_badge, "Arbeit");
        assert_eq!(
            english.direct_participant_email.as_deref(),
            Some("ada@example.com")
        );
        assert_eq!(english.time, "14:05");
    }

    #[test]
    fn a_ringing_call_plays_the_built_in_ringtone_on_the_saved_speaker() {
        use xbabel_core::{DeviceChoice, SipTransport};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.receive_incoming_call(&account_id, 10);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );
        let ringtone = hub.call_ringtone().expect("ringtone while ringing");
        assert_eq!(ringtone.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(
            ringtone.samples,
            &[0, 8_000, 16_000, 8_000, 0, -8_000, -16_000, -8_000]
        );
    }

    #[test]
    fn poll_queues_the_built_in_ringtone_for_the_saved_speaker_while_ringing() {
        use xbabel_core::{DeviceChoice, SipTransport};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        hub.receive_incoming_call(&account_id, 10);
        assert!(hub.queued_call_ringtone().is_none());
        hub.poll_calls(10);
        let queued = hub.queued_call_ringtone().expect("queued tone");
        assert_eq!(queued.speaker, DeviceChoice::Device("spk-usb".into()));
        assert_eq!(
            queued.samples,
            &[0, 8_000, 16_000, 8_000, 0, -8_000, -16_000, -8_000]
        );
    }

    #[test]
    fn ringtone_stays_silent_when_the_notification_sound_is_off() {
        use xbabel_core::{DeviceChoice, SipTransport};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.set_hub_call_speaker(DeviceChoice::Device("spk-usb".into()))
            .expect("save speaker");
        let work = hub.config().work_quiet_hours.clone();
        let personal = hub.config().personal_quiet_hours.clone();
        hub.set_hub_notification_sound(false).expect("sound off");
        hub.receive_incoming_call(&account_id, 10);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );
        assert!(hub.call_ringtone().is_none());
        assert_eq!(hub.config().work_quiet_hours, work);
        assert_eq!(hub.config().personal_quiet_hours, personal);
        assert_eq!(
            hub.hub_call_devices().speaker,
            DeviceChoice::Device("spk-usb".into())
        );
    }

    #[test]
    fn ringtone_stays_silent_when_quiet_hours_apply() {
        use xbabel_core::SipTransport;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        assert!(hub.hub_notification_sound());
        hub.receive_incoming_call(&account_id, 22);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );
        assert!(hub.call_ringtone().is_none());
        assert!(hub.hub_notification_sound());
    }

    #[test]
    fn mute_answer_and_hangup_still_dispatch_while_the_ringtone_is_silent() {
        use xbabel_core::{HotkeyId, SipTransport};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        hub.set_hub_notification_sound(false).expect("sound off");
        hub.receive_incoming_call(&account_id, 10);
        assert!(hub.call_ringtone().is_none());

        hub.dispatch_hotkey(HotkeyId::Mute)
            .expect("mute while ringing");
        assert!(hub.is_call_muted());

        hub.dispatch_hotkey(HotkeyId::Answer)
            .expect("answer while ringing");
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
        assert!(hub.call_ringtone().is_none());

        hub.dispatch_hotkey(HotkeyId::Hangup)
            .expect("hangup while active");
        assert!(hub.call_banner().is_none());
        assert!(hub.call_ringtone().is_none());
    }

    #[test]
    fn chat_triage_tabs_filter_by_unread_and_mentions_with_live_counts() {
        let work = AccountId("teams:org:1".into());
        let personal = AccountId("matrix:home:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations = vec![
            ConversationSummary {
                id: "c1".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Anna Berg".into(),
                unread_count: 2,
                latest_line: "@joe bitte prüfen".into(),
                latest_from_self: false,
                presence: Some(PresenceStatus::Available),
                direct_participant_email: Some("anna@acme.test".into()),
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "c2".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ben Klein".into(),
                unread_count: 1,
                latest_line: "Mail an ben@acme.test raus".into(),
                latest_from_self: false,
                presence: Some(PresenceStatus::Busy),
                direct_participant_email: Some("ben@acme.test".into()),
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "c3".into(),
                account_id: personal,
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Clara Privat".into(),
                unread_count: 0,
                latest_line: "Bis heute Abend".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
        ];

        assert_eq!(hub.chat_triage_tab(), ChatTriageTab::All);
        assert_eq!(
            hub.chat_triage_counts(),
            ChatTriageCounts {
                all: 3,
                unread: 2,
                mentions: 1,
            }
        );

        hub.set_chat_triage_tab(ChatTriageTab::Unread);
        let unread_ids: Vec<String> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.conversation_id)
            .collect();
        assert_eq!(unread_ids, vec!["c1", "c2"]);

        hub.set_chat_triage_tab(ChatTriageTab::Mentions);
        let mention_ids: Vec<String> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.conversation_id)
            .collect();
        assert_eq!(mention_ids, vec!["c1"]);

        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(
            hub.chat_triage_counts(),
            ChatTriageCounts {
                all: 1,
                unread: 0,
                mentions: 0,
            }
        );
    }

    #[test]
    fn chat_inline_filter_query_narrows_rows_and_triage_counts() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations = vec![
            ConversationSummary {
                id: "c1".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Anna Berg".into(),
                unread_count: 2,
                latest_line: "@joe Release-Checklist fertig".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("anna@acme.test".into()),
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "c2".into(),
                account_id: work,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ben Klein".into(),
                unread_count: 1,
                latest_line: "Kaffee um 14 Uhr?".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: Some("ben@acme.test".into()),
                direct_participant_id: None,
            },
        ];

        hub.set_chat_filter_query("  anna ");
        assert_eq!(hub.chat_filter_query(), "  anna ");
        assert_eq!(
            hub.chat_triage_counts(),
            ChatTriageCounts {
                all: 1,
                unread: 1,
                mentions: 1,
            }
        );
        let ids: Vec<String> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.conversation_id)
            .collect();
        assert_eq!(ids, vec!["c1"]);

        hub.set_chat_filter_query("kaffee");
        let ids: Vec<String> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.conversation_id)
            .collect();
        assert_eq!(ids, vec!["c2"]);
    }

    #[test]
    fn chat_jk_stepping_moves_selection_and_wraps_over_filtered_list() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);
        hub.cached_conversations = vec![
            ConversationSummary {
                id: "c1".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Anna".into(),
                unread_count: 1,
                latest_line: "Hallo".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "c2".into(),
                account_id: work.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ben".into(),
                unread_count: 0,
                latest_line: "Read".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
            ConversationSummary {
                id: "c3".into(),
                account_id: work,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Clara".into(),
                unread_count: 2,
                latest_line: "Neu".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            },
        ];

        hub.set_chat_triage_tab(ChatTriageTab::Unread);
        assert_eq!(hub.selected_conversation_id(), None);

        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("c1"));

        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("c3"));

        // Wraps from end back to start.
        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("c1"));

        // Wraps from start back to end.
        assert!(hub.step_chat_selection_by_key("k", false));
        assert_eq!(hub.selected_conversation_id(), Some("c3"));
    }

    #[test]
    fn chat_jk_stepping_is_noop_when_empty_or_text_input_focused() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);

        // Empty list is a no-op.
        assert!(!hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), None);

        // With a conversation, focused text input or non-Chats section is ignored.
        hub.cached_conversations.push(ConversationSummary {
            id: "c1".into(),
            account_id: AccountId("teams:org:1".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Anna".into(),
            unread_count: 0,
            latest_line: "Hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        assert!(!hub.step_chat_selection_by_key("j", true));
        assert_eq!(hub.selected_conversation_id(), None);

        hub.set_section(HubSection::Today);
        assert!(!hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), None);
    }

    #[test]
    fn j_and_k_move_the_groups_list_and_skip_a_direct() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
            id: id.into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.cached_conversations
            .push(row("ada", ConversationKind::Direct, "Ada"));
        hub.cached_conversations
            .push(row("fam", ConversationKind::Group, "Family"));
        hub.cached_conversations
            .push(row("ops", ConversationKind::Group, "Ops"));
        hub.set_section(HubSection::Groups);

        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("fam"));

        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("ops"));

        assert!(hub.step_chat_selection_by_key("k", false));
        assert_eq!(hub.selected_conversation_id(), Some("fam"));
    }

    #[test]
    fn j_and_k_move_channel_rows() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "ada".into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.cached_channels.push(ChannelSummary {
            id: "general".into(),
            account_id: work.clone(),
            title: "General".into(),
            unread_count: 1,
            latest_line: "Hello".into(),
        });
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: work,
            title: "Ops".into(),
            unread_count: 0,
            latest_line: "Deploy".into(),
        });
        hub.set_section(HubSection::Channels);

        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("general"));
        let marked: Vec<bool> = hub
            .channel_list_rows()
            .into_iter()
            .map(|row| row.selected)
            .collect();
        assert_eq!(marked, vec![true, false]);

        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("ops"));

        assert!(hub.step_chat_selection_by_key("k", false));
        assert_eq!(hub.selected_conversation_id(), Some("general"));
    }

    #[test]
    fn opening_a_channel_selects_that_row_for_j_and_k() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let channel = |id: &str, title: &str| ChannelSummary {
            id: id.into(),
            account_id: work.clone(),
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
        };
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected_with_channels(
                work.clone(),
                vec![ConversationSummary {
                    id: "ada".into(),
                    account_id: work.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: String::new(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
                vec![
                    channel("general", "General"),
                    channel("ops", "Ops"),
                    channel("random", "Random"),
                ],
            )
            .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "hi")], 1)
            .with_conversation_messages(
                "ops",
                vec![ChatLine::plain("m-ops", "notes")],
                2,
            ),
        );
        hub.refresh_live_inbox();
        hub.set_section(HubSection::Chats);
        hub.open_conversation("ada").expect("select a Conversation");
        hub.set_section(HubSection::Channels);
        hub.open_channel("ops").expect("open Ops");

        assert!(hub.step_chat_selection_by_key("j", false));
        assert_eq!(hub.selected_conversation_id(), Some("random"));
    }

    #[test]
    fn chat_list_row_exposes_provider_micro_icon_presence_unread_and_selected_state() {
        let slack = AccountId("slack:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: slack.clone(),
                display_name: "Acme Slack".into(),
                provider: ProviderKind::Slack,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);
        hub.cached_conversations.push(ConversationSummary {
            id: "slack-dm".into(),
            account_id: slack,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara Vance".into(),
            unread_count: 3,
            latest_line: "@joe Deploy läuft".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::Available),
            direct_participant_email: Some("mara@acme.test".into()),
            direct_participant_id: None,
        });
        assert!(hub.step_chat_selection_by_key("j", false));

        let row = hub.chat_list_rows().into_iter().next().expect("row");
        assert_eq!(row.title, "Mara Vance");
        assert_eq!(row.provider, ProviderKind::Slack);
        assert_eq!(
            row.provider_micro_icon,
            crate::surface::provider_micro_icon(&ProviderKind::Slack)
        );
        assert_eq!(row.presence, Some(PresenceStatus::Available));
        assert_eq!(row.unread_count, 3);
        assert!(row.mentioned);
        assert!(row.selected);
    }

    #[test]
    fn pro_stream_groups_consecutive_same_author_messages() {
        let acct = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: acct.clone(),
                display_name: "Joe Meier".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "19:mara".into(),
            account_id: acct,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara Vance".into(),
            unread_count: 0,
            latest_line: "ok".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: vec![
                ChatLine::plain("1", "Erste Nachricht"),
                ChatLine::plain("2", "Zweite Nachricht von Mara"),
                ChatLine::plain("3", "Meine Antwort").with_from_self(true),
                ChatLine::plain("4", "Noch ein Nachtrag").with_from_self(true),
            ],
        });

        let stream = hub.open_pro_stream_messages();
        assert_eq!(stream.len(), 4);
        assert!(!stream[0].from_self);
        assert!(!stream[0].grouped);
        assert_eq!(stream[0].author_label, "Mara Vance");
        assert_eq!(stream[0].initials, "MV");

        assert!(!stream[1].from_self);
        assert!(stream[1].grouped);

        assert!(stream[2].from_self);
        assert!(!stream[2].grouped);
        assert_eq!(stream[2].author_label, "Joe Meier");
        assert_eq!(stream[2].initials, "JM");

        assert!(stream[3].from_self);
        assert!(stream[3].grouped);
    }

    #[test]
    fn open_composer_identity_formats_account_and_provider_for_active_conversation() {
        let acct = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: acct.clone(),
                display_name: "joe@acme.example.com".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert_eq!(hub.open_composer_identity(), None);

        hub.cached_conversations.push(ConversationSummary {
            id: "19:mara".into(),
            account_id: acct,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara Vance".into(),
            unread_count: 0,
            latest_line: "ok".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: Vec::new(),
        });

        let de = hub.open_composer_identity().expect("de identity");
        assert_eq!(de.prefix, "Antworten als");
        assert_eq!(de.account_provider, "joe@acme.example.com · Teams Org");
        assert_eq!(de.full_label, "Antworten als joe@acme.example.com · Teams Org");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let en = hub.open_composer_identity().expect("en identity");
        assert_eq!(en.prefix, "Reply as");
        assert_eq!(en.account_provider, "joe@acme.example.com · Teams Org");
        assert_eq!(en.full_label, "Reply as joe@acme.example.com · Teams Org");
    }

    #[test]
    fn open_composer_identity_resolves_non_teams_slack_provider() {
        let slack_acct = AccountId("slack:1".into());
        let config = HubConfig {
            slack_accounts: vec![xbabel_core::SlackAccountConfig {
                id: "src-slack-1".into(),
                account_id: slack_acct.clone(),
                context: ContextKind::Work,
                name: "KMU-Hub".into(),
                enabled: true,
                team_id: "T123".into(),
                team_name: "KMU-Hub".into(),
                user_id: "U123".into(),
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "slack:C123".into(),
            account_id: slack_acct,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara Vance".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::InCall),
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "slack:C123".into(),
            lines: Vec::new(),
        });

        let identity = hub.open_composer_identity().expect("slack identity");
        assert_eq!(identity.account_provider, "slack:1 · Slack");
        assert_eq!(identity.full_label, "Antworten als slack:1 · Slack");

        let inspector = hub
            .open_context_inspector(1_764_871_440)
            .expect("inspector");
        assert_eq!(inspector.subtitle, "slack:1 · Slack");
    }

    #[test]
    fn open_context_inspector_uses_canonical_call_presence_label() {
        let acct = AccountId("teams:org:1".into());
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "19:mara".into(),
            account_id: acct,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara Lindner".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::InCall),
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: Vec::new(),
        });

        let de = hub.open_context_inspector(1_764_871_440).expect("de");
        assert_eq!(de.presence_label, "Im Call");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let en = hub.open_context_inspector(1_764_871_440).expect("en");
        assert_eq!(en.presence_label, "In Call");
    }

    #[test]
    fn open_conversation_inline_draft_surfaces_and_applies_without_sending() {
        use xbabel_core::{DraftProposal, DraftProposalKind};
        use xbabel_store::DraftStore;

        let acct = AccountId("teams:org:1".into());
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .create_draft(&DraftProposal {
                id: "draft-inline-1".into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: acct,
                conversation_id: Some("19:mara".into()),
                body: "Klingt gut, ich schaue mir den PR um 14:00 an.".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("create draft");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: Vec::new(),
        });

        let inline = hub
            .open_conversation_inline_draft()
            .expect("inline draft for open conversation");
        assert_eq!(inline.draft_id, "draft-inline-1");
        assert_eq!(
            inline.body,
            "Klingt gut, ich schaue mir den PR um 14:00 an."
        );

        let applied = hub
            .apply_inline_conversation_draft(&inline.draft_id)
            .expect("apply draft");
        assert_eq!(applied, "Klingt gut, ich schaue mir den PR um 14:00 an.");
        assert_eq!(hub.open_conversation_inline_draft(), None);
        // Never auto-sends: thread lines remain empty.
        assert!(hub.open_thread().expect("open").lines.is_empty());
        // Prefill is staged for the composer.
        let prefill = hub.take_composer_prefill().expect("prefill");
        assert_eq!(prefill.body, applied);
    }

    #[test]
    fn dismissing_inline_conversation_draft_removes_it_without_prefill() {
        use xbabel_core::{DraftProposal, DraftProposalKind};
        use xbabel_store::DraftStore;

        let acct = AccountId("teams:org:1".into());
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .create_draft(&DraftProposal {
                id: "draft-inline-dismiss".into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: acct,
                conversation_id: Some("19:mara".into()),
                body: "Bitte verwerfen".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("create draft");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: Vec::new(),
        });

        assert!(hub.open_conversation_inline_draft().is_some());
        hub.dismiss_inline_conversation_draft("draft-inline-dismiss")
            .expect("dismiss");
        assert_eq!(hub.open_conversation_inline_draft(), None);
        assert!(hub.take_composer_prefill().is_none());
    }

    #[test]
    fn context_inspector_toggles_via_action_and_ctrl_dot_shortcut() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);

        assert!(hub.context_inspector_open());
        assert!(!hub.toggle_context_inspector());
        assert!(!hub.context_inspector_open());

        assert!(hub.handle_context_inspector_shortcut(true, "."));
        assert!(hub.context_inspector_open());

        assert!(!hub.handle_context_inspector_shortcut(false, "."));
        assert!(!hub.handle_context_inspector_shortcut(true, "k"));
        assert!(hub.context_inspector_open());

        hub.set_section(HubSection::Calendar);
        assert!(!hub.handle_context_inspector_shortcut(true, "."));
        assert!(hub.context_inspector_open());
    }

    #[test]
    fn ctrl_dot_follows_an_open_group() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Groups);
        hub.open_thread = Some(OpenThread {
            conversation_id: "fam".into(),
            lines: Vec::new(),
        });

        assert!(hub.context_inspector_open());
        assert!(hub.handle_context_inspector_shortcut(true, "."));
        assert!(!hub.context_inspector_open());
    }

    #[test]
    fn ctrl_dot_follows_an_open_channel() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Channels);
        hub.open_thread = Some(OpenThread {
            conversation_id: "ops".into(),
            lines: Vec::new(),
        });

        assert!(hub.context_inspector_open());
        assert!(hub.handle_context_inspector_shortcut(true, "."));
        assert!(!hub.context_inspector_open());
    }

    #[test]
    fn person_card_follows_an_open_channel() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: work,
            title: "Ops".into(),
            unread_count: 0,
            latest_line: "Deploy".into(),
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "ops".into(),
            lines: Vec::new(),
        });
        hub.set_section(HubSection::Channels);

        hub.open_person_sheet_for_open_conversation(1_700_000_000);

        let card = hub.person_sheet().expect("person card");
        assert_eq!(card.display_name, "Ops");
    }

    #[test]
    fn older_chats_line_shows_on_groups_and_stays_off_channels() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.older_pages_pending
            .insert(AccountId("teams-org".into()));

        hub.set_section(HubSection::Chats);
        assert_eq!(
            hub.older_chats_label(),
            Some("Ältere Chats werden geladen…")
        );
        hub.set_section(HubSection::Groups);
        assert_eq!(
            hub.older_chats_label(),
            Some("Ältere Chats werden geladen…")
        );
        hub.set_section(HubSection::Channels);
        assert_eq!(hub.older_chats_label(), None);
    }

    #[test]
    fn compact_call_bar_shows_on_groups_while_dialing() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.call.call_banner = Some(CallBanner {
            account_id: work,
            state: xbabel_core::CallState::Dialing,
        });
        hub.set_section(HubSection::Groups);

        let bar = hub.compact_active_call_bar().expect("compact bar");
        assert_eq!(bar.state, xbabel_core::CallState::Dialing);
    }

    #[test]
    fn compact_call_bar_shows_on_channels_while_connected() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.call.call_banner = Some(CallBanner {
            account_id: work,
            state: xbabel_core::CallState::Connected,
        });
        hub.set_section(HubSection::Channels);

        let bar = hub.compact_active_call_bar().expect("compact bar");
        assert_eq!(bar.state, xbabel_core::CallState::Connected);
    }

    #[test]
    fn j_and_k_ignore_a_focused_input_and_an_empty_channel_list() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.cached_conversations.push(ConversationSummary {
            id: "fam".into(),
            account_id: work,
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Family".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
        hub.set_section(HubSection::Groups);
        assert!(!hub.step_chat_selection_by_key("j", true));
        assert_eq!(hub.selected_conversation_id(), None);

        hub.set_section(HubSection::Channels);
        assert!(!hub.step_chat_selection_by_key("k", false));
        assert_eq!(hub.selected_conversation_id(), None);
    }

    #[test]
    fn context_inspector_withholds_call_on_a_group() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let row = |id: &str, kind: ConversationKind| ConversationSummary {
            id: id.into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind,
            title: id.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected_with_channels(
                work.clone(),
                vec![
                    row("ada", ConversationKind::Direct),
                    row("fam", ConversationKind::Group),
                    row("meet", ConversationKind::MeetingChat),
                ],
                vec![ChannelSummary {
                    id: "ops".into(),
                    account_id: work.clone(),
                    title: "Ops".into(),
                    unread_count: 0,
                    latest_line: String::new(),
                }],
            )
            .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "hi")], 1)
            .with_conversation_messages("fam", vec![ChatLine::plain("m-fam", "hi")], 2)
            .with_conversation_messages("meet", vec![ChatLine::plain("m-meet", "hi")], 3)
            .with_conversation_messages("ops", vec![ChatLine::plain("m-ops", "hi")], 4),
        );
        hub.refresh_live_inbox();
        hub.set_section(HubSection::Groups);
        hub.open_conversation("fam").expect("open Group");
        let group = hub
            .open_context_inspector(1_700_000_000)
            .expect("inspector");
        assert!(!group.can_call);
        assert!(!hub.can_place_call("fam"));

        hub.open_conversation("meet").expect("open MeetingChat");
        let meeting = hub
            .open_context_inspector(1_700_000_000)
            .expect("inspector");
        assert!(!meeting.can_call);
        assert!(!hub.can_place_call("meet"));

        hub.set_section(HubSection::Channels);
        hub.open_channel("ops").expect("open Channel");
        let channel = hub
            .open_context_inspector(1_700_000_000)
            .expect("inspector");
        assert!(!channel.can_call);
        assert!(!hub.can_place_call("ops"));

        hub.set_section(HubSection::Chats);
        hub.open_conversation("ada").expect("open Direct");
        let direct = hub
            .open_context_inspector(1_700_000_000)
            .expect("inspector");
        assert!(direct.can_call);
    }

    #[test]
    fn anrufen_and_video_stay_on_a_direct() {
        let work = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let row = |id: &str, kind: ConversationKind| ConversationSummary {
            id: id.into(),
            account_id: work.clone(),
            context: ContextKind::Work,
            kind,
            title: id.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        hub.cached_conversations
            .push(row("ada", ConversationKind::Direct));
        hub.cached_conversations
            .push(row("fam", ConversationKind::Group));
        hub.cached_conversations
            .push(row("meet", ConversationKind::MeetingChat));
        hub.cached_channels.push(ChannelSummary {
            id: "ops".into(),
            account_id: work,
            title: "Ops".into(),
            unread_count: 0,
            latest_line: String::new(),
        });

        let direct = hub
            .conversation_header_call_actions("ada")
            .expect("Direct offers Anrufen and Video");
        assert_eq!(direct.audio_label, "Anrufen");
        assert_eq!(direct.video_label, "Video");
        assert!(hub.conversation_header_call_actions("fam").is_none());
        assert!(hub.conversation_header_call_actions("meet").is_none());
        assert!(hub.conversation_header_call_actions("ops").is_none());
    }

    #[test]
    fn context_inspector_projects_participant_shared_events_and_linked_mails() {
        use xbabel_core::{
            CalendarSourceConfig, CalendarSourceKind, MailMessage, PresenceStatus, ProviderKind,
            UnifiedEvent,
        };

        let acct = AccountId("teams:org:1".into());
        let config = HubConfig {
            accounts: vec![AccountConfig {
                id: acct.clone(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
                display_name: "Arbeit".into(),
            }],
            calendar_sources: vec![CalendarSourceConfig {
                id: "cal-work".into(),
                account_id: acct.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Work,
                name: "Work Calendar".into(),
                color_hex: "#4A8FE7".into(),
                url: String::new(),
                username: None,
                enabled: true,
                writable: false,
            }],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        let now = 1_764_871_440; // 2025-12-04 18:04 UTC

        hub.cached_conversations.push(ConversationSummary {
            id: "19:mara".into(),
            account_id: acct.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara Lindner".into(),
            unread_count: 0,
            latest_line: "Bis gleich".into(),
            latest_from_self: false,
            presence: Some(PresenceStatus::Available),
            direct_participant_email: Some("mara@acme.example".into()),
            direct_participant_id: None,
        });
        hub.cached_events = vec![
            UnifiedEvent {
                id: "ev-shared".into(),
                ical_uid: None,
                title: "1:1 mit Mara Lindner".into(),
                start_epoch_secs: now + 900,
                end_epoch_secs: now + 2700,
                all_day_date: None,
                all_day_end_date: None,
                description: None,
                location: None,
                source_accounts: vec![acct.clone()],
                source_ids: vec!["cal-work".into()],
                read_only: false,
                rsvp_status: None,
                remote_href: None,
                etag: None,
                meeting_links: Vec::new(),
            },
            UnifiedEvent {
                id: "ev-past".into(),
                ical_uid: None,
                title: "Gestern mit Mara Lindner".into(),
                start_epoch_secs: now - 7200,
                end_epoch_secs: now - 3600,
                all_day_date: None,
                all_day_end_date: None,
                description: None,
                location: None,
                source_accounts: vec![acct.clone()],
                source_ids: vec!["cal-work".into()],
                read_only: false,
                rsvp_status: None,
                remote_href: None,
                etag: None,
                meeting_links: Vec::new(),
            },
            UnifiedEvent {
                id: "ev-other".into(),
                ical_uid: None,
                title: "Zahnarzt".into(),
                start_epoch_secs: now + 3600,
                end_epoch_secs: now + 5400,
                all_day_date: None,
                all_day_end_date: None,
                description: None,
                location: None,
                source_accounts: vec![acct],
                source_ids: vec!["cal-work".into()],
                read_only: false,
                rsvp_status: None,
                remote_href: None,
                etag: None,
                meeting_links: Vec::new(),
            },
        ];
        hub.person_mail_index_mut()
            .ensure_person_for_email("Mara Lindner", "mara@acme.example");
        hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
            id: "mail-1".into(),
            source_id: "imap-work".into(),
            context: ContextKind::Work,
            subject: "PR #142 Review".into(),
            snippet: "Passt, können wir morgen mergen".into(),
            sent_at_epoch_secs: now - 1200,
            from: vec!["mara@acme.example".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        }]);
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: Vec::new(),
        });

        let view = hub
            .open_context_inspector(now)
            .expect("inspector projection for open conversation");
        assert_eq!(view.display_name, "Mara Lindner");
        assert_eq!(view.initials, "ML");
        assert_eq!(view.subtitle, "Arbeit · Teams Org");
        assert_eq!(view.email.as_deref(), Some("mara@acme.example"));
        assert_eq!(view.presence, Some(PresenceStatus::Available));
        assert!(!view.local_time_label.is_empty());
        assert_eq!(view.shared_events.len(), 1);
        assert_eq!(view.shared_events[0].event_id, "ev-shared");
        assert_eq!(view.shared_events[0].title, "1:1 mit Mara Lindner");
        assert_eq!(view.shared_events[0].source_color_hex, "#4A8FE7");
        assert_eq!(view.linked_mails.len(), 1);
        assert_eq!(view.linked_mails[0].message_id, "mail-1");
        assert_eq!(view.linked_mails[0].subject, "PR #142 Review");
        assert_eq!(
            view.linked_mails[0].snippet,
            "Passt, können wir morgen mergen"
        );
        assert!(!view.linked_mails[0].date_label.is_empty());
    }

    #[test]
    fn context_inspector_call_action_places_call_on_conversation_account() {
        use std::rc::Rc;
        use xbabel_core::{CallState, ConversationKind, ConversationSummary};
        use xbabel_teams::personal_call::{FakePersonalCallTransport, TeamsPersonalLibraryCall};
        use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

        let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
        let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
        hub.attach_personal_library_chat(
            TeamsPersonalLibraryChat::connected(
                personal.clone(),
                vec![ConversationSummary {
                    id: conversation_id.into(),
                    account_id: personal.clone(),
                    context: ContextKind::Personal,
                    kind: ConversationKind::Direct,
                    title: "Mia Keller".into(),
                    unread_count: 0,
                    latest_line: "hi".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: Some("mia@example.test".into()),
                    direct_participant_id: None,
                }],
            )
            .with_my_user_id("me-personal"),
        );
        let log = Rc::new(RefCell::new(Vec::new()));
        hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
            personal.clone(),
            FakePersonalCallTransport::recording(Rc::clone(&log)),
        ));
        hub.refresh_live_inbox();
        hub.open_thread = Some(OpenThread {
            conversation_id: conversation_id.into(),
            lines: Vec::new(),
        });

        hub.trigger_context_inspector_action(InspectorQuickAction::Call, 1_764_871_440)
            .expect("call quick action");
        let banner = hub.call_banner().expect("call banner");
        assert_eq!(banner.account_id, personal);
        assert_eq!(banner.state, CallState::Dialing);
    }

    #[test]
    fn context_inspector_calendar_action_jumps_to_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: Vec::new(),
        });

        hub.trigger_context_inspector_action(InspectorQuickAction::Calendar, 1_764_871_440)
            .expect("calendar quick action");
        assert_eq!(hub.section(), HubSection::Calendar);
    }

    #[test]
    fn context_inspector_mail_action_opens_person_sheet_for_participant() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let acct = AccountId("teams:org:1".into());
        hub.cached_conversations.push(ConversationSummary {
            id: "19:mara".into(),
            account_id: acct,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Mara Lindner".into(),
            unread_count: 0,
            latest_line: "Hallo".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("mara@acme.example".into()),
            direct_participant_id: None,
        });
        hub.open_thread = Some(OpenThread {
            conversation_id: "19:mara".into(),
            lines: Vec::new(),
        });

        hub.trigger_context_inspector_action(InspectorQuickAction::Mail, 1_764_871_440)
            .expect("mail quick action");
        let sheet = hub.person_sheet().expect("person sheet opened");
        assert_eq!(sheet.display_name, "Mara Lindner");
        assert_eq!(sheet.email.as_deref(), Some("mara@acme.example"));
    }

    #[test]
    fn hidden_idle_hub_keeps_the_tray_icon_on_the_xbabel_glyph() {
        use xbabel_core::{TrayPointer, tray_pointer_decision};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

        assert!(!hub.hub_window_visible());
        assert!(hub.call_banner().is_none());
        let snapshot = hub.tray_snapshot();
        assert!(snapshot.shown);
        assert_eq!(snapshot.glyph, "xbabel");
    }

    #[test]
    fn ringing_call_asks_for_tray_attention_without_a_call_emblem() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.receive_incoming_call(&AccountId("work".into()), 12);

        let snapshot = hub.tray_snapshot();
        assert!(snapshot.shown);
        assert_eq!(snapshot.glyph, "xbabel");
        assert!(snapshot.attention);
        assert!(!snapshot.call_emblem);
    }

    #[test]
    fn dialing_call_shows_the_tray_call_emblem_without_attention() {
        use xbabel_core::CallState;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.apply_reported_call(AccountId("work".into()), Some(CallState::Dialing));

        let snapshot = hub.tray_snapshot();
        assert!(snapshot.shown);
        assert_eq!(snapshot.glyph, "xbabel");
        assert!(!snapshot.attention);
        assert!(snapshot.call_emblem);
    }

    #[test]
    fn connected_call_shows_the_tray_call_emblem_without_attention() {
        use xbabel_core::CallState;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.apply_reported_call(AccountId("work".into()), Some(CallState::Connected));

        let snapshot = hub.tray_snapshot();
        assert!(snapshot.shown);
        assert_eq!(snapshot.glyph, "xbabel");
        assert!(!snapshot.attention);
        assert!(snapshot.call_emblem);
    }

    #[test]
    fn meeting_stage_alone_leaves_the_tray_glyph_plain() {
        use xbabel_core::{MeetingLink, MeetingPlatform, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting("standup", 1_700_000_000)
            .expect("join");

        assert!(hub.active_stage().is_some());
        assert!(hub.call_banner().is_none());
        let snapshot = hub.tray_snapshot();
        assert!(snapshot.shown);
        assert_eq!(snapshot.glyph, "xbabel");
        assert!(!snapshot.attention);
        assert!(!snapshot.call_emblem);
    }

    #[test]
    fn tray_unread_text_counts_conversations_and_channels_in_every_context() {
        use xbabel_core::ContextFilter;

        let work = AccountId("work".into());
        let personal = AccountId("personal".into());
        let config = HubConfig {
            accounts: vec![
                AccountConfig {
                    id: work.clone(),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                },
                AccountConfig {
                    id: personal.clone(),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                },
            ],
            ..HubConfig::default()
        };
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        hub.cached_conversations
            .push(direct_summary(&work, "ada", ContextKind::Work, 4));
        hub.cached_conversations
            .push(direct_summary(&personal, "mia", ContextKind::Personal, 100));
        hub.cached_conversations
            .push(direct_summary(&work, "bob", ContextKind::Work, 0));
        hub.cached_channels.push(channel_summary(&work, "ops", 2));
        hub.cached_channels
            .push(channel_summary(&personal, "family", 0));

        assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("3"));
    }

    #[test]
    fn tray_unread_text_is_absent_when_nothing_is_unread() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.cached_conversations.push(direct_summary(
            &AccountId("work".into()),
            "ada",
            ContextKind::Work,
            0,
        ));

        assert_eq!(hub.tray_snapshot().unread_text, None);
    }

    #[test]
    fn tray_unread_text_shows_99_plus_from_100() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let account = AccountId("work".into());
        for index in 0..100 {
            hub.cached_conversations.push(direct_summary(
                &account,
                &index.to_string(),
                ContextKind::Work,
                1,
            ));
        }

        assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("99+"));
    }

    #[test]
    fn tray_unread_text_shows_the_count_through_99() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let account = AccountId("work".into());
        for index in 0..99 {
            hub.cached_conversations.push(direct_summary(
                &account,
                &index.to_string(),
                ContextKind::Work,
                1,
            ));
        }

        assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("99"));
    }

    #[test]
    fn tray_unread_text_stays_during_quiet_hours() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.config.work_quiet_hours.enabled = true;
        hub.config.work_quiet_hours.active_start_hour = 0;
        hub.config.work_quiet_hours.active_end_hour = 0;
        hub.config.personal_quiet_hours.enabled = true;
        hub.config.personal_quiet_hours.active_start_hour = 0;
        hub.config.personal_quiet_hours.active_end_hour = 0;
        hub.cached_conversations.push(direct_summary(
            &AccountId("work".into()),
            "ada",
            ContextKind::Work,
            3,
        ));

        assert_eq!(hub.tray_snapshot().unread_text.as_deref(), Some("1"));
    }

    #[test]
    fn tray_tooltip_is_xbabel_in_german_and_english() {
        use xbabel_core::InterfaceLanguage;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_interface_language(InterfaceLanguage::German)
            .expect("german");
        assert_eq!(hub.interface_language(), InterfaceLanguage::German);
        assert_eq!(hub.tray_snapshot().tooltip, "xbabel");

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.interface_language(), InterfaceLanguage::English);
        assert_eq!(hub.tray_snapshot().tooltip, "xbabel");
    }

    #[test]
    fn tray_menu_lists_the_unified_event_title_when_the_today_slot_is_that_event() {
        use chrono::Local;
        use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local::now().timestamp();
        hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            start_epoch_secs: now - 30,
            end_epoch_secs: now + 3_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.cached_events.push(UnifiedEvent {
            id: "later".into(),
            title: "Spaeter".into(),
            start_epoch_secs: now + 7_200,
            end_epoch_secs: now + 10_800,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/later".into(),
            }],
            ..UnifiedEvent::default()
        });

        let event_rows: Vec<_> = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .filter_map(|row| match row {
                TrayMenuRow::Event { id, label } => Some((id, label)),
                TrayMenuRow::Answer { .. }
                | TrayMenuRow::Reject { .. }
                | TrayMenuRow::Mute { .. }
                | TrayMenuRow::Hangup { .. }
                | TrayMenuRow::Separator
                | TrayMenuRow::Settings { .. }
                | TrayMenuRow::Quit { .. }
                | TrayMenuRow::Presence { .. }
                | TrayMenuRow::PresenceChoice { .. } => None,
            })
            .collect();
        assert_eq!(event_rows, vec![("standup".into(), "Standup".into())]);
    }

    #[test]
    fn choosing_the_unified_event_row_opens_today_selects_it_and_asks_to_show_without_joining() {
        use chrono::Local;
        use xbabel_core::{
            MeetingLink, MeetingPlatform, TrayMenuRow, TrayPointer, TrayShellRequest, UnifiedEvent,
            tray_pointer_decision,
        };

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
        let now = Local::now().timestamp();
        hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            start_epoch_secs: now - 30,
            end_epoch_secs: now + 3_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Event { id, .. } if id == "standup"))
            .expect("event row");
        let request = hub.choose_tray_row(&row).expect("choose");

        assert_eq!(request, Some(TrayShellRequest::Show));
        assert_eq!(hub.section(), HubSection::Today);
        assert_eq!(
            hub.selected_event().map(|event| event.id.as_str()),
            Some("standup")
        );
        assert!(hub.active_stage().is_none());
    }

    #[test]
    fn tray_menu_omits_the_unified_event_while_a_call_owns_the_today_slot() {
        use chrono::Local;
        use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local::now().timestamp();
        hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            start_epoch_secs: now - 30,
            end_epoch_secs: now + 3_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.receive_incoming_call(&AccountId("work".into()), 10);

        assert!(matches!(
            hub.today_slot(Local::now()),
            TodaySlot::Call { .. }
        ));
        assert!(
            hub.tray_snapshot().menu.iter().all(|row| {
                !matches!(row, TrayMenuRow::Event { label, .. } if label == "Standup")
            })
        );
    }

    #[test]
    fn tray_menu_omits_the_unified_event_while_a_meeting_stage_owns_the_today_slot() {
        use chrono::Local;
        use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let now = Local::now().timestamp();
        hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            start_epoch_secs: now - 30,
            end_epoch_secs: now + 3_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });
        hub.join_event_meeting("standup", now).expect("join");

        assert!(matches!(hub.today_slot(Local::now()), TodaySlot::Stage(_)));
        assert!(
            hub.tray_snapshot().menu.iter().all(|row| {
                !matches!(row, TrayMenuRow::Event { label, .. } if label == "Standup")
            })
        );
    }

    #[test]
    fn ringing_call_menu_offers_answer_then_reject() {
        use xbabel_core::TrayMenuRow;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.receive_incoming_call(&AccountId("work".into()), 10);

        let call_rows: Vec<_> = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .filter(|row| {
                matches!(
                    row,
                    TrayMenuRow::Answer { .. }
                        | TrayMenuRow::Reject { .. }
                        | TrayMenuRow::Mute { .. }
                        | TrayMenuRow::Hangup { .. }
                )
            })
            .collect();
        assert_eq!(
            call_rows,
            vec![
                TrayMenuRow::Answer {
                    label: "Annehmen".into(),
                },
                TrayMenuRow::Reject {
                    label: "Ablehnen".into(),
                },
            ]
        );
    }

    #[test]
    fn choosing_answer_while_ringing_answers_the_call_and_leaves_the_window() {
        use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

        let (mut hub, account_id) = sip_hub();
        hub.receive_incoming_call(&account_id, 10);
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Answer { .. }))
            .expect("answer");
        let request = hub.choose_tray_row(&row).expect("answer");

        assert_eq!(request, None);
        assert!(!hub.hub_window_visible());
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn choosing_reject_while_ringing_rejects_the_call_and_leaves_the_window() {
        use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

        let (mut hub, account_id) = sip_hub();
        hub.receive_incoming_call(&account_id, 10);
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Reject { .. }))
            .expect("reject");
        let request = hub.choose_tray_row(&row).expect("reject");

        assert_eq!(request, None);
        assert!(!hub.hub_window_visible());
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn dialing_call_menu_offers_only_hangup() {
        use xbabel_core::TrayMenuRow;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.apply_reported_call(AccountId("work".into()), Some(CallState::Dialing));

        let call_rows: Vec<_> = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .filter(|row| {
                matches!(
                    row,
                    TrayMenuRow::Answer { .. }
                        | TrayMenuRow::Reject { .. }
                        | TrayMenuRow::Mute { .. }
                        | TrayMenuRow::Hangup { .. }
                )
            })
            .collect();
        assert_eq!(
            call_rows,
            vec![TrayMenuRow::Hangup {
                label: "Auflegen".into(),
            }]
        );
    }

    #[test]
    fn choosing_hangup_while_dialing_hangs_up_and_leaves_the_window() {
        use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

        let (mut hub, account_id) = sip_hub();
        hub.apply_reported_call(account_id, Some(CallState::Dialing));
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Hangup { .. }))
            .expect("hangup");
        let request = hub.choose_tray_row(&row).expect("hangup");

        assert_eq!(request, None);
        assert!(!hub.hub_window_visible());
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn connected_call_menu_offers_mute_then_hangup() {
        use xbabel_core::TrayMenuRow;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.apply_reported_call(AccountId("work".into()), Some(CallState::Connected));

        let call_rows: Vec<_> = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .filter(|row| {
                matches!(
                    row,
                    TrayMenuRow::Answer { .. }
                        | TrayMenuRow::Reject { .. }
                        | TrayMenuRow::Mute { .. }
                        | TrayMenuRow::Hangup { .. }
                )
            })
            .collect();
        assert_eq!(
            call_rows,
            vec![
                TrayMenuRow::Mute {
                    label: "Stumm".into(),
                },
                TrayMenuRow::Hangup {
                    label: "Auflegen".into(),
                },
            ]
        );
    }

    #[test]
    fn choosing_mute_while_connected_mutes_the_call_and_leaves_the_window() {
        use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

        let (mut hub, _account_id) = sip_hub();
        let endpoint_id = hub.config().sip_endpoints[0].id.clone();
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        assert!(!hub.is_call_muted());
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Mute { .. }))
            .expect("mute");
        let request = hub.choose_tray_row(&row).expect("mute");

        assert_eq!(request, None);
        assert!(!hub.hub_window_visible());
        assert!(hub.is_call_muted());
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn choosing_hangup_while_connected_hangs_up_and_leaves_the_window() {
        use xbabel_core::{TrayMenuRow, TrayPointer, tray_pointer_decision};

        let (mut hub, _account_id) = sip_hub();
        let endpoint_id = hub.config().sip_endpoints[0].id.clone();
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Hangup { .. }))
            .expect("hangup");
        let request = hub.choose_tray_row(&row).expect("hangup");

        assert_eq!(request, None);
        assert!(!hub.hub_window_visible());
        assert!(hub.call_banner().is_none());
    }

    #[test]
    fn a_call_that_is_not_ringing_dialing_or_connected_offers_no_call_rows() {
        use xbabel_core::TrayMenuRow;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(hub.call_banner().is_none());
        assert!(hub.tray_snapshot().menu.iter().all(|row| {
            !matches!(
                row,
                TrayMenuRow::Answer { .. }
                    | TrayMenuRow::Reject { .. }
                    | TrayMenuRow::Mute { .. }
                    | TrayMenuRow::Hangup { .. }
            )
        }));
    }

    #[test]
    fn tray_menu_always_includes_settings_with_the_hub_label() {
        use xbabel_core::{InterfaceLanguage, TrayMenuRow};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let german: Vec<_> = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .filter_map(|row| match row {
                TrayMenuRow::Settings { label } => Some(label),
                _ => None,
            })
            .collect();
        assert_eq!(german, vec!["Einstellungen".to_string()]);

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let english: Vec<_> = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .filter_map(|row| match row {
                TrayMenuRow::Settings { label } => Some(label),
                _ => None,
            })
            .collect();
        assert_eq!(english, vec!["Settings".to_string()]);
    }

    #[test]
    fn choosing_settings_opens_settings_and_asks_to_show_the_window() {
        use xbabel_core::{TrayMenuRow, TrayPointer, TrayShellRequest, tray_pointer_decision};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.set_section(HubSection::Chats);
        hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Settings { .. }))
            .expect("settings");
        let request = hub.choose_tray_row(&row).expect("settings");

        assert_eq!(request, Some(TrayShellRequest::Show));
        assert_eq!(hub.section(), HubSection::Settings);
        assert!(!hub.hub_window_visible());
    }

    #[test]
    fn quit_is_always_last_and_labelled_beenden_or_quit() {
        use xbabel_core::{InterfaceLanguage, TrayMenuRow};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let menu = hub.tray_snapshot().menu;
        assert!(matches!(
            menu.last(),
            Some(TrayMenuRow::Quit { label }) if label == "Beenden"
        ));

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let menu = hub.tray_snapshot().menu;
        assert!(matches!(
            menu.last(),
            Some(TrayMenuRow::Quit { label }) if label == "Quit"
        ));
    }

    #[test]
    fn choosing_quit_asks_the_shell_to_end_the_process_without_hiding() {
        use xbabel_core::{TrayMenuRow, TrayShellRequest};

        let (mut hub, _account_id) = sip_hub();
        let endpoint_id = hub.config().sip_endpoints[0].id.clone();
        hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
            .expect("place");
        assert!(hub.hub_window_visible());

        let row = hub
            .tray_snapshot()
            .menu
            .into_iter()
            .find(|row| matches!(row, TrayMenuRow::Quit { .. }))
            .expect("quit");
        let request = hub.choose_tray_row(&row).expect("quit");

        assert_eq!(request, Some(TrayShellRequest::EndProcess));
        assert!(hub.hub_window_visible());
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );
    }

    #[test]
    fn tray_separator_sits_above_settings_only_when_a_row_precedes_it() {
        use chrono::Local;
        use xbabel_core::{MeetingLink, MeetingPlatform, TrayMenuRow, UnifiedEvent};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(
            !hub.tray_snapshot()
                .menu
                .iter()
                .any(|row| matches!(row, TrayMenuRow::Separator))
        );

        let now = Local::now().timestamp();
        hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            start_epoch_secs: now - 30,
            end_epoch_secs: now + 3_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });
        let menu = hub.tray_snapshot().menu;
        let settings_at = menu
            .iter()
            .position(|row| matches!(row, TrayMenuRow::Settings { .. }))
            .expect("settings");
        assert!(settings_at > 0);
        assert!(matches!(menu[settings_at - 1], TrayMenuRow::Separator));
    }

    #[test]
    fn tray_menu_has_no_open_row_sign_out_or_notification_list() {
        use xbabel_core::TrayMenuRow;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.tray_snapshot().menu,
            vec![
                TrayMenuRow::Settings {
                    label: "Einstellungen".into(),
                },
                TrayMenuRow::Quit {
                    label: "Beenden".into(),
                },
            ]
        );

        hub.receive_incoming_call(&AccountId("work".into()), 10);
        let labels = menu_labels(&hub.tray_snapshot().menu);
        for banned in [
            "Open",
            "Öffnen",
            "Abmelden",
            "Sign out",
            "Benachrichtigungen",
            "Notifications",
        ] {
            assert!(
                labels.iter().all(|label| label != banned),
                "{banned} in {labels:?}"
            );
        }
    }

    #[test]
    fn settings_catalog_keeps_its_fields_and_gains_no_hidden_start_or_quit_switch() {
        use xbabel_core::InterfaceLanguage;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert_eq!(
            hub.settings_fields(SettingsArea::Startup),
            vec![SettingsField::StartAtLogin, SettingsField::LaunchSection]
        );
        assert_eq!(
            hub.settings_fields(SettingsArea::Accounts),
            vec![SettingsField::AccountConnect, SettingsField::AccountRemove]
        );
        assert_eq!(
            hub.settings_fields(SettingsArea::Hub),
            vec![
                SettingsField::WorkDefaultCalendar,
                SettingsField::PersonalDefaultCalendar,
                SettingsField::WorkQuietHours,
                SettingsField::PersonalQuietHours,
                SettingsField::JitsiBaseUrl,
                SettingsField::InterfaceLanguage,
                SettingsField::HubTextSize,
            ]
        );
        hub.set_settings_search_query("beenden");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("versteckt");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        hub.set_settings_search_query("quit");
        assert!(hub.settings_search_hits().is_empty());
        hub.set_settings_search_query("hidden");
        assert!(hub.settings_search_hits().is_empty());
    }

    #[test]
    fn tray_presence_submenu_appears_only_when_a_connected_account_can_accept() {
        use xbabel_core::{InterfaceLanguage, PresenceStatus, SessionHealth, TrayMenuRow};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.config.work_quiet_hours.enabled = true;
        hub.config.personal_quiet_hours.enabled = true;
        let work = AccountId("work".into());
        hub.config.accounts.push(AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        hub.attach_presence_provider(Box::new(RecordingPresence::new(
            work.clone(),
            PresenceStatus::Available,
            false,
        )));

        assert!(tray_presence(&hub.tray_snapshot().menu).is_none());

        hub.attach_presence_provider(Box::new(RecordingPresence::new(
            work.clone(),
            PresenceStatus::Available,
            true,
        )));
        hub.observe_session_health(&work, SessionHealth::Offline);
        assert!(tray_presence(&hub.tray_snapshot().menu).is_none());

        hub.observe_session_health(&work, SessionHealth::Connected);
        let (title, labels) = tray_presence(&hub.tray_snapshot().menu).expect("submenu");
        assert_eq!(title, "Erreichbarkeit");
        assert_eq!(
            labels,
            vec![
                (PresenceStatus::Available, "Verfügbar".to_string()),
                (PresenceStatus::Busy, "Beschäftigt".to_string()),
                (PresenceStatus::Away, "Abwesend".to_string()),
                (PresenceStatus::Offline, "Offline".to_string()),
            ]
        );
        assert!(presence_menu_has_no_quiet_hours(&hub));
        assert!(matches!(
            hub.tray_snapshot().menu.as_slice(),
            [
                TrayMenuRow::Presence { .. },
                TrayMenuRow::Separator,
                TrayMenuRow::Settings { .. },
                TrayMenuRow::Quit { .. },
            ]
        ));

        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        let (title, labels) = tray_presence(&hub.tray_snapshot().menu).expect("submenu");
        assert_eq!(title, "Presence");
        assert_eq!(
            labels,
            vec![
                (PresenceStatus::Available, "Available".to_string()),
                (PresenceStatus::Busy, "Busy".to_string()),
                (PresenceStatus::Away, "Away".to_string()),
                (PresenceStatus::Offline, "Offline".to_string()),
            ]
        );
        assert!(presence_menu_has_no_quiet_hours(&hub));
    }

    #[test]
    fn tray_presence_marks_one_choice_only_when_publishing_accounts_agree() {
        use xbabel_core::{PresenceStatus, SessionHealth, TrayMenuRow};

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let work = AccountId("work".into());
        let personal = AccountId("personal".into());
        let observe = AccountId("observe".into());
        for (id, name) in [
            (work.clone(), "Arbeit"),
            (personal.clone(), "Privat"),
            (observe.clone(), "Nur lesen"),
        ] {
            hub.config.accounts.push(AccountConfig {
                id,
                display_name: name.into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            });
        }
        let (work_presence, work_state) =
            RecordingPresence::sharing(work.clone(), PresenceStatus::Available, true);
        let (personal_presence, personal_state) =
            RecordingPresence::sharing(personal.clone(), PresenceStatus::Busy, true);
        let (observe_presence, observe_state) =
            RecordingPresence::sharing(observe.clone(), PresenceStatus::Offline, false);
        hub.attach_presence_provider(Box::new(work_presence));
        hub.attach_presence_provider(Box::new(personal_presence));
        hub.attach_presence_provider(Box::new(observe_presence));
        for id in [&work, &personal, &observe] {
            hub.observe_session_health(id, SessionHealth::Connected);
        }

        assert_eq!(
            presence_marks(&hub.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, false),
                (PresenceStatus::Busy, false),
                (PresenceStatus::Away, false),
                (PresenceStatus::Offline, false),
            ]
        );

        personal_state.borrow_mut().status = PresenceStatus::Available;
        assert_eq!(
            presence_marks(&hub.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, true),
                (PresenceStatus::Busy, false),
                (PresenceStatus::Away, false),
                (PresenceStatus::Offline, false),
            ]
        );

        let request = hub
            .choose_tray_row(&TrayMenuRow::PresenceChoice {
                status: PresenceStatus::Away,
            })
            .expect("pick");
        assert_eq!(request, None);
        assert_eq!(work_state.borrow().status, PresenceStatus::Away);
        assert_eq!(personal_state.borrow().status, PresenceStatus::Away);
        assert_eq!(observe_state.borrow().status, PresenceStatus::Offline);
        assert_eq!(
            presence_marks(&hub.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, false),
                (PresenceStatus::Busy, false),
                (PresenceStatus::Away, true),
                (PresenceStatus::Offline, false),
            ]
        );
    }

    #[test]
    fn tray_presence_locks_during_a_call_and_stays_usable_for_a_meeting_stage() {
        use chrono::Local;
        use xbabel_core::{
            CallState, MeetingLink, MeetingPlatform, PresenceStatus, TrayMenuRow, UnifiedEvent,
        };

        let (mut hub, state) = hub_with_publishing_presence(PresenceStatus::Busy);
        let work = AccountId("work".into());
        hub.receive_incoming_call(&work, 10);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );
        assert_eq!(
            presence_choice_rows(&hub.tray_snapshot().menu),
            locked_in_call_rows("Im Call", "Verfügbar", "Beschäftigt", "Abwesend", "Offline")
        );
        hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Available,
        })
        .expect("locked pick");
        assert_eq!(state.borrow().status, PresenceStatus::Busy);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::RingingIncoming)
        );

        hub.apply_reported_call(work.clone(), Some(CallState::Dialing));
        assert_eq!(
            presence_choice_rows(&hub.tray_snapshot().menu),
            locked_in_call_rows("Im Call", "Verfügbar", "Beschäftigt", "Abwesend", "Offline")
        );

        hub.apply_reported_call(work, Some(CallState::Connected));
        assert_eq!(
            presence_choice_rows(&hub.tray_snapshot().menu),
            locked_in_call_rows("Im Call", "Verfügbar", "Beschäftigt", "Abwesend", "Offline")
        );
        hub.set_interface_language(xbabel_core::InterfaceLanguage::English)
            .expect("english");
        assert_eq!(
            presence_choice_rows(&hub.tray_snapshot().menu),
            locked_in_call_rows("In Call", "Available", "Busy", "Away", "Offline")
        );
        hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Away,
        })
        .expect("locked pick");
        assert_eq!(state.borrow().status, PresenceStatus::Busy);
        assert_eq!(
            hub.call_banner().map(|banner| banner.state),
            Some(CallState::Connected)
        );

        let (mut stage_hub, stage_state) = hub_with_publishing_presence(PresenceStatus::Busy);
        let now = Local::now().timestamp();
        stage_hub.cached_events.push(UnifiedEvent {
            id: "standup".into(),
            title: "Standup".into(),
            start_epoch_secs: now - 30,
            end_epoch_secs: now + 3_600,
            meeting_links: vec![MeetingLink {
                platform: MeetingPlatform::Jitsi,
                url: "https://meet.jit.si/standup".into(),
            }],
            ..UnifiedEvent::default()
        });
        stage_hub.join_event_meeting("standup", now).expect("join");
        assert!(stage_hub.active_stage().is_some());
        assert!(stage_hub.call_banner().is_none());
        assert_eq!(
            presence_choice_rows(&stage_hub.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, "Verfügbar".into(), false, false),
                (PresenceStatus::Busy, "Beschäftigt".into(), true, false),
                (PresenceStatus::Away, "Abwesend".into(), false, false),
                (PresenceStatus::Offline, "Offline".into(), false, false),
            ]
        );
        stage_hub
            .choose_tray_row(&TrayMenuRow::PresenceChoice {
                status: PresenceStatus::Away,
            })
            .expect("usable pick");
        assert_eq!(stage_state.borrow().status, PresenceStatus::Away);
    }

    #[test]
    fn tray_presence_restores_the_pre_call_agreement_only_in_the_running_hub() {
        use xbabel_core::PresenceStatus;

        let (mut agreed, work_state, personal_state) =
            publishing_pair(PresenceStatus::Away, PresenceStatus::Away);
        let work = AccountId("work".into());
        agreed.attach_call_provider(Box::new(StubCall {
            account_id: work.clone(),
        }));
        agreed.receive_incoming_call(&work, 10);
        assert!(
            presence_choice_rows(&agreed.tray_snapshot().menu)
                .iter()
                .any(|(status, _, marked, locked)| {
                    *status == PresenceStatus::InCall && *marked && *locked
                })
        );
        work_state.borrow_mut().status = PresenceStatus::InCall;
        personal_state.borrow_mut().status = PresenceStatus::InCall;
        agreed.reject_call(&work).expect("end");
        assert!(agreed.call_banner().is_none());
        assert_eq!(work_state.borrow().status, PresenceStatus::Away);
        assert_eq!(personal_state.borrow().status, PresenceStatus::Away);
        assert_eq!(
            presence_choice_rows(&agreed.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, "Verfügbar".into(), false, false),
                (PresenceStatus::Busy, "Beschäftigt".into(), false, false),
                (PresenceStatus::Away, "Abwesend".into(), true, false),
                (PresenceStatus::Offline, "Offline".into(), false, false),
            ]
        );
        assert_stored_configuration_has_no_presence(&agreed);

        let (mut split, work_state, personal_state) =
            publishing_pair(PresenceStatus::Available, PresenceStatus::Busy);
        split.attach_call_provider(Box::new(StubCall {
            account_id: work.clone(),
        }));
        split.receive_incoming_call(&work, 10);
        work_state.borrow_mut().status = PresenceStatus::InCall;
        personal_state.borrow_mut().status = PresenceStatus::InCall;
        split.reject_call(&work).expect("end");
        assert!(split.call_banner().is_none());
        assert_eq!(work_state.borrow().status, PresenceStatus::InCall);
        assert_eq!(personal_state.borrow().status, PresenceStatus::InCall);
        assert_eq!(
            presence_choice_rows(&split.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, "Verfügbar".into(), false, false),
                (PresenceStatus::Busy, "Beschäftigt".into(), false, false),
                (PresenceStatus::Away, "Abwesend".into(), false, false),
                (PresenceStatus::Offline, "Offline".into(), false, false),
            ]
        );
        assert_stored_configuration_has_no_presence(&split);
    }

    #[test]
    fn tray_presence_keeps_a_partial_choice_and_names_every_rejecting_account() {
        use xbabel_core::{InterfaceLanguage, PresenceStatus, TrayMenuRow};

        let (mut split, work_state, personal_state) =
            publishing_pair(PresenceStatus::Available, PresenceStatus::Busy);
        work_state.borrow_mut().reject = true;
        personal_state.borrow_mut().reject = true;
        let request = split
            .choose_tray_row(&TrayMenuRow::PresenceChoice {
                status: PresenceStatus::Away,
            })
            .expect("pick");
        assert_eq!(request, None);
        assert_eq!(work_state.borrow().status, PresenceStatus::Available);
        assert_eq!(personal_state.borrow().status, PresenceStatus::Busy);
        assert!(
            presence_marks(&split.tray_snapshot().menu)
                .iter()
                .all(|(_, marked)| !marked)
        );
        assert_eq!(
            split.settings_shown_message(split.chat_error().expect("error")),
            "Erreichbarkeit für «Arbeit» und «Privat» fehlgeschlagen"
        );
        let snapshot = format!("{:?}", split.tray_snapshot());
        assert!(!snapshot.contains("fehlgeschlagen"));
        assert!(!snapshot.contains("dialog"));

        split
            .set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(
            split.settings_shown_message(split.chat_error().expect("error")),
            "Presence for «Arbeit» and «Privat» failed"
        );

        let (mut partial, work_state, personal_state) =
            publishing_pair(PresenceStatus::Busy, PresenceStatus::Busy);
        personal_state.borrow_mut().reject = true;
        partial
            .choose_tray_row(&TrayMenuRow::PresenceChoice {
                status: PresenceStatus::Away,
            })
            .expect("pick");
        assert_eq!(work_state.borrow().status, PresenceStatus::Away);
        assert_eq!(personal_state.borrow().status, PresenceStatus::Busy);
        assert_eq!(
            presence_marks(&partial.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, false),
                (PresenceStatus::Busy, false),
                (PresenceStatus::Away, true),
                (PresenceStatus::Offline, false),
            ]
        );
        assert_eq!(
            partial.settings_shown_message(partial.chat_error().expect("error")),
            "Erreichbarkeit für «Privat» fehlgeschlagen"
        );
        assert!(!format!("{:?}", partial.tray_snapshot()).contains("fehlgeschlagen"));

        let (mut agreed, work_state, personal_state) =
            publishing_pair(PresenceStatus::Available, PresenceStatus::Available);
        work_state.borrow_mut().reject = true;
        personal_state.borrow_mut().reject = true;
        agreed
            .choose_tray_row(&TrayMenuRow::PresenceChoice {
                status: PresenceStatus::Busy,
            })
            .expect("pick");
        assert_eq!(work_state.borrow().status, PresenceStatus::Available);
        assert_eq!(personal_state.borrow().status, PresenceStatus::Available);
        assert_eq!(
            presence_marks(&agreed.tray_snapshot().menu),
            vec![
                (PresenceStatus::Available, true),
                (PresenceStatus::Busy, false),
                (PresenceStatus::Away, false),
                (PresenceStatus::Offline, false),
            ]
        );
        assert_eq!(
            agreed.settings_shown_message(agreed.chat_error().expect("error")),
            "Erreichbarkeit für «Arbeit» und «Privat» fehlgeschlagen"
        );
    }

    #[test]
    fn rejected_presence_choice_stays_on_the_error_line_after_the_inbox_refresh() {
        use xbabel_core::{PresenceStatus, TrayMenuRow, TrayPointerDecision};

        let (mut hub, state) = hub_with_publishing_presence(PresenceStatus::Available);
        state.borrow_mut().reject = true;
        hub.apply_window_visibility(TrayPointerDecision::Hide);
        hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Away,
        })
        .expect("pick");
        hub.refresh_live_inbox_at(12);
        hub.apply_window_visibility(TrayPointerDecision::Show);

        assert!(hub.hub_window_visible());
        assert_eq!(
            hub.settings_shown_message(hub.chat_error().expect("error")),
            "Erreichbarkeit für «Arbeit» fehlgeschlagen"
        );
    }

    fn publishing_pair(
        work_status: xbabel_core::PresenceStatus,
        personal_status: xbabel_core::PresenceStatus,
    ) -> (
        HubController,
        Rc<RefCell<RecordingPresenceState>>,
        Rc<RefCell<RecordingPresenceState>>,
    ) {
        use xbabel_core::SessionHealth;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let work = AccountId("work".into());
        let personal = AccountId("personal".into());
        for (id, name) in [(work.clone(), "Arbeit"), (personal.clone(), "Privat")] {
            hub.config.accounts.push(AccountConfig {
                id,
                display_name: name.into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            });
        }
        let (work_presence, work_state) =
            RecordingPresence::sharing(work.clone(), work_status, true);
        let (personal_presence, personal_state) =
            RecordingPresence::sharing(personal.clone(), personal_status, true);
        hub.attach_presence_provider(Box::new(work_presence));
        hub.attach_presence_provider(Box::new(personal_presence));
        hub.observe_session_health(&work, SessionHealth::Connected);
        hub.observe_session_health(&personal, SessionHealth::Connected);
        (hub, work_state, personal_state)
    }

    fn assert_stored_configuration_has_no_presence(hub: &HubController) {
        let config = serde_json::to_value(hub.config()).expect("config");
        assert!(!json_has_presence_field(&config), "{config}");
        let payload = hub.hub_backup_payload().expect("backup");
        let backup: serde_json::Value = serde_json::from_slice(&payload).expect("backup json");
        assert!(!json_has_presence_field(&backup), "{backup}");
    }

    fn json_has_presence_field(value: &serde_json::Value) -> bool {
        match value {
            serde_json::Value::Object(map) => {
                map.keys()
                    .any(|key| key.to_ascii_lowercase().contains("presence"))
                    || map.values().any(json_has_presence_field)
            }
            serde_json::Value::Array(items) => items.iter().any(json_has_presence_field),
            _ => false,
        }
    }

    struct StubCall {
        account_id: AccountId,
    }

    impl CallProvider for StubCall {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn call_state(&self) -> Option<xbabel_core::CallState> {
            None
        }

        fn place_call(&mut self, _conversation_id: &str) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        fn answer(&mut self) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        fn reject(&mut self) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        fn hangup(&mut self) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        fn set_muted(&mut self, _muted: bool) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }
    }

    fn hub_with_publishing_presence(
        status: xbabel_core::PresenceStatus,
    ) -> (HubController, Rc<RefCell<RecordingPresenceState>>) {
        use xbabel_core::SessionHealth;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        let work = AccountId("work".into());
        hub.config.accounts.push(AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        });
        let (presence, state) = RecordingPresence::sharing(work.clone(), status, true);
        hub.attach_presence_provider(Box::new(presence));
        hub.observe_session_health(&work, SessionHealth::Connected);
        (hub, state)
    }

    fn locked_in_call_rows(
        in_call: &str,
        available: &str,
        busy: &str,
        away: &str,
        offline: &str,
    ) -> Vec<(xbabel_core::PresenceStatus, String, bool, bool)> {
        use xbabel_core::PresenceStatus;
        vec![
            (PresenceStatus::InCall, in_call.into(), true, true),
            (PresenceStatus::Available, available.into(), false, true),
            (PresenceStatus::Busy, busy.into(), false, true),
            (PresenceStatus::Away, away.into(), false, true),
            (PresenceStatus::Offline, offline.into(), false, true),
        ]
    }

    fn presence_choice_rows(
        menu: &[xbabel_core::TrayMenuRow],
    ) -> Vec<(xbabel_core::PresenceStatus, String, bool, bool)> {
        menu.iter()
            .find_map(|row| match row {
                xbabel_core::TrayMenuRow::Presence { choices, .. } => Some(
                    choices
                        .iter()
                        .map(|choice| {
                            (
                                choice.status,
                                choice.label.clone(),
                                choice.marked,
                                choice.locked,
                            )
                        })
                        .collect(),
                ),
                _ => None,
            })
            .unwrap_or_default()
    }

    struct RecordingPresenceState {
        status: PresenceStatus,
        accepts: bool,
        reject: bool,
    }

    struct RecordingPresence {
        account_id: AccountId,
        state: Rc<RefCell<RecordingPresenceState>>,
    }

    impl RecordingPresence {
        fn new(account_id: AccountId, status: PresenceStatus, accepts: bool) -> Self {
            Self::sharing(account_id, status, accepts).0
        }

        fn sharing(
            account_id: AccountId,
            status: PresenceStatus,
            accepts: bool,
        ) -> (Self, Rc<RefCell<RecordingPresenceState>>) {
            let state = Rc::new(RefCell::new(RecordingPresenceState {
                status,
                accepts,
                reject: false,
            }));
            (
                Self {
                    account_id,
                    state: Rc::clone(&state),
                },
                state,
            )
        }
    }

    impl PresenceProvider for RecordingPresence {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn current_presence(&self) -> Result<PresenceStatus, xbabel_core::ProviderError> {
            Ok(self.state.borrow().status)
        }

        fn accepts_presence_choice(&self) -> bool {
            self.state.borrow().accepts
        }

        fn accept_presence_choice(
            &mut self,
            choice: PresenceStatus,
        ) -> Result<(), xbabel_core::ProviderError> {
            let mut state = self.state.borrow_mut();
            if state.reject || !state.accepts {
                return Err(xbabel_core::ProviderError::new("rejected"));
            }
            state.status = choice;
            Ok(())
        }
    }

    fn presence_marks(
        menu: &[xbabel_core::TrayMenuRow],
    ) -> Vec<(xbabel_core::PresenceStatus, bool)> {
        menu.iter()
            .find_map(|row| match row {
                xbabel_core::TrayMenuRow::Presence { choices, .. } => Some(
                    choices
                        .iter()
                        .map(|choice| (choice.status, choice.marked))
                        .collect(),
                ),
                _ => None,
            })
            .unwrap_or_default()
    }

    fn tray_presence(
        menu: &[xbabel_core::TrayMenuRow],
    ) -> Option<(String, Vec<(xbabel_core::PresenceStatus, String)>)> {
        menu.iter().find_map(|row| match row {
            xbabel_core::TrayMenuRow::Presence { title, choices } => Some((
                title.clone(),
                choices
                    .iter()
                    .map(|choice| (choice.status, choice.label.clone()))
                    .collect(),
            )),
            _ => None,
        })
    }

    fn presence_menu_has_no_quiet_hours(hub: &HubController) -> bool {
        let menu = hub.tray_snapshot().menu;
        let labels = menu_labels(&menu);
        labels.iter().all(|label| {
            !label.contains("Ruhezeiten") && !label.contains("Quiet hours") && label != "QuietHours"
        }) && tray_presence(&menu).is_some_and(|(_, choices)| {
            choices
                .iter()
                .all(|(_, label)| !label.contains("Ruhezeiten") && !label.contains("Quiet hours"))
        })
    }

    fn menu_labels(menu: &[xbabel_core::TrayMenuRow]) -> Vec<String> {
        menu.iter()
            .filter_map(|row| match row {
                xbabel_core::TrayMenuRow::Event { label, .. }
                | xbabel_core::TrayMenuRow::Answer { label }
                | xbabel_core::TrayMenuRow::Reject { label }
                | xbabel_core::TrayMenuRow::Mute { label }
                | xbabel_core::TrayMenuRow::Hangup { label }
                | xbabel_core::TrayMenuRow::Settings { label }
                | xbabel_core::TrayMenuRow::Quit { label } => Some(label.clone()),
                xbabel_core::TrayMenuRow::Presence { title, .. } => Some(title.clone()),
                xbabel_core::TrayMenuRow::PresenceChoice { .. } => None,
                xbabel_core::TrayMenuRow::Separator => None,
            })
            .collect()
    }

    fn sip_hub() -> (HubController, AccountId) {
        use xbabel_core::SipTransport;
        use xbabel_store::InMemorySecretStore;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.add_sip_account(
            "Home",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");
        let account_id = hub.config().sip_endpoints[0].account_id.clone();
        (hub, account_id)
    }

    fn direct_summary(
        account_id: &AccountId,
        id: &str,
        context: ContextKind,
        unread_count: u32,
    ) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: account_id.clone(),
            context,
            kind: ConversationKind::Direct,
            title: id.into(),
            unread_count,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    fn channel_summary(account_id: &AccountId, id: &str, unread_count: u32) -> ChannelSummary {
        ChannelSummary {
            id: id.into(),
            account_id: account_id.clone(),
            title: id.into(),
            unread_count,
            latest_line: String::new(),
        }
    }

    #[test]
    fn sending_fenced_code_exposes_code_block_immediately_on_open_thread() {
        let (mut hub, org) = hub_with_org_call_and_chats();
        hub.attach_org_library_chat(
            TeamsOrgLibraryChat::connected(
                org.clone(),
                vec![ConversationSummary {
                    id: "c1".into(),
                    account_id: org,
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: String::new(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_conversation_messages("c1", Vec::new(), 1_000),
        );
        hub.refresh_live_inbox();
        hub.open_conversation("c1").expect("open");

        hub.send_conversation_text("c1", "Check\n```rust\nlet x = 1;\n```")
            .expect("send");

        let blocks = hub.open_code_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].language.as_deref(), Some("rust"));
        assert_eq!(blocks[0].copy_source, "let x = 1;");
    }

    #[test]
    fn insert_code_fence_targets_empty_line_inside_fence() {
        assert_eq!(insert_code_fence(""), ("```\n\n```".to_string(), 1));
        assert_eq!(
            insert_code_fence("Look"),
            ("Look\n```\n\n```".to_string(), 2)
        );
    }

    #[test]
    fn reaction_emoji_maps_teams_keys_to_unicode() {
        assert_eq!(format_reaction_emoji("heart"), "❤️");
        assert_eq!(format_reaction_emoji("like"), "👍");
        assert_eq!(format_reaction_emoji("laugh"), "😂");
    }

    #[test]
    fn adaptive_card_summary_extracts_text_blocks_and_facts() {
        let card = r#"{"type":"AdaptiveCard","body":[{"type":"TextBlock","text":"Install GitHub"},{"type":"FactSet","facts":[{"title":"Repo","value":"xbabel"}]}]}"#;
        assert_eq!(
            summarize_adaptive_card(card),
            vec!["Install GitHub".to_string(), "Repo: xbabel".to_string()]
        );
    }

    #[test]
    fn adaptive_card_summary_strips_mention_html_and_joins_rich_text_inlines() {
        let card = r#"{"type":"AdaptiveCard","body":[{"type":"TextBlock","text":"Hi <span itemtype=\"http://schema.skype.com/Mention\">Jo Example</span> 👋"},{"type":"RichTextBlock","inlines":[{"type":"TextRun","text":"Run "},{"type":"TextRun","text":"@GitHub subscribe"}]}]}"#;
        assert_eq!(
            summarize_adaptive_card(card),
            vec![
                "Hi Jo Example 👋".to_string(),
                "Run @GitHub subscribe".to_string()
            ]
        );
    }
}
