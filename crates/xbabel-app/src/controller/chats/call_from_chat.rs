use super::*;

impl HubController {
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

    /// Every tick: takes the incoming offers and page call ends the **Provider**s finished
    /// reading. A Provider answers what its background read finished; none waits for a page.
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
        // A page call end carries the events the page reported with it, such as how a placed
        // **Call** ended (call-tones ticket 04): they reach the **Call** before it ends.
        let ended: Vec<(AccountId, Vec<xbabel_core::CallEvent>)> = self
            .call_providers
            .iter_mut()
            .filter_map(|provider| {
                provider
                    .page_call_ended()
                    .then(|| (provider.account_id().clone(), provider.drain_call_events()))
            })
            .collect();
        for (account_id, events) in ended {
            let showing = self
                .call
                .call_banner
                .as_ref()
                .is_some_and(|banner| banner.account_id == account_id);
            if !showing {
                continue;
            }
            for event in events {
                self.apply_call_event(account_id.clone(), event);
            }
            if self
                .incoming_offer
                .as_ref()
                .is_some_and(|(id, _)| id == &account_id)
            {
                self.incoming_offer = None;
            }
            self.end_call(&account_id);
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
        // The hour comes first: the banner change asks for the Ringtone, and Quiet Hours read it.
        self.ringing_local_hour = Some(local_hour);
        // Busy Account still shows the offer; accept ends the active Call, reject leaves it.
        self.set_call_banner(Some(CallBanner {
            account_id: account_id.clone(),
            state: CallState::RingingIncoming,
        }));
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
}
