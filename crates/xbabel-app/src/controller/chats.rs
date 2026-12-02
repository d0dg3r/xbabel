use chrono::Timelike;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallBanner {
    pub account_id: AccountId,
    pub state: CallState,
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

/// Direct Audio (**Anrufen**) and Video (**Video**) actions on a 1:1 **Conversation** header or **DirectoryPerson** hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectCallActions {
    pub can_dial: bool,
    pub audio_label: &'static str,
    pub video_label: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HubAlert {
    pub badge: bool,
    pub sound: bool,
    pub desktop: bool,
}

/// One **DirectoryPerson** hit plus an optional linked **Person** (never an AddressBook write).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorySearchHit {
    pub directory_person: xbabel_core::DirectoryPerson,
    pub linked_person_id: Option<xbabel_core::PersonId>,
}

impl HubController {
    pub fn visible_conversations(&self) -> Vec<&ConversationSummary> {
        let mut visible: Vec<&ConversationSummary> = self
            .cached_conversations
            .iter()
            .filter(|chat| self.context_filter.matches(chat.context))
            .collect();
        visible.sort_by(|left, right| left.title.cmp(&right.title));
        visible
    }

    /// Org **Channel** list beside Conversations. Empty in Personal Context.
    pub fn visible_channels(&self) -> Vec<&ChannelSummary> {
        if self.context_filter == ContextFilter::Personal {
            return Vec::new();
        }
        let mut visible: Vec<&ChannelSummary> = self.cached_channels.iter().collect();
        visible.sort_by(|left, right| left.title.cmp(&right.title));
        visible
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
            self.session_use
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

    /// Personal Call gate from the library Provider (fails open; no page-bridge substitute).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_personal_library_call(
        &mut self,
        provider: xbabel_teams::personal_chat::TeamsPersonalLibraryCall,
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
    ) -> Result<PresenceStatus, String> {
        self.presence_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .ok_or_else(|| "Kein Presence-Provider".into())
            .and_then(|provider| provider.current_presence().map_err(|err| err.message))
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

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_hotkeys(&mut self, hotkeys: Box<dyn xbabel_core::Hotkeys>) {
        self.hotkeys = Some(hotkeys);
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
            hotkeys.bind(xbabel_core::HotkeyBinding {
                id,
                chord: chord.into(),
            })?;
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

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn sync_tray(&mut self) {
        let state = match self.call_banner.as_ref().map(|b| b.state) {
            Some(CallState::RingingIncoming) => xbabel_core::TrayState::Ringing,
            Some(CallState::Dialing) | Some(CallState::Connected) => xbabel_core::TrayState::InCall,
            _ => xbabel_core::TrayState::Idle,
        };
        if let Some(tray) = self.tray.as_mut() {
            tray.set_state(state);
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
            .call_banner
            .as_ref()
            .map(|b| b.account_id.clone())
            .or_else(|| {
                self.session_use
                    .iter()
                    .find(|(_, use_state)| **use_state == SessionUse::InCall)
                    .map(|(id, _)| id.clone())
            });
        match action {
            xbabel_core::TrayAction::FocusHub => Ok(()),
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

    pub fn directory_hits(&self) -> &[DirectorySearchHit] {
        &self.directory_hits
    }

    /// People search on one **Account**. Matching emails link a **Person**; lists stay put on error.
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

    /// Open a **DirectoryPerson** into a **Conversation** with a **Participant**.
    pub fn open_directory_person(
        &mut self,
        person: &xbabel_core::DirectoryPerson,
    ) -> Result<(ConversationSummary, xbabel_core::Participant), ProviderError> {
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
                if let Some(existing) = self
                    .cached_conversations
                    .iter_mut()
                    .find(|row| row.id == conversation.id)
                {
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
                self.chat_error = None;
                Ok((conversation, participant))
            }
            Err(err) => {
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }

    pub fn open_thread(&self) -> Option<&OpenThread> {
        self.open_thread.as_ref()
    }

    pub fn close_thread(&mut self) {
        self.open_thread = None;
    }

    pub fn call_banner(&self) -> Option<&CallBanner> {
        self.call_banner.as_ref()
    }

    /// Compact active-**Call** top bar when navigating `Today`, `Kalender`, `Chats`, or `Settings`.
    pub fn compact_active_call_bar(&self) -> Option<ActiveCallTopBar> {
        let banner = self.call_banner.as_ref()?;
        if !matches!(banner.state, CallState::Dialing | CallState::Connected) {
            return None;
        }
        if !matches!(
            self.section,
            HubSection::Today | HubSection::Calendar | HubSection::Chats | HubSection::Settings
        ) {
            return None;
        }
        let name = self.account_display_name(&banner.account_id);
        Some(ActiveCallTopBar {
            account_id: banner.account_id.clone(),
            state: banner.state,
            label: self.call_banner_label(banner.state, &name),
            muted: self.call_muted,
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
        match self.call_banner.as_ref().map(|banner| banner.state) {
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
        self.incoming_on_stage
    }

    pub fn call_video_account(&self) -> Option<&AccountId> {
        self.call_video_account.as_ref()
    }

    /// Tiles and shared screen on the Hub **Call** surface (no real media hardware).
    pub fn call_media_surface(&self) -> Option<xbabel_core::CallMediaSurface> {
        let account_id = self.call_video_account.as_ref()?;
        self.call_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .and_then(|provider| provider.call_media())
    }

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

    pub fn refresh_live_inbox(&mut self) {
        self.refresh_live_inbox_at(12);
    }

    pub fn refresh_live_inbox_at(&mut self, local_hour: u8) {
        struct InboxSnapshot {
            account_id: AccountId,
            health: SessionHealth,
            listed: Result<Vec<ConversationSummary>, String>,
            channels: Result<Vec<ChannelSummary>, String>,
        }

        let snapshots: Vec<InboxSnapshot> = self
            .chat_providers
            .iter()
            .map(|provider| InboxSnapshot {
                account_id: provider.account_id().clone(),
                health: provider.session_health(),
                listed: provider.list_conversations().map_err(|err| err.message),
                channels: provider.list_channels().map_err(|err| err.message),
            })
            .collect();

        let mut errors = Vec::new();
        for InboxSnapshot {
            account_id,
            health,
            listed,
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
            let list = match listed {
                Ok(list) => list,
                Err(err) => {
                    errors.push(err);
                    continue;
                }
            };
            if health != SessionHealth::Connected {
                continue;
            }
            if list.is_empty()
                && self
                    .cached_conversations
                    .iter()
                    .any(|chat| chat.account_id == account_id)
            {
                // Keep conversation cache; still refresh channels when the provider answers.
            } else {
                let presence = self
                    .presence_providers
                    .iter()
                    .find(|provider| provider.account_id() == &account_id)
                    .and_then(|provider| provider.current_presence().ok());
                self.replace_account_conversations(&account_id, list, presence, local_hour);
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
                    if err.contains("nicht unterstützt") || err.contains("not researched") {
                        self.replace_account_channels(&account_id, Vec::new());
                    } else {
                        errors.push(err);
                    }
                }
            }
            if self.session_use(&account_id) == SessionUse::Down {
                self.session_use.insert(account_id, SessionUse::TeamsClient);
            }
        }
        self.chat_error = errors
            .into_iter()
            .next()
            .or_else(|| self.teams_start_errors.values().next().cloned());
    }

    pub fn open_conversation(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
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

    fn open_conversation_unread(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id)
            .cloned()
        else {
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
        let lines = provider.latest_messages(conversation_id)?;
        provider.mark_read(conversation_id)?;
        let mut stored = chat.clone();
        stored.unread_count = 0;
        let _ = self.store.upsert_conversation(&stored);
        if let Some(item) = self
            .cached_conversations
            .iter_mut()
            .find(|item| item.id == conversation_id)
        {
            item.unread_count = 0;
        }
        self.open_thread = Some(OpenThread {
            conversation_id: conversation_id.to_string(),
            lines,
        });
        Ok(())
    }

    pub fn send_conversation_text(
        &mut self,
        conversation_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id)
            .cloned()
        else {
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
        let lines = provider.latest_messages(channel_id)?;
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
        self.open_thread = Some(OpenThread {
            conversation_id: channel_id.to_string(),
            lines,
        });
        self.chat_error = None;
        Ok(())
    }

    /// Send plain text in an open **Channel**.
    pub fn send_channel_text(
        &mut self,
        channel_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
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

    fn send_text_on_account(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        if self.session_use(account_id) != SessionUse::TeamsClient {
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
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == target_id
        {
            thread.lines.push(ChatLine {
                id: format!("local-{}", thread.lines.len()),
                body: text.to_string(),
                parts: Vec::new(),
                edited: false,
                deleted: false,
            });
        }
        self.chat_error = None;
        Ok(())
    }

    fn open_target_account_id(&self, target_id: &str) -> Result<AccountId, ProviderError> {
        if let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == target_id)
        {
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

    fn refresh_open_thread_lines(&mut self, target_id: &str) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        let Some(provider) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return Err(ProviderError::new("Kein Chat-Provider für dieses Konto"));
        };
        let lines = provider.latest_messages(target_id)?;
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == target_id
        {
            thread.lines = lines;
        }
        Ok(())
    }

    /// Edit a message on the open Conversation or Channel.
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
    pub fn set_open_typing(&mut self, target_id: &str, active: bool) -> Result<(), ProviderError> {
        self.with_open_chat_provider_mut(target_id, |provider| {
            provider.set_typing(target_id, active)
        })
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
        provider.typing_hints(target_id)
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
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id)
            .map(|chat| chat.context)
            .unwrap_or(ContextKind::Work);
        let allowed = self.quiet_allows(context, local_hour);
        HubAlert {
            badge: true,
            sound: allowed,
            desktop: allowed,
        }
    }

    pub fn can_place_call(&self, conversation_id: &str) -> bool {
        let Some(chat) = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id)
        else {
            return false;
        };
        if !matches!(
            chat.kind,
            ConversationKind::Direct | ConversationKind::Group
        ) {
            return false;
        }
        if self.account_call_busy(&chat.account_id) {
            return false;
        }
        let org = self.config.accounts.iter().any(|account| {
            account.id == chat.account_id && account.provider == ProviderKind::TeamsOrg
        });
        org && self.session_use(&chat.account_id) == SessionUse::TeamsClient
    }

    pub fn place_call(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.place_call_with_media(conversation_id, xbabel_core::CallStartMedia::Audio)
    }

    /// Dial a 1:1 or group **Conversation** with Audio (camera off) or Video (camera on).
    pub fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        if !self.can_place_call(conversation_id) {
            return Err(ProviderError::new(self.settings_call_only_teams_org_direct()));
        }
        let account_id = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id)
            .map(|chat| chat.account_id.clone())
            .ok_or_else(|| ProviderError::new(self.settings_conversation_missing()))?;
        let participants = self
            .conversation_participants
            .get(conversation_id)
            .cloned()
            .unwrap_or_default();
        let result = if !participants.is_empty() {
            let command = xbabel_core::CallCommand::Dial {
                target: xbabel_core::CallTarget::People {
                    conversation_id: conversation_id.to_owned(),
                    callees: participants,
                },
                media,
            };
            let provider = self.call_provider_mut(&account_id)?;
            match provider.dispatch_call_command(command) {
                Err(err) if err.message.starts_with("nicht unterstützt:") => {
                    provider.place_call_with_media(conversation_id, media)
                }
                other => other,
            }
        } else {
            self.call_provider_mut(&account_id)?
                .place_call_with_media(conversation_id, media)
        };
        if let Err(err) = result {
            self.chat_error = Some(err.message.clone());
            return Err(err);
        }
        let state = self
            .call_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
            .and_then(|provider| provider.call_state());
        self.active_call_conversation_id = Some(conversation_id.to_owned());
        self.active_call_camera = matches!(media, xbabel_core::CallStartMedia::Video);
        self.call_muted = false;
        self.apply_reported_call(account_id, state);
        self.chat_error = None;
        Ok(())
    }

    /// Resolve a **DirectoryPerson**'s 1:1 **Conversation** and dial immediately (Audio or Video).
    pub fn call_directory_person(
        &mut self,
        person: &xbabel_core::DirectoryPerson,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        let (conversation, _participant) = self.open_directory_person(person)?;
        self.place_call_with_media(&conversation.id, media)
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active_call_camera(&self) -> bool {
        self.active_call_camera
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active_call_conversation_id(&self) -> Option<&str> {
        self.active_call_conversation_id.as_deref()
    }

    /// Direct **Anrufen** (Audio) and **Video** actions for a **DirectoryPerson** hit.
    pub fn directory_person_call_actions(
        &self,
        person: &xbabel_core::DirectoryPerson,
    ) -> Option<DirectCallActions> {
        let is_org = self.config.accounts.iter().any(|account| {
            account.id == person.account_id && account.provider == ProviderKind::TeamsOrg
        });
        if !is_org {
            return None;
        }
        let can_dial = self.session_use(&person.account_id) == SessionUse::TeamsClient
            && !self.account_call_busy(&person.account_id);
        Some(DirectCallActions {
            can_dial,
            audio_label: self.chats_place_call_label(),
            video_label: self.calls_video_label(),
        })
    }

    /// Direct **Anrufen** (Audio) and **Video** actions for a 1:1 **Conversation** header.
    pub fn conversation_header_call_actions(
        &self,
        conversation_id: &str,
    ) -> Option<DirectCallActions> {
        let chat = self
            .cached_conversations
            .iter()
            .find(|chat| chat.id == conversation_id)?;
        if chat.kind != ConversationKind::Direct {
            return None;
        }
        let is_org = self.config.accounts.iter().any(|account| {
            account.id == chat.account_id && account.provider == ProviderKind::TeamsOrg
        });
        if !is_org {
            return None;
        }
        Some(DirectCallActions {
            can_dial: self.can_place_call(conversation_id),
            audio_label: self.chats_place_call_label(),
            video_label: self.calls_video_label(),
        })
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
        self.apply_reported_call(account_id, state);
        Ok(())
    }

    /// True when this **Account** already has an active or ringing **Call**.
    pub fn account_call_busy(&self, account_id: &AccountId) -> bool {
        matches!(
            self.session_use(account_id),
            SessionUse::InCall | SessionUse::BorrowedByMeeting
        ) || self.call_banner.as_ref().is_some_and(|banner| {
            &banner.account_id == account_id
                && matches!(
                    banner.state,
                    CallState::Dialing | CallState::Connected | CallState::RingingIncoming
                )
        })
    }

    /// True when a Hub **Call** owns audio (blocks new calls and MeetingStage joins).
    pub fn active_call_media(&self) -> bool {
        self.session_use
            .values()
            .any(|use_state| matches!(use_state, SessionUse::InCall))
            || self.call_banner.as_ref().is_some_and(|banner| {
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
                self.call_banner.as_ref().is_some_and(|banner| {
                    banner.account_id == *account_id && banner.state == CallState::Dialing
                })
            })
            .collect();
        for account_id in dialing {
            self.finish_connected_call(account_id);
        }
    }

    pub fn poll_calls(&mut self, local_hour: u8) -> Option<HubAlert> {
        let ringing: Vec<AccountId> = self
            .call_providers
            .iter()
            .filter(|provider| provider.call_state() == Some(CallState::RingingIncoming))
            .map(|provider| provider.account_id().clone())
            .collect();
        let mut alert = None;
        for account_id in ringing {
            let already = self.call_banner.as_ref().is_some_and(|banner| {
                banner.account_id == account_id && banner.state == CallState::RingingIncoming
            });
            if already {
                continue;
            }
            alert = Some(self.receive_incoming_call(&account_id, local_hour));
        }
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
            self.incoming_on_stage = true;
            return HubAlert {
                badge: false,
                sound: false,
                desktop: false,
            };
        }
        // Busy Account still shows the offer; accept ends the active Call, reject leaves it.
        self.call_banner = Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::RingingIncoming,
        });
        self.incoming_on_stage = false;
        let context = self
            .config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.context)
            .unwrap_or(ContextKind::Work);
        let allowed = self.quiet_allows(context, local_hour);
        HubAlert {
            badge: true,
            sound: allowed,
            desktop: allowed,
        }
    }

    pub fn answer_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        self.answer_call_with_media(account_id, xbabel_core::CallStartMedia::Audio)
    }

    pub fn answer_call_with_media(
        &mut self,
        account_id: &AccountId,
        media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        if self.session_use(account_id) == SessionUse::InCall {
            self.call_provider_mut(account_id)?.hangup()?;
        }
        self.call_provider_mut(account_id)?
            .answer_with_media(media)?;
        let accepted_conversation_id = self
            .incoming_offer
            .take()
            .and_then(|(id, offer)| (&id == account_id).then_some(offer.conversation_id))
            .flatten();
        self.active_call_conversation_id = accepted_conversation_id;
        self.active_call_camera = matches!(media, xbabel_core::CallStartMedia::Video);
        self.call_muted = false;
        self.incoming_on_stage = false;
        self.finish_connected_call(account_id.clone());
        Ok(())
    }

    pub fn reject_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        self.call_provider_mut(account_id)?.reject()?;
        self.incoming_offer = None;
        self.incoming_on_stage = false;
        if self.session_use(account_id) == SessionUse::InCall {
            self.call_banner = Some(CallBanner {
                account_id: account_id.clone(),
                state: CallState::Connected,
            });
            return Ok(());
        }
        self.call_banner = None;
        Ok(())
    }

    pub fn hangup_call(&mut self, account_id: &AccountId) -> Result<(), ProviderError> {
        self.call_provider_mut(account_id)?.hangup()?;
        self.call_banner = None;
        self.call_video_account = None;
        self.active_call_conversation_id = None;
        self.active_call_camera = false;
        self.call_muted = false;
        self.incoming_on_stage = false;
        if self.session_use(account_id) == SessionUse::BorrowedByMeeting {
            return Ok(());
        }
        self.session_use
            .insert(account_id.clone(), SessionUse::TeamsClient);
        self.restore_window_after_call(account_id);
        Ok(())
    }

    pub fn mute_call(&mut self, account_id: &AccountId, muted: bool) -> Result<(), ProviderError> {
        self.call_provider_mut(account_id)?.set_muted(muted)?;
        self.call_muted = muted;
        Ok(())
    }

    pub fn is_call_muted(&self) -> bool {
        self.call_muted
    }

    /// Toggle microphone mute in both directions based on current local/server-synced state.
    pub fn toggle_mute(&mut self, account_id: &AccountId) -> Result<bool, ProviderError> {
        let next = !self.call_muted;
        self.mute_call(account_id, next)?;
        Ok(next)
    }

    /// Apply a `CallEvent` from an async calling runtime or provider into Hub state.
    pub fn apply_call_event(&mut self, account_id: AccountId, event: xbabel_core::CallEvent) {
        match event {
            xbabel_core::CallEvent::State(state) => match state {
                CallState::Ended => {
                    if self
                        .call_banner
                        .as_ref()
                        .is_some_and(|banner| banner.account_id == account_id)
                    {
                        self.call_banner = None;
                        self.call_video_account = None;
                        self.active_call_conversation_id = None;
                        self.active_call_camera = false;
                        self.call_muted = false;
                    }
                    if self.session_use(&account_id) == SessionUse::InCall {
                        self.session_use
                            .insert(account_id.clone(), SessionUse::TeamsClient);
                        self.restore_window_after_call(&account_id);
                    }
                }
                other => self.apply_reported_call(account_id, Some(other)),
            },
            xbabel_core::CallEvent::Muted(muted) => {
                self.call_muted = muted;
            }
            xbabel_core::CallEvent::Camera(camera) => {
                self.active_call_camera = camera;
            }
            xbabel_core::CallEvent::Failed(message) => {
                self.chat_error = Some(message);
            }
            xbabel_core::CallEvent::IncomingRing(offer) => {
                let alert = self.receive_incoming_call_offer(
                    &account_id,
                    offer,
                    Local::now().hour() as u8,
                );
                self.message_alerts.push(alert);
            }
            xbabel_core::CallEvent::RingEnded { ring_id, .. } => {
                let matches = self
                    .incoming_offer
                    .as_ref()
                    .is_some_and(|(id, offer)| id == &account_id && offer.ring_id == ring_id);
                if matches {
                    self.incoming_offer = None;
                    self.incoming_on_stage = false;
                    if self.session_use(&account_id) == SessionUse::InCall {
                        self.call_banner = Some(CallBanner {
                            account_id,
                            state: CallState::Connected,
                        });
                    } else if self
                        .call_banner
                        .as_ref()
                        .is_some_and(|b| b.account_id == account_id && b.state == CallState::RingingIncoming)
                    {
                        self.call_banner = None;
                    }
                }
            }
            xbabel_core::CallEvent::Progress(_)
            | xbabel_core::CallEvent::Renegotiating { .. }
            | xbabel_core::CallEvent::Media(_)
            | xbabel_core::CallEvent::Notice(_) => {}
        }
    }

    pub(crate) fn session_use(&self, account_id: &AccountId) -> SessionUse {
        self.session_use
            .get(account_id)
            .copied()
            .unwrap_or(SessionUse::Down)
    }

    pub(crate) fn blocks_teams_join(&self, account_id: &AccountId) -> bool {
        self.session_use(account_id) == SessionUse::InCall
    }

    pub(crate) fn mark_session_borrowed(&mut self, account_id: &AccountId) {
        self.session_use
            .insert(account_id.clone(), SessionUse::BorrowedByMeeting);
    }

    pub(crate) fn mark_session_teams_client(&mut self, account_id: &AccountId) {
        self.session_use
            .insert(account_id.clone(), SessionUse::TeamsClient);
    }

    pub(crate) fn restore_session_use(&mut self, account_id: &AccountId, previous: SessionUse) {
        self.session_use.insert(account_id.clone(), previous);
    }

    pub(crate) fn apply_reported_call(&mut self, account_id: AccountId, state: Option<CallState>) {
        match state {
            Some(CallState::Connected) => self.finish_connected_call(account_id),
            Some(CallState::Dialing) => {
                self.call_video_account = None;
                self.call_banner = Some(CallBanner {
                    account_id,
                    state: CallState::Dialing,
                });
            }
            _ => {}
        }
    }

    fn finish_connected_call(&mut self, account_id: AccountId) {
        if self.session_use(&account_id) == SessionUse::BorrowedByMeeting {
            return;
        }
        self.session_use
            .insert(account_id.clone(), SessionUse::InCall);
        self.call_banner = Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::Connected,
        });
        self.call_video_account = Some(account_id.clone());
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
                .find(|item| item.id == chat.id)
                .map(|item| item.unread_count)
                .unwrap_or(0);
            if chat.unread_count > prior_unread {
                let allowed = self.quiet_allows(chat.context, local_hour);
                self.message_alerts.push(HubAlert {
                    badge: true,
                    sound: allowed,
                    desktop: allowed,
                });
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

    fn chat_account_disabled(&self, account_id: &AccountId) -> bool {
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
