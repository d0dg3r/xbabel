use super::*;

impl HubController {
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
        let (peer_label, own_name) = self.resolve_open_stream_authors(&open.conversation_id);
        let own_label = self.chats_own_sender_label().to_string();
        let peer_initials = monogram(&peer_label);
        let own_initials = monogram(&own_name);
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
            other => super::provider_plain_name(other),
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
        let is_direct = self
            .conversation_for(&open.conversation_id)
            .is_some_and(|chat| chat.kind == ConversationKind::Direct);
        let file_label = self.chats_file_label();
        let lines: Vec<ChatLine> = open
            .lines
            .iter()
            .map(|line| {
                let mut shown = line.clone();
                if shown.body == xbabel_slack::SLACK_FILE_LATEST_LINE {
                    shown.body = file_label.to_string();
                }
                shown
            })
            .collect();
        Some(stream::Stream::assemble(
            &open.conversation_id,
            &title,
            &lines,
            &peer,
            (self.chats_own_sender_label(), &own),
            self.resolve_open_stream_header_image(&open.conversation_id),
            is_direct,
            |line| self.resolve_chat_line_sender_image(line),
        ))
    }

    fn list_icon(section: HubSection) -> Option<HubSection> {
        match section {
            HubSection::Chats | HubSection::Groups | HubSection::Channels => Some(section),
            _ => None,
        }
    }

    pub(in super::super) fn open_row_owner(&self, id: &str) -> Option<HubSection> {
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
    pub(in super::super) fn snapshot_active_icon_open(&mut self) {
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
    pub(in super::super) fn publish_active_icon_open(&mut self) {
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

    pub(in super::super) fn remember_open_row_slot(&mut self) {
        let Some(open) = self.open_thread.clone() else {
            return;
        };
        let Some(owner) = self.open_row_owner(&open.conversation_id) else {
            return;
        };
        self.note_open_on(owner, &open);
    }

    pub(in super::super) fn remember_open_row(&mut self) {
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
        let initials = monogram(&display_name);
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

    /// Tests: refreshes the live inbox and waits for the background part. The shell never
    /// calls it; the tick's refresh takes a finished one.
    #[cfg(test)]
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

    #[cfg(test)]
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
        self.last_stream_local_hour = Some(local_hour);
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
                    .unwrap_or_else(|| {
                        if self
                            .config
                            .slack_accounts
                            .iter()
                            .any(|account| account.account_id == account_id)
                        {
                            SessionHealth::Connected
                        } else {
                            provider.session_health()
                        }
                    });
                let from_page_one =
                    health == SessionHealth::Connected && provider.has_conversation_list();
                let finished = provider.take_background_inbox_refresh();
                let from_background = finished.is_some();
                let walk_pending = self.older_pages_pending.contains(&account_id)
                    || self.archive_walks.contains_key(&account_id);
                let background = if !start_background {
                    from_background || provider.background_inbox_refresh_pending()
                } else if walk_pending {
                    false
                } else {
                    provider.begin_background_inbox_refresh()
                };
                let listed = if let Some(result) = finished {
                    Some(result.map_err(|err| err.message))
                } else if background || !start_background || walk_pending {
                    // While an archive walk runs, the list would show its pages early.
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
                    errors.push((account_id, err));
                    continue;
                }
            };
            if health != SessionHealth::Connected {
                continue;
            }
            if let Some(message) = list_error {
                errors.push((account_id.clone(), message));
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
                        errors.push((account_id.clone(), err.message));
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
            let first = errors.into_iter().next();
            self.status_error_origin.inbox = first.clone();
            self.chat_error = first
                .map(|(_, message)| message)
                .or_else(|| self.teams_start_errors.values().next().cloned())
                .or(presence_rejection);
        }
        applied_background
    }

    pub fn open_conversation(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.open_conversation_of(None, conversation_id)
    }

    /// Prepend the previous message page on the open Conversation.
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
            return Err(ProviderError::new(
                crate::controller::interface_language::chat_provider_missing(
                    self.interface_language,
                ),
            ));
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
            Ok(mark_error) => {
                self.chat_error = mark_error;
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
            .or_else(|| {
                self.live_jitsi_meeting_chat()
                    .filter(|chat| chat.id == conversation_id)
            })
    }

    fn open_conversation_unread(
        &mut self,
        conversation_id: &str,
    ) -> Result<Option<String>, ProviderError> {
        let Some(chat) = self.conversation_for(conversation_id).cloned() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        if chat.account_id == jitsi_hub_account_id() {
            self.open_jitsi_meeting_chat(&chat.id);
            return Ok(None);
        }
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
        let slack = self.provider_of_account(&chat.account_id) == ProviderKind::Slack;
        if slack
            && self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &chat.account_id)
                .is_some_and(|provider| provider.begin_background_open(conversation_id))
        {
            return self.begin_slack_conversation_open(chat);
        }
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
        let mark = provider.mark_read(conversation_id);
        if let Err(err) = &mark
            && !err.is_gated()
            && !slack
        {
            return Err(err.clone());
        }
        let mark_failed = mark.as_ref().err().is_some_and(|err| !err.is_gated());
        let mut stored = chat.clone();
        if !mark_failed {
            stored.unread_count = 0;
        }
        // Noted once `provider` is no longer borrowed, below.
        let written = self.store.upsert_conversation(&stored);
        if !mark_failed
            && let Some(item) = self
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
        self.note_store_write("upsert_conversation", written);
        self.remember_open_row();
        self.request_open_thread_media();
        Ok(mark
            .err()
            .filter(|err| !err.is_gated())
            .map(|err| err.message))
    }
}
