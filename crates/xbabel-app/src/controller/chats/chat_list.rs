use super::*;

/// Observed Teams web client window for the chat list (ADR-0033).
const WEB_WINDOW_SECS: i64 = 183 * 86_400;

impl HubController {
    /// Chats, Groups, and Channels each show `All | Unread | @Mentioned`.
    pub fn list_shows_triage(&self) -> bool {
        matches!(
            self.section,
            HubSection::Chats | HubSection::Groups | HubSection::Channels
        )
    }

    pub fn chat_triage_tab(&self) -> ChatTriageTab {
        match self.section {
            HubSection::Groups => self.groups_triage_tab,
            HubSection::Channels => self.channels_triage_tab,
            _ => self.chat_triage_tab,
        }
    }

    pub fn set_chat_triage_tab(&mut self, tab: ChatTriageTab) {
        match self.section {
            HubSection::Groups => self.groups_triage_tab = tab,
            HubSection::Channels => self.channels_triage_tab = tab,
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
        let rows: Vec<(AccountId, String)> = match self.section {
            HubSection::Chats => self
                .chat_list_rows()
                .into_iter()
                .map(|row| (row.account_id, row.conversation_id))
                .collect(),
            HubSection::Groups => self
                .group_list_rows()
                .into_iter()
                .map(|row| (row.account_id, row.conversation_id))
                .collect(),
            HubSection::Channels => self
                .channel_list_rows()
                .into_iter()
                .map(|row| (row.account_id, row.channel_id))
                .collect(),
            _ => return false,
        };
        if rows.is_empty() {
            return false;
        }
        let len = rows.len();
        let account = self.selected_conversation_account.as_ref();
        let unopened = self
            .unopened_step
            .as_ref()
            .and_then(|step| rows.iter().position(|row| row == step));
        let selected = self.selected_conversation_id().and_then(|current| {
            let at = |on: &dyn Fn(&AccountId) -> bool| {
                rows.iter().position(|(row, id)| id == current && on(row))
            };
            // A row that did not open leaves the Account of the open one selected.
            at(&|row| account.is_none_or(|account| account == row)).or_else(|| at(&|_| true))
        });
        let current = unopened.or(selected);
        let next_idx = match current {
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
        let (account_id, next_id) = rows[next_idx].clone();
        self.selected_conversation_id = Some(next_id.clone());
        let saved_error = self.chat_error.clone();
        let opened = if self.section == HubSection::Channels {
            self.open_account_channel(&account_id, &next_id)
        } else {
            self.open_account_conversation(&account_id, &next_id)
        };
        if opened.is_err() {
            self.unopened_step = Some((account_id, next_id));
            self.chat_error = saved_error;
        }
        true
    }

    pub fn chat_triage_counts(&self) -> ChatTriageCounts {
        if self.section == HubSection::Channels {
            let base = self.channel_query_matches();
            return ChatTriageCounts {
                all: base.len(),
                unread: base
                    .iter()
                    .filter(|channel| channel.unread_count > 0)
                    .count(),
                mentions: base
                    .iter()
                    .filter(|channel| contains_chat_mention(&channel.latest_line))
                    .count(),
            };
        }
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

    pub(super) fn conversation_is_hidden(&self, chat: &ConversationSummary) -> bool {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == &chat.account_id)
            .is_some_and(|provider| provider.conversation_hidden(&chat.id))
    }

    fn conversation_activity(&self, chat: &ConversationSummary) -> Option<i64> {
        self.conversation_activity_on(&chat.account_id, &chat.id)
    }

    /// Epoch seconds of the latest message on a **Conversation** or **Channel**, if the **Provider** has it.
    pub(in super::super) fn conversation_activity_on(
        &self,
        account_id: &AccountId,
        id: &str,
    ) -> Option<i64> {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .and_then(|provider| provider.latest_message_epoch_secs(id))
    }

    fn chat_preview(&self, chat: &xbabel_core::ConversationSummary) -> String {
        let latest = self.latest_line_shown(&chat.latest_line);
        let split = self.message_splitter(&chat.account_id);
        let body = chat_list_preview(latest, self.chats_code_block_label(), split);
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
        let icon = match self.section {
            HubSection::Groups => LucideIcon::MessagesSquare,
            HubSection::Channels => LucideIcon::Hash,
            _ => LucideIcon::MessageSquare,
        };
        ChatListHeader {
            icon,
            unread_rows: self.unread_rows_in(self.section),
        }
    }

    /// Unread rows of one list section in the active **Context**: the number the list header
    /// and the rail badge show. A row counts once, however many messages it has unread.
    pub(crate) fn unread_rows_in(&self, section: HubSection) -> usize {
        if section == HubSection::Channels {
            return self
                .visible_channels()
                .into_iter()
                .filter(|channel| channel.unread_count > 0)
                .count();
        }
        let in_section = |kind: ConversationKind| match section {
            HubSection::Groups => matches!(
                kind,
                ConversationKind::Group | ConversationKind::MeetingChat
            ),
            _ => matches!(kind, ConversationKind::Direct | ConversationKind::Bot),
        };
        self.visible_conversations()
            .into_iter()
            .filter(|chat| in_section(chat.kind) && chat.unread_count > 0)
            .count()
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
        self.channel_query_matches()
            .into_iter()
            .filter(|channel| match self.channels_triage_tab {
                ChatTriageTab::All => true,
                ChatTriageTab::Unread => channel.unread_count > 0,
                ChatTriageTab::Mentions => contains_chat_mention(&channel.latest_line),
            })
            .map(|channel| ChannelListRow {
                channel_id: channel.id.clone(),
                account_id: channel.account_id.clone(),
                title: channel.title.clone(),
                provider_micro_icon: crate::surface::provider_micro_icon(
                    &self.provider_of_account(&channel.account_id),
                ),
                time: chat_list_time(
                    self.conversation_activity_on(&channel.account_id, &channel.id),
                ),
                image: self.resolve_channel_image(channel),
                latest_line: self.latest_line_shown(&channel.latest_line).to_owned(),
                unread_count: channel.unread_count,
                selected: self.selected_conversation_id() == Some(channel.id.as_str())
                    && self
                        .selected_conversation_account
                        .as_ref()
                        .is_none_or(|account| account == &channel.account_id),
            })
            .collect()
    }

    /// **Channel**s of the active **Context** that match the Channels filter text.
    fn channel_query_matches(&self) -> Vec<&ChannelSummary> {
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
                    || self
                        .latest_line_shown(&channel.latest_line)
                        .to_lowercase()
                        .contains(&needle)
                    || self
                        .account_display_name(&channel.account_id)
                        .to_lowercase()
                        .contains(&needle)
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
                    || self
                        .latest_line_shown(&chat.latest_line)
                        .to_lowercase()
                        .contains(&needle)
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
                let presence = self.direct_presence(chat);
                let mentioned = contains_chat_mention(&chat.latest_line);
                let title = self.conversation_row_title(chat);
                ChatListRow {
                    conversation_id: chat.id.clone(),
                    account_id: chat.account_id.clone(),
                    initials: monogram(&title),
                    title,
                    account_badge: self.account_display_name(&chat.account_id),
                    provider,
                    provider_micro_icon,
                    presence_label: presence.map(|status| self.presence_label(status)),
                    presence,
                    direct_participant_email: Self::direct_participant_email_line(chat),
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

    /// A row never renders blank: the **Conversation** name, else its **Participant** names,
    /// else «Unbenannter Chat».
    pub(crate) fn conversation_row_title(&self, chat: &ConversationSummary) -> String {
        if !chat.title.trim().is_empty() {
            return chat.title.clone();
        }
        let names = self.conversation_participant_names(chat);
        if !names.is_empty() {
            return names.join(", ");
        }
        match self.interface_language {
            InterfaceLanguage::German => "Unbenannter Chat",
            InterfaceLanguage::English => "Untitled chat",
        }
        .to_string()
    }

    /// Other **Participant**s the **Hub** already holds lines from, in order of first message.
    fn conversation_participant_names(&self, chat: &ConversationSummary) -> Vec<String> {
        let mut lines: Vec<ChatLine> = Vec::new();
        if let Some((id, remembered)) = self
            .stream
            .remembered_on(stream::Stream::icon_for(chat.kind))
            && id == chat.id
        {
            lines = remembered;
        }
        if let Some(open) = self
            .open_thread
            .as_ref()
            .filter(|open| open.conversation_id == chat.id)
        {
            lines.extend(open.lines.iter().cloned());
        }
        let mut names: Vec<String> = Vec::new();
        for name in lines
            .iter()
            .filter(|line| !line.from_self)
            .filter_map(|line| line.sender_name.as_deref())
            .map(str::trim)
            .filter(|name| !name.is_empty())
        {
            if !names.iter().any(|known| known == name) {
                names.push(name.to_string());
            }
        }
        names
    }

    /// How the **Provider** of this account marks code in a message. Slack sends no HTML: a tag
    /// there is a word someone typed.
    pub(super) fn message_splitter(
        &self,
        account_id: &AccountId,
    ) -> fn(&str) -> xbabel_core::SplitMessage {
        if self.provider_of_account(account_id) == ProviderKind::Slack {
            xbabel_core::split_message_fenced_blocks
        } else {
            xbabel_core::split_message_code_blocks
        }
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

    /// The one-second tick refreshes the stream. It does not see a page number.
    pub fn refresh_stream(&mut self, local_hour: u8) -> bool {
        self.last_tick_local_hour = Some(local_hour);
        let changed = self.apply_background_inbox_refresh(local_hour);
        let open_changed = self.apply_open_slack_latest_page();
        self.log_status_error_change();
        changed || open_changed
    }

    /// The one-second tick refreshes the active search the shared field reads.
    pub fn refresh_search(&mut self) -> bool {
        let changed = self.apply_background_directory_search();
        self.log_status_error_change();
        changed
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
        self.forget_listed_openings(account_id, &list);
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
                let written = self.store.delete_conversation(account_id, id);
                self.note_store_write("delete_conversation", written);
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
                    account_id: Some(chat.account_id.clone()),
                    conversation_id: Some(chat.id.clone()),
                });
            }
            let written = self.store.upsert_conversation(&chat);
            self.note_store_write("upsert_conversation", written);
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
        self.forget_listed_openings(account_id, &list);
        let unlisted = &self.opened_unlisted;
        let stays = |chat: &ConversationSummary| {
            unlisted.contains(&(chat.account_id.clone(), chat.id.clone()))
        };
        self.cached_conversations
            .retain(|chat| &chat.account_id != account_id || stays(chat));
        let gone: Vec<&ConversationSummary> = previous
            .iter()
            .filter(|old| !stays(old) && !list.iter().any(|chat| chat.id == old.id))
            .collect();
        for gone in gone {
            let written = self.store.delete_conversation(account_id, &gone.id);
            self.note_store_write("delete_conversation", written);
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
                    account_id: Some(chat.account_id.clone()),
                    conversation_id: Some(chat.id.clone()),
                });
            }
            let written = self.store.upsert_conversation(&chat);
            self.note_store_write("upsert_conversation", written);
            self.cached_conversations.push(chat);
        }
        self.newest_page_ids.insert(
            account_id.clone(),
            self.cached_conversations
                .iter()
                .filter(|chat| {
                    &chat.account_id == account_id
                        && !self
                            .opened_unlisted
                            .contains(&(account_id.clone(), chat.id.clone()))
                })
                .map(|chat| chat.id.clone())
                .collect(),
        );
    }

    /// An opened 1:1 the list names now follows the list like every other row.
    fn forget_listed_openings(&mut self, account_id: &AccountId, list: &[ConversationSummary]) {
        self.opened_unlisted
            .retain(|(account, id)| account != account_id || !list.iter().any(|c| &c.id == id));
    }

    pub(in super::super) fn replace_account_channels(
        &mut self,
        account_id: &AccountId,
        list: Vec<ChannelSummary>,
    ) {
        self.cached_channels
            .retain(|channel| &channel.account_id != account_id);
        for channel in list {
            let written = self.store.upsert_channel(&channel);
            self.note_store_write("upsert_channel", written);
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
