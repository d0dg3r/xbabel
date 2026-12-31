use super::*;

fn field_query_rank(field: &str, query: &str, words: &[String]) -> Option<u8> {
    let field = field.to_lowercase();
    let query = query.to_lowercase();
    if field == query {
        return Some(0);
    }
    if !query.is_empty() && field.starts_with(&query) {
        return Some(1);
    }
    let words_here = words.iter().all(|word| field.contains(word.as_str()));
    if words_here || (!query.is_empty() && field.contains(&query)) {
        return Some(2);
    }
    None
}

fn conversation_query_rank(title: &str, email: Option<&str>, query: &str, words: &[String]) -> u8 {
    let title_rank = field_query_rank(title, query, words);
    let email_rank = email.and_then(|email| field_query_rank(email, query, words));
    title_rank.into_iter().chain(email_rank).min().unwrap_or(3)
}

fn conversation_query_matches(title: &str, email: Option<&str>, words: &[String]) -> bool {
    let title = title.to_lowercase();
    let email = email.map(str::to_lowercase);
    words.iter().all(|word| {
        title.contains(word.as_str())
            || email
                .as_ref()
                .is_some_and(|email| email.contains(word.as_str()))
    })
}

fn person_query_rank(
    name: &str,
    emails: &[String],
    phones: &[String],
    query: &str,
    words: &[String],
) -> u8 {
    let mut best = field_query_rank(name, query, words);
    for field in emails.iter().chain(phones.iter()) {
        let rank = field_query_rank(field, query, words);
        best = match (best, rank) {
            (Some(current), Some(next)) => Some(current.min(next)),
            (Some(current), None) => Some(current),
            (None, next) => next,
        };
    }
    best.unwrap_or(3)
}

fn person_query_matches(
    name: &str,
    emails: &[String],
    phones: &[String],
    words: &[String],
) -> bool {
    let name = name.to_lowercase();
    let emails: Vec<String> = emails.iter().map(|email| email.to_lowercase()).collect();
    let phones: Vec<String> = phones.iter().map(|phone| phone.to_lowercase()).collect();
    words.iter().all(|word| {
        name.contains(word.as_str())
            || emails.iter().any(|email| email.contains(word.as_str()))
            || phones.iter().any(|phone| phone.contains(word.as_str()))
    })
}

impl HubController {
    /// The pending palette query, once: the shell reads it at start and it is gone after.
    pub fn take_pending_palette_query(&mut self) -> Option<String> {
        self.pending_palette_query.take()
    }

    pub fn search_palette(&self, query: &str) -> Result<Vec<PaletteItem>, StoreError> {
        let trimmed = query.trim();
        let needle = trimmed.to_lowercase();
        let new_event = match self.interface_language {
            InterfaceLanguage::German => "Neuer Termin",
            InterfaceLanguage::English => "New event",
        };
        let join_next = match self.interface_language {
            InterfaceLanguage::German => "Nächstes Meeting beitreten",
            InterfaceLanguage::English => "Join next meeting",
        };
        let jump_today = match self.interface_language {
            InterfaceLanguage::German => "Heute",
            InterfaceLanguage::English => "Today",
        };
        let sync_now = match self.interface_language {
            InterfaceLanguage::German => "Kalender jetzt syncen",
            InterfaceLanguage::English => "Sync calendar now",
        };
        let context_all = match self.interface_language {
            InterfaceLanguage::German => "Kontext: Alle",
            InterfaceLanguage::English => "Context: All",
        };
        let context_work = match self.interface_language {
            InterfaceLanguage::German => "Kontext: Arbeit",
            InterfaceLanguage::English => "Context: Work",
        };
        let context_personal = match self.interface_language {
            InterfaceLanguage::German => "Kontext: Privat",
            InterfaceLanguage::English => "Context: Personal",
        };
        let new_event_hint = match self.interface_language {
            InterfaceLanguage::German => "Kalender · Neuer Termin",
            InterfaceLanguage::English => "Calendar · New event",
        };
        let join_next_hint = match self.interface_language {
            InterfaceLanguage::German => "Smart-Join · Nächstes Meeting",
            InterfaceLanguage::English => "Smart-Join · Join Next",
        };
        let sync_hint = match self.interface_language {
            InterfaceLanguage::German => "Jetzt synchronisieren",
            InterfaceLanguage::English => "Sync Now",
        };
        let today_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Heute",
            InterfaceLanguage::English => "Navigation · Today",
        };
        let context_hint = match self.interface_language {
            InterfaceLanguage::German => "Kontext wechseln",
            InterfaceLanguage::English => "Switch Context",
        };
        let open_calendar = match self.interface_language {
            InterfaceLanguage::German => "Kalender",
            InterfaceLanguage::English => "Calendar",
        };
        let calendar_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Kalender",
            InterfaceLanguage::English => "Navigation · Calendar",
        };
        let chats_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Chats",
            InterfaceLanguage::English => "Navigation · Chats",
        };
        let groups_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Gruppen",
            InterfaceLanguage::English => "Navigation · Groups",
        };
        let channels_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Kanäle",
            InterfaceLanguage::English => "Navigation · Channels",
        };
        let personen_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Personen",
            InterfaceLanguage::English => "Navigation · Personen",
        };
        let calls_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Calls",
            InterfaceLanguage::English => "Navigation · Calls",
        };
        let drafts_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Entwürfe",
            InterfaceLanguage::English => "Navigation · Drafts",
        };
        let settings_hint = match self.interface_language {
            InterfaceLanguage::German => "Navigation · Einstellungen",
            InterfaceLanguage::English => "Navigation · Settings",
        };

        let catalog: [(
            &'static str,
            &'static str,
            &'static str,
            &'static str,
            QuickCommand,
        ); 15] = [
            (
                "cmd-new-event",
                new_event,
                new_event_hint,
                "neuer termin new event create erstellen",
                QuickCommand::NewEvent,
            ),
            (
                "cmd-join-next",
                join_next,
                join_next_hint,
                "naechstes nächstes meeting join beitreten call stage",
                QuickCommand::JoinNextMeeting,
            ),
            (
                "cmd-sync-now",
                sync_now,
                sync_hint,
                "sync aktualisieren refresh kalender",
                QuickCommand::SyncNow,
            ),
            (
                "cmd-jump-today",
                jump_today,
                today_hint,
                "heute today jump",
                QuickCommand::JumpToday,
            ),
            (
                "cmd-open-calendar",
                open_calendar,
                calendar_hint,
                "kalender calendar",
                QuickCommand::OpenSection(HubSection::Calendar),
            ),
            (
                "cmd-open-chats",
                self.rail_hover_name(HubSection::Chats),
                chats_hint,
                "chats",
                QuickCommand::OpenSection(HubSection::Chats),
            ),
            (
                "cmd-open-groups",
                self.rail_hover_name(HubSection::Groups),
                groups_hint,
                "gruppen groups",
                QuickCommand::OpenSection(HubSection::Groups),
            ),
            (
                "cmd-open-channels",
                self.rail_hover_name(HubSection::Channels),
                channels_hint,
                "kanaele kanäle channels",
                QuickCommand::OpenSection(HubSection::Channels),
            ),
            (
                "cmd-open-personen",
                self.rail_hover_name(HubSection::Personen),
                personen_hint,
                "personen people",
                QuickCommand::OpenSection(HubSection::Personen),
            ),
            (
                "cmd-open-calls",
                self.rail_hover_name(HubSection::Calls),
                calls_hint,
                "calls anrufe",
                QuickCommand::OpenSection(HubSection::Calls),
            ),
            (
                "cmd-open-drafts",
                self.rail_hover_name(HubSection::Drafts),
                drafts_hint,
                "entwuerfe entwürfe drafts",
                QuickCommand::OpenSection(HubSection::Drafts),
            ),
            (
                "cmd-open-settings",
                self.rail_hover_name(HubSection::Settings),
                settings_hint,
                "einstellungen settings",
                QuickCommand::OpenSection(HubSection::Settings),
            ),
            (
                "cmd-ctx-all",
                context_all,
                context_hint,
                "kontext context alle all switch",
                QuickCommand::SwitchContext(ContextFilter::All),
            ),
            (
                "cmd-ctx-work",
                context_work,
                context_hint,
                "kontext context arbeit work switch",
                QuickCommand::SwitchContext(ContextFilter::Work),
            ),
            (
                "cmd-ctx-personal",
                context_personal,
                context_hint,
                "kontext context privat personal switch",
                QuickCommand::SwitchContext(ContextFilter::Personal),
            ),
        ];

        let mut command_items: Vec<PaletteItem> = catalog
            .into_iter()
            .filter(|(_, label, hint, keywords, _)| {
                needle.is_empty()
                    || label.to_lowercase().contains(&needle)
                    || hint.to_lowercase().contains(&needle)
                    || keywords.contains(&needle)
            })
            .map(|(id, label, hint, _, action)| PaletteItem::Command {
                id,
                label,
                hint,
                action,
            })
            .collect();

        let account_contexts = self.account_context_map();
        let out_of_view_sources = self.out_of_view_source_set();
        let known_sources = self.known_source_set();

        let mut event_candidates: Vec<UnifiedEvent> = if trimmed.is_empty() {
            let now_secs = Utc::now().timestamp();
            let mut upcoming: Vec<UnifiedEvent> = self
                .cached_events
                .iter()
                .filter(|ev| ev.end_epoch_secs >= now_secs)
                .filter(|ev| {
                    self.event_visible_with_lookup(
                        ev,
                        &account_contexts,
                        &out_of_view_sources,
                        &known_sources,
                    )
                })
                .cloned()
                .collect();
            upcoming.sort_by_key(|ev| ev.start_epoch_secs);
            if upcoming.is_empty() {
                upcoming = self
                    .cached_events
                    .iter()
                    .filter(|ev| {
                        self.event_visible_with_lookup(
                            ev,
                            &account_contexts,
                            &out_of_view_sources,
                            &known_sources,
                        )
                    })
                    .cloned()
                    .collect();
                upcoming.sort_by_key(|ev| std::cmp::Reverse(ev.start_epoch_secs));
            }
            upcoming.truncate(6);
            upcoming
        } else {
            let mut hits: Vec<UnifiedEvent> = self
                .store
                .search_events(trimmed)?
                .into_iter()
                .filter(|ev| {
                    self.event_visible_with_lookup(
                        ev,
                        &account_contexts,
                        &out_of_view_sources,
                        &known_sources,
                    )
                })
                .collect();
            hits.sort_by_key(|ev| {
                let lower = ev.title.to_lowercase();
                let rank = if lower == needle {
                    0u8
                } else if lower.starts_with(&needle) {
                    1u8
                } else {
                    2u8
                };
                (rank, ev.start_epoch_secs)
            });
            hits.truncate(12);
            hits
        };

        let query_words: Vec<String> = trimmed
            .split_whitespace()
            .map(|word| word.to_lowercase())
            .collect();
        let mut conversation_items = Vec::new();
        if !trimmed.is_empty() {
            let mut ranked = Vec::new();
            for chat in self.visible_conversations() {
                if !chat.kind.is_stored() {
                    continue;
                }
                let email = matches!(chat.kind, ConversationKind::Direct)
                    .then(|| chat.direct_participant_email.as_deref())
                    .flatten();
                if !conversation_query_matches(&chat.title, email, &query_words) {
                    continue;
                }
                let rank = conversation_query_rank(&chat.title, email, &needle, &query_words);
                let hub_label = self.account_display_name(&chat.account_id);
                let subtitle = match email {
                    Some(email) if !email.is_empty() => format!("{email} · {hub_label}"),
                    _ => hub_label,
                };
                ranked.push((
                    rank,
                    PaletteItem::Conversation {
                        conversation_id: chat.id.clone(),
                        account_id: chat.account_id.clone(),
                        title: chat.title.clone(),
                        subtitle,
                        badge: self.palette_conversation_badge(chat.kind),
                    },
                ));
            }
            let mut ranked: Vec<(u8, usize, PaletteItem)> = ranked
                .into_iter()
                .enumerate()
                .map(|(idx, (rank, item))| (rank, idx, item))
                .collect();
            ranked.sort_by_key(|(rank, idx, _)| (*rank, *idx));
            ranked.truncate(8);
            conversation_items.extend(ranked.into_iter().map(|(_, _, item)| item));
        }

        let mut channel_items = Vec::new();
        if !trimmed.is_empty() {
            let mut ranked = Vec::new();
            for channel in self.visible_channels() {
                let Some(rank) = field_query_rank(&channel.title, &needle, &query_words) else {
                    continue;
                };
                ranked.push((
                    rank,
                    PaletteItem::Channel {
                        channel_id: channel.id.clone(),
                        account_id: channel.account_id.clone(),
                        title: channel.title.clone(),
                        subtitle: self.account_display_name(&channel.account_id),
                        badge: self.palette_channel_badge(),
                    },
                ));
            }
            ranked.sort_by_key(|(rank, _)| *rank);
            ranked.truncate(8);
            channel_items.extend(ranked.into_iter().map(|(_, item)| item));
        }

        let mut person_items = Vec::new();
        if !trimmed.is_empty() {
            let visible: HashSet<_> = self
                .personen_list()
                .into_iter()
                .map(|row| row.person_id)
                .collect();
            let mut ranked = Vec::new();
            for person in self.person_mail_index.people() {
                if !visible.contains(&person.id)
                    || !person_query_matches(
                        &person.display_name,
                        &person.emails,
                        &person.phones,
                        &query_words,
                    )
                {
                    continue;
                }
                let subtitle = if person.emails.is_empty() {
                    person.phones.join(", ")
                } else {
                    person.emails.join(", ")
                };
                let email = person.emails.first().cloned().unwrap_or_default();
                let rank = person_query_rank(
                    &person.display_name,
                    &person.emails,
                    &person.phones,
                    &needle,
                    &query_words,
                );
                ranked.push((
                    rank,
                    person.display_name.clone(),
                    email,
                    PaletteItem::Person {
                        person_id: person.id.clone(),
                        title: person.display_name.clone(),
                        subtitle,
                        badge: self.palette_person_badge(),
                    },
                ));
            }
            ranked.sort_by(|left, right| {
                left.0
                    .cmp(&right.0)
                    .then_with(|| left.1.cmp(&right.1))
                    .then_with(|| left.2.cmp(&right.2))
            });
            ranked.truncate(8);
            person_items.extend(ranked.into_iter().map(|(_, _, _, item)| item));
        }

        let mut results = Vec::new();
        if trimmed.is_empty() {
            results.append(&mut command_items);
            for ev in event_candidates.drain(..) {
                results.push(event_to_palette_item(self, &ev));
            }
        } else {
            for ev in event_candidates.drain(..) {
                results.push(event_to_palette_item(self, &ev));
            }
            results.append(&mut conversation_items);
            results.append(&mut channel_items);
            results.append(&mut person_items);
            results.append(&mut command_items);
        }
        Ok(results)
    }
    pub fn execute_palette_item(
        &mut self,
        item: &PaletteItem,
        now_epoch_secs: i64,
    ) -> Result<PaletteOutcome, ProviderError> {
        match item {
            PaletteItem::Event { event_id, .. } => {
                let ev = self
                    .visible_events()
                    .into_iter()
                    .find(|ev| &ev.id == event_id)
                    .cloned()
                    .ok_or_else(|| {
                        ProviderError::new(match self.interface_language {
                            InterfaceLanguage::German => {
                                format!("Termin '{event_id}' nicht sichtbar")
                            }
                            InterfaceLanguage::English => {
                                format!("Event '{event_id}' is not visible")
                            }
                        })
                    })?;
                if let Some(date) = event_local_date(&ev) {
                    self.anchor_date = date;
                }
                self.set_section(HubSection::Calendar);
                self.select_event(event_id);
                Ok(PaletteOutcome::JumpedToEvent(event_id.clone()))
            }
            PaletteItem::Command { action, .. } => match action {
                QuickCommand::NewEvent => {
                    self.set_section(HubSection::Calendar);
                    Ok(PaletteOutcome::OpenNewEventEditor)
                }
                QuickCommand::SyncNow => Ok(PaletteOutcome::TriggerSync),
                QuickCommand::JumpToday => {
                    self.set_section(HubSection::Today);
                    Ok(PaletteOutcome::JumpedToday)
                }
                QuickCommand::OpenSection(section) => {
                    self.open_title_bar_overflow_job(*section);
                    Ok(PaletteOutcome::OpenedSection(*section))
                }
                QuickCommand::SwitchContext(filter) => {
                    self.set_context_filter(*filter);
                    Ok(PaletteOutcome::SwitchedContext(*filter))
                }
                QuickCommand::JoinNextMeeting => {
                    let mut upcoming: Vec<UnifiedEvent> = self
                        .visible_events()
                        .into_iter()
                        .filter(|ev| {
                            ev.end_epoch_secs >= now_epoch_secs && !ev.meeting_links.is_empty()
                        })
                        .cloned()
                        .collect();
                    upcoming.sort_by_key(|ev| ev.start_epoch_secs);
                    let Some(next) = upcoming.into_iter().next() else {
                        return Ok(PaletteOutcome::NoNextMeeting);
                    };
                    if let Some(date) = event_local_date(&next) {
                        self.anchor_date = date;
                    }
                    self.set_section(HubSection::Calendar);
                    self.select_event(&next.id);
                    self.join_event_meeting(&next.id, now_epoch_secs)?;
                    Ok(PaletteOutcome::JoinedMeeting(next.id))
                }
            },
            PaletteItem::Conversation {
                conversation_id,
                account_id,
                ..
            } => {
                let eligible = self.visible_conversations().iter().any(|chat| {
                    &chat.id == conversation_id
                        && &chat.account_id == account_id
                        && chat.kind.is_stored()
                });
                if !eligible {
                    return Err(ProviderError::new(self.palette_entry_not_visible()));
                }
                self.open_account_conversation(account_id, conversation_id)?;
                let section = self
                    .conversation_for(conversation_id)
                    .map(|chat| super::stream::Stream::icon_for(chat.kind))
                    .unwrap_or(HubSection::Chats);
                self.set_section(section);
                self.set_chat_filter_query("");
                self.set_chat_triage_tab(super::chats::ChatTriageTab::All);
                Ok(PaletteOutcome::OpenedConversation)
            }
            PaletteItem::Channel {
                channel_id,
                account_id,
                ..
            } => {
                let eligible = self
                    .visible_channels()
                    .iter()
                    .any(|channel| &channel.id == channel_id && &channel.account_id == account_id);
                if !eligible {
                    return Err(ProviderError::new(self.palette_entry_not_visible()));
                }
                self.open_account_channel(account_id, channel_id)?;
                self.set_section(HubSection::Channels);
                self.set_chat_filter_query("");
                Ok(PaletteOutcome::OpenedChannel)
            }
            PaletteItem::Person { person_id, .. } => {
                let eligible = self
                    .personen_list()
                    .iter()
                    .any(|row| &row.person_id == person_id);
                if !eligible {
                    return Err(ProviderError::new(self.palette_entry_not_visible()));
                }
                self.choose_personen_row(person_id, now_epoch_secs);
                self.set_section(HubSection::Personen);
                self.set_personen_search_text("");
                Ok(PaletteOutcome::OpenedPerson)
            }
        }
    }

    pub fn palette_no_next_meeting(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Kein anstehendes Meeting mit Link gefunden.",
            InterfaceLanguage::English => "No upcoming meeting with a link found.",
        }
    }
    pub fn palette_event_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Termin",
            InterfaceLanguage::English => "Event",
        }
    }
    pub fn palette_meeting_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German | InterfaceLanguage::English => "Meeting",
        }
    }
    pub fn palette_command_badge(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Befehl",
            InterfaceLanguage::English => "Command",
        }
    }
    pub fn palette_empty(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Nichts Passendes im Cache für diesen Kontext.",
            InterfaceLanguage::English => "Nothing matching in the cache for this context.",
        }
    }
    pub fn palette_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Chats, Kanäle, Personen, Termine oder Befehl…",
            InterfaceLanguage::English => "Chats, channels, people, events, or a command…",
        }
    }
    pub fn palette_title(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Befehlspalette & Offline-Suche",
            InterfaceLanguage::English => "Command palette & offline search",
        }
    }
    pub fn palette_key_hint(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "↑/↓ navigieren · Enter ausführen · Esc schliessen",
            InterfaceLanguage::English => "↑/↓ navigate · Enter to run · Esc to close",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    fn command_label(hub: &HubController, action: QuickCommand) -> String {
        hub.search_palette("")
            .expect("palette")
            .into_iter()
            .find_map(|item| match item {
                PaletteItem::Command {
                    action: found,
                    label,
                    ..
                } if found == action => Some(label.to_string()),
                _ => None,
            })
            .expect("command")
    }

    fn command_hint(hub: &HubController, action: QuickCommand) -> String {
        hub.search_palette("")
            .expect("palette")
            .into_iter()
            .find_map(|item| match item {
                PaletteItem::Command {
                    action: found,
                    hint,
                    ..
                } if found == action => Some(hint.to_string()),
                _ => None,
            })
            .expect("command")
    }

    #[test]
    fn english_palette_names_the_new_event_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(command_label(&hub, QuickCommand::NewEvent), "New event");
    }

    #[test]
    fn english_palette_names_join_next_meeting() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::JoinNextMeeting),
            "Join next meeting"
        );
    }

    #[test]
    fn english_palette_names_today() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(command_label(&hub, QuickCommand::JumpToday), "Today");
    }

    #[test]
    fn english_palette_names_sync_now() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SyncNow),
            "Sync calendar now"
        );
    }

    #[test]
    fn english_palette_names_the_all_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SwitchContext(ContextFilter::All)),
            "Context: All"
        );
    }

    #[test]
    fn english_palette_names_the_work_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SwitchContext(ContextFilter::Work)),
            "Context: Work"
        );
    }

    #[test]
    fn english_palette_names_the_personal_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_label(&hub, QuickCommand::SwitchContext(ContextFilter::Personal)),
            "Context: Personal"
        );
    }

    #[test]
    fn german_palette_keys_use_swiss_spelling() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.palette_key_hint(),
            "↑/↓ navigieren · Enter ausführen · Esc schliessen"
        );
    }

    #[test]
    fn english_palette_keys_name_the_keys() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_key_hint(),
            "↑/↓ navigate · Enter to run · Esc to close"
        );
    }

    /// Measure: `surface::palette_header_fits`, 0.6 em per character for title and key hint.
    #[test]
    fn german_palette_title_and_key_hint_fit_the_palette_header_untruncated() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert!(crate::surface::palette_header_fits(
            hub.palette_title(),
            hub.palette_key_hint()
        ));
    }

    /// Measure: `surface::palette_header_fits`, 0.6 em per character for title and key hint.
    #[test]
    fn english_palette_title_and_key_hint_fit_the_palette_header_untruncated() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert!(crate::surface::palette_header_fits(
            hub.palette_title(),
            hub.palette_key_hint()
        ));
    }

    #[test]
    fn english_palette_titles_the_command_palette() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_title(), "Command palette & offline search");
    }

    #[test]
    fn german_palette_titles_the_command_palette() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_title(), "Befehlspalette & Offline-Suche");
    }

    #[test]
    fn english_palette_empty_state_names_the_cache_for_this_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_empty(),
            "Nothing matching in the cache for this context."
        );
    }

    #[test]
    fn german_palette_empty_state_names_the_cache_for_this_context() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.palette_empty(),
            "Nichts Passendes im Cache für diesen Kontext."
        );
    }

    #[test]
    fn english_palette_marks_a_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_command_badge(), "Command");
    }

    #[test]
    fn german_palette_marks_a_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_command_badge(), "Befehl");
    }

    #[test]
    fn german_palette_keeps_the_meeting_badge() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_meeting_badge(), "Meeting");
    }

    #[test]
    fn english_palette_marks_an_event() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(hub.palette_event_badge(), "Event");
    }

    #[test]
    fn german_palette_marks_a_termin() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(hub.palette_event_badge(), "Termin");
    }

    #[test]
    fn english_new_event_hint_names_the_calendar() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_hint(&hub, QuickCommand::NewEvent),
            "Calendar · New event"
        );
    }

    #[test]
    fn german_new_event_hint_stays_in_german() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::NewEvent),
            "Kalender · Neuer Termin"
        );
    }

    #[test]
    fn german_join_next_hint_keeps_smart_join() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::JoinNextMeeting),
            "Smart-Join · Nächstes Meeting"
        );
    }

    #[test]
    fn german_sync_hint_is_german() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::SyncNow),
            "Jetzt synchronisieren"
        );
    }

    #[test]
    fn german_today_hint_names_heute() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::JumpToday),
            "Navigation · Heute"
        );
    }

    #[test]
    fn english_today_hint_names_today() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_hint(&hub, QuickCommand::JumpToday),
            "Navigation · Today"
        );
    }

    #[test]
    fn german_context_hint_names_kontext() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::SwitchContext(ContextFilter::Work)),
            "Kontext wechseln"
        );
    }

    #[test]
    fn english_palette_explains_a_missing_next_meeting() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_no_next_meeting(),
            "No upcoming meeting with a link found."
        );
    }

    #[test]
    fn german_palette_explains_a_missing_next_meeting() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.palette_no_next_meeting(),
            "Kein anstehendes Meeting mit Link gefunden."
        );
    }

    #[test]
    fn english_palette_placeholder_invites_a_search_or_a_command() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.palette_placeholder(),
            "Chats, channels, people, events, or a command…"
        );
    }

    #[test]
    fn german_palette_placeholder_names_chats_channels_people_and_events() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.palette_placeholder(),
            "Chats, Kanäle, Personen, Termine oder Befehl…"
        );
    }

    #[test]
    fn english_palette_names_a_hidden_event() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        let item = PaletteItem::Event {
            event_id: "missing".into(),
            title: "Missing".into(),
            subtitle: String::new(),
            has_meeting_link: false,
        };
        let err = hub
            .execute_palette_item(&item, 0)
            .expect_err("hidden event");
        assert_eq!(err.to_string(), "Event 'missing' is not visible");
    }

    #[test]
    fn english_palette_labels_an_all_day_event_all_day() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        hub.cached_events.push(UnifiedEvent {
            id: "feiertag".into(),
            title: "Feiertag".into(),
            all_day_date: Some("2026-10-09".into()),
            ..UnifiedEvent::default()
        });
        let subtitle = hub
            .search_palette("")
            .expect("palette")
            .into_iter()
            .find_map(|item| match item {
                PaletteItem::Event { subtitle, .. } => Some(subtitle),
                _ => None,
            })
            .expect("all-day event");
        assert_eq!(subtitle, "All day (9 Oct 2026)");
    }

    #[test]
    fn changing_language_updates_palette_commands_immediately() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(command_label(&hub, QuickCommand::NewEvent), "Neuer Termin");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("save language");
        assert_eq!(command_label(&hub, QuickCommand::NewEvent), "New event");
    }

    #[test]
    fn german_palette_browse_hints_follow_interface_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("de");
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Chats)),
            "Navigation · Chats"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Groups)),
            "Navigation · Gruppen"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Channels)),
            "Navigation · Kanäle"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Personen)),
            "Navigation · Personen"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Calls)),
            "Navigation · Calls"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Drafts)),
            "Navigation · Entwürfe"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Settings)),
            "Navigation · Einstellungen"
        );
    }

    #[test]
    fn english_palette_browse_hints_follow_interface_language() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language("en");
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Chats)),
            "Navigation · Chats"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Groups)),
            "Navigation · Groups"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Channels)),
            "Navigation · Channels"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Personen)),
            "Navigation · Personen"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Calls)),
            "Navigation · Calls"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Drafts)),
            "Navigation · Drafts"
        );
        assert_eq!(
            command_hint(&hub, QuickCommand::OpenSection(HubSection::Settings)),
            "Navigation · Settings"
        );
    }
}
