use super::*;

impl HubController {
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
        let mut first_error: Option<(AccountId, ProviderError)> = None;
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
                        first_error = Some((account_id.clone(), err));
                    }
                }
            }
        }
        if combined_hits.is_empty()
            && let Some((account_id, err)) = first_error
        {
            self.status_error_origin.directory_account = Some(account_id);
            self.directory_search_error = Some(err.message.clone());
            return Err(err);
        }
        self.directory_hits = combined_hits;
        if let Some((account_id, _)) = &first_error {
            self.status_error_origin.directory_account = Some(account_id.clone());
        }
        self.directory_search_error = first_error.map(|(_, err)| err.message);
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
                        self.status_error_origin.directory_account = Some(account_id.clone());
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

    /// Ask for the status of direct counterparts that are not known yet. A started ask counts as
    /// seen, so a refused request waits the same 60 s before it is asked again, not one tick
    /// (live 2026-12-10: Personal `getpresence` posted about once a second).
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
        let mut by_account: Vec<(AccountId, Vec<String>)> = Vec::new();
        for (account_id, participant_id) in asks {
            match by_account.iter_mut().find(|(id, _)| id == &account_id) {
                Some((_, ids)) if !ids.contains(&participant_id) => ids.push(participant_id),
                Some(_) => {}
                None => by_account.push((account_id, vec![participant_id])),
            }
        }
        for (account_id, participant_ids) in by_account {
            if let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
                && provider.begin_direct_presences(&participant_ids)
            {
                for participant_id in participant_ids {
                    self.presence_seen.insert(
                        (account_id.clone(), participant_id),
                        (self.presence_clock, false),
                    );
                }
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
                return Err(ProviderError::new(
                    crate::controller::interface_language::chat_provider_missing(
                        self.interface_language,
                    ),
                ));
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
            return Err(ProviderError::new(
                crate::controller::interface_language::chat_provider_missing(
                    self.interface_language,
                ),
            ));
        };
        match provider.open_directory_person(person) {
            Ok((conversation, participant)) => {
                let written = self.store.upsert_conversation(&conversation);
                self.note_store_write("upsert_conversation", written);
                if let Some(existing) = self.cached_conversations.iter_mut().find(|row| {
                    row.id == conversation.id && row.account_id == conversation.account_id
                }) {
                    *existing = conversation.clone();
                } else {
                    self.cached_conversations.push(conversation.clone());
                }
                self.opened_unlisted
                    .insert((conversation.account_id.clone(), conversation.id.clone()));
                self.conversation_participants
                    .insert(conversation.id.clone(), vec![participant.clone()]);
                self.note_opening();
                self.selected_conversation_account = Some(conversation.account_id.clone());
                self.open_thread = Some(OpenThread {
                    conversation_id: conversation.id.clone(),
                    lines: Vec::new(),
                });
                self.remember_open_row_slot();
                self.chat_error = None;
                Ok((conversation, participant))
            }
            Err(err) => {
                self.status_error_origin.opening = Some(err.message.clone());
                self.chat_error = Some(err.message.clone());
                Err(err)
            }
        }
    }
}
