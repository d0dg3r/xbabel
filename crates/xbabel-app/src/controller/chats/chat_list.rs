use super::*;

/// Observed Teams web client window for the chat list (ADR-0033).
const WEB_WINDOW_SECS: i64 = 183 * 86_400;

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
        let newest_activity = self
            .cached_conversations
            .iter()
            .filter_map(|chat| self.conversation_activity(chat))
            .max();
        // Pin and activity are read once per Conversation: each read is a Provider call that
        // can take a lock, and a comparator would repeat it for every comparison.
        let mut keyed: Vec<(bool, Option<i64>, &ConversationSummary)> = self
            .cached_conversations
            .iter()
            .chain(self.live_jitsi_meeting_chat())
            .filter(|chat| {
                self.context_filter.matches(chat.context)
                    && !self.conversation_is_hidden(chat)
                    && self.conversation_in_web_window(chat, newest_activity)
            })
            .map(|chat| {
                (
                    self.conversation_is_pinned(chat),
                    self.conversation_activity(chat),
                    chat,
                )
            })
            .collect();
        keyed.sort_by(|left, right| {
            right
                .0
                .cmp(&left.0)
                .then_with(|| right.1.cmp(&left.1))
                .then_with(|| left.2.title.cmp(&right.2.title))
        });
        keyed.into_iter().map(|(_, _, chat)| chat).collect()
    }

    /// The Teams web client lists a chat only with activity in the last 183 days, or pinned.
    /// The window counts from the newest activity in the **Hub**, not the wall clock (ADR-0033).
    fn conversation_in_web_window(
        &self,
        chat: &ConversationSummary,
        newest_activity: Option<i64>,
    ) -> bool {
        if self.conversation_is_pinned(chat) {
            return true;
        }
        match (self.conversation_activity(chat), newest_activity) {
            (Some(last_active), Some(newest)) => last_active >= newest - WEB_WINDOW_SECS,
            _ => true,
        }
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

    /// Header for the open list section: its icon and how many of its rows are unread.
    /// Counts follow the active **Context**, not the triage tab or the filter text.
    pub fn chat_list_header(&self) -> ChatListHeader {
        use crate::surface::LucideIcon;
        let conversations_unread = |direct: bool| {
            self.visible_conversations()
                .into_iter()
                .filter(|chat| {
                    let in_section = if direct {
                        matches!(chat.kind, ConversationKind::Direct | ConversationKind::Bot)
                    } else {
                        matches!(
                            chat.kind,
                            ConversationKind::Group | ConversationKind::MeetingChat
                        )
                    };
                    in_section && chat.unread_count > 0
                })
                .count()
        };
        match self.section {
            HubSection::Groups => ChatListHeader {
                icon: LucideIcon::Users,
                unread_rows: conversations_unread(false),
            },
            HubSection::Channels => ChatListHeader {
                icon: LucideIcon::Hash,
                unread_rows: self
                    .visible_channels()
                    .into_iter()
                    .filter(|channel| channel.unread_count > 0)
                    .count(),
            },
            _ => ChatListHeader {
                icon: LucideIcon::MessageSquare,
                unread_rows: conversations_unread(true),
            },
        }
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
                image: self.resolve_channel_image(channel),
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
                    image: self.resolve_conversation_image(chat),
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
        if account_id == &jitsi_hub_account_id() {
            return ProviderKind::Jitsi;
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

    pub(in super::super) fn context_of_account(&self, account_id: &AccountId) -> ContextKind {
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

    pub(in super::super) fn note_older_pages_pending(&mut self, account_id: &AccountId) {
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
    fn note_archive_recheck(&mut self, account_id: &AccountId, list: &[ConversationSummary]) {
        let mut seen = HashSet::new();
        let mut hidden = Vec::new();
        for chat in list {
            if !chat.kind.is_stored() {
                continue;
            }
            if self.conversation_is_hidden(chat) {
                hidden.push(chat.id.clone());
            } else {
                seen.insert(chat.id.clone());
            }
        }
        self.drop_conversations(account_id, &hidden);
        self.archive_seen.insert(account_id.clone(), seen);
        let more = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .is_some_and(|provider| provider.has_older_conversations());
        if more {
            self.archive_recheck.insert(account_id.clone());
        } else {
            self.archive_recheck.remove(account_id);
            self.prune_unseen_conversations(account_id);
        }
    }

    fn recheck_finished_archive(&mut self) {
        let accounts: Vec<AccountId> = self.archive_recheck.iter().cloned().collect();
        for account_id in accounts {
            let listed = {
                let Some(provider) = self
                    .chat_providers
                    .iter()
                    .find(|provider| provider.account_id() == &account_id)
                else {
                    self.archive_recheck.remove(&account_id);
                    self.archive_seen.remove(&account_id);
                    continue;
                };
                provider.load_more_conversations()
            };
            match listed {
                Ok(rows) => {
                    let hidden: Vec<String> = rows
                        .iter()
                        .filter(|chat| self.conversation_is_hidden(chat))
                        .map(|chat| chat.id.clone())
                        .collect();
                    self.drop_conversations(&account_id, &hidden);
                    if let Some(seen) = self.archive_seen.get_mut(&account_id) {
                        for chat in &rows {
                            if chat.kind.is_stored() && !hidden.iter().any(|id| id == &chat.id) {
                                seen.insert(chat.id.clone());
                            }
                        }
                    }
                    let keep: Vec<ConversationSummary> = rows
                        .into_iter()
                        .filter(|chat| !hidden.iter().any(|id| id == &chat.id))
                        .collect();
                    self.append_account_conversations(&account_id, keep);
                    let more = self
                        .chat_providers
                        .iter()
                        .find(|provider| provider.account_id() == &account_id)
                        .is_some_and(|provider| provider.has_older_conversations());
                    if !more {
                        self.archive_recheck.remove(&account_id);
                        self.prune_unseen_conversations(&account_id);
                    }
                }
                Err(err) if err.is_gated() => {
                    self.archive_recheck.remove(&account_id);
                    self.archive_seen.remove(&account_id);
                }
                Err(err) => {
                    self.chat_error = Some(err.message);
                    self.archive_recheck.remove(&account_id);
                    self.archive_seen.remove(&account_id);
                }
            }
        }
    }

    fn prune_unseen_conversations(&mut self, account_id: &AccountId) {
        let Some(seen) = self.archive_seen.get(account_id).cloned() else {
            return;
        };
        let gone: Vec<String> = self
            .cached_conversations
            .iter()
            .filter(|chat| &chat.account_id == account_id && !seen.contains(&chat.id))
            .map(|chat| chat.id.clone())
            .collect();
        self.drop_conversations(account_id, &gone);
        self.archive_seen.remove(account_id);
    }

    fn drop_conversations(&mut self, account_id: &AccountId, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        self.cached_conversations
            .retain(|chat| &chat.account_id != account_id || !ids.iter().any(|id| id == &chat.id));
        if self.selected_conversation_account.as_ref() == Some(account_id)
            && self
                .selected_conversation_id
                .as_ref()
                .is_some_and(|id| ids.iter().any(|gone| gone == id))
        {
            self.selected_conversation_id = None;
        }
        for id in ids {
            let _ = self.store.delete_conversation(account_id, id);
        }
    }

    pub fn ask_conversation_list(&mut self) -> bool {
        let before = self.cached_conversations.len();
        self.continue_older_conversations();
        self.recheck_finished_archive();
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
    pub(in super::super) fn merge_newest_page_conversations(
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
        let incoming_ids: HashSet<String> = list.iter().map(|chat| chat.id.clone()).collect();
        let previous = self
            .newest_page_ids
            .get(account_id)
            .cloned()
            .unwrap_or_default();
        let gone: Vec<String> = previous
            .into_iter()
            .filter(|id| !incoming_ids.contains(id))
            .collect();
        if !gone.is_empty() {
            self.cached_conversations.retain(|chat| {
                &chat.account_id != account_id || !gone.iter().any(|id| id == &chat.id)
            });
            if self.selected_conversation_account.as_ref() == Some(account_id)
                && self
                    .selected_conversation_id
                    .as_ref()
                    .is_some_and(|id| gone.iter().any(|gone_id| gone_id == id))
            {
                self.selected_conversation_id = None;
            }
            for id in &gone {
                let _ = self.store.delete_conversation(account_id, id);
            }
        }
        self.newest_page_ids
            .insert(account_id.clone(), incoming_ids);
        self.note_archive_recheck(account_id, &list);
        for chat in list {
            if !chat.kind.is_stored() || self.conversation_is_hidden(&chat) {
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

    pub(in super::super) fn replace_account_conversations(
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
        for gone in previous
            .iter()
            .filter(|old| !list.iter().any(|chat| chat.id == old.id))
        {
            let _ = self.store.delete_conversation(account_id, &gone.id);
        }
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
        self.newest_page_ids.insert(
            account_id.clone(),
            self.cached_conversations
                .iter()
                .filter(|chat| &chat.account_id == account_id)
                .map(|chat| chat.id.clone())
                .collect(),
        );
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

    pub(in super::super) fn replace_account_channels(
        &mut self,
        account_id: &AccountId,
        list: Vec<ChannelSummary>,
    ) {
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

    pub(in super::super) fn quiet_allows(&self, context: ContextKind, local_hour: u8) -> bool {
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
