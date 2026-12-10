//! The new-chat card above the Chats rows: open, close, its one field, Escape.

use super::*;

/// One row of the new-chat card. Every row has this one shape, so the card draws each at the
/// same text step, indent and height. Only `unavailable_reason` changes how a row looks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NeuerChatCardLine {
    /// The name, and for a **DirectoryPerson** the **Account** it was found in.
    pub label: String,
    /// One button per chat route when a **Person** has several.
    pub path_labels: Vec<String>,
    /// Plain-word reason a **Person** cannot be chatted with; `None` when the row opens a chat.
    pub unavailable_reason: Option<&'static str>,
}

impl HubController {
    /// The new-chat card sits above the list rows. The rows stay as they are.
    pub fn neuer_chat_card_open(&self) -> bool {
        self.neuer_chat_open
    }

    /// Close the card and clear its query. Writes no **Person** and no **AddressBookSource**.
    pub fn close_neuer_chat(&mut self) {
        self.neuer_chat_open = false;
        self.search.set_neuer_chat_text("");
        self.search.store_neuer_chat(Vec::new());
    }

    /// **Neuer Chat** stays on Chats and on Calls. Groups and Channels do not gain it.
    pub fn conversation_list_shows_neuer_chat(&self) -> bool {
        matches!(self.section, HubSection::Chats | HubSection::Calls)
    }

    /// Open the new-chat card above the list rows. Does not write a **Person**.
    /// Groups and Channels do not open it. The button is painted only on Chats and Calls.
    pub fn begin_neuer_chat(&mut self) {
        if matches!(self.section, HubSection::Groups | HubSection::Channels) {
            return;
        }
        self.neuer_chat_open = true;
        self.person_sheet = None;
    }
    /// The one field of the new-chat card. It drives the directory search.
    pub fn neuer_chat_placeholder(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "An: Name oder E-Mail",
            InterfaceLanguage::English => "To: name or email",
        }
    }

    /// Escape while the card's field has focus. Closes an open card; reports whether it did.
    pub fn on_neuer_chat_escape(&mut self) -> bool {
        if !self.neuer_chat_open {
            return false;
        }
        self.close_neuer_chat();
        true
    }

    /// Tooltip of the card's `X` icon button.
    pub fn neuer_chat_close_label(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Neuen Chat schliessen",
            InterfaceLanguage::English => "Close new chat",
        }
    }
}

impl HubController {
    /// Keep the **Neuer Chat** text. Does not write **Personen** or Calls, and does not create a **Person**.
    pub fn set_neuer_chat_text(&mut self, text: &str) {
        let before = self.search.neuer_chat_text().to_string();
        self.search.set_neuer_chat_text(text);
        if self.search.neuer_chat_text() != before {
            self.refresh_neuer_chat_directory();
        }
    }

    fn refresh_neuer_chat_directory(&mut self) {
        let trimmed = self.search.neuer_chat_text().trim().to_string();
        if trimmed.is_empty() {
            self.search.store_neuer_chat(Vec::new());
            return;
        }
        let account_ids: Vec<AccountId> = self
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
        let mut hits = Vec::new();
        for account_id in account_ids {
            let Some(provider) = self
                .chat_providers
                .iter()
                .find(|provider| provider.account_id() == &account_id)
            else {
                continue;
            };
            if let Ok(people) = provider.search_directory_people(&trimmed) {
                hits.extend(people);
            }
        }
        self.search.store_neuer_chat(hits);
    }

    /// **Person**s and **DirectoryPerson**s for **Neuer Chat** in the active **Context**.
    pub fn neuer_chat_rows(&self) -> Vec<NeuerChatRow> {
        self.search.neuer_chat_rows(&self.search_roster())
    }

    /// The rows of the new-chat card, in the order of [`Self::neuer_chat_rows`].
    pub(crate) fn neuer_chat_card_lines(&self) -> Vec<NeuerChatCardLine> {
        self.neuer_chat_rows()
            .into_iter()
            .map(|row| match row {
                NeuerChatRow::Person {
                    display_name,
                    paths,
                    ..
                } => NeuerChatCardLine {
                    label: display_name,
                    unavailable_reason: paths
                        .is_empty()
                        .then(|| self.neuer_chat_no_chat_account_reason()),
                    path_labels: if paths.len() > 1 {
                        paths.into_iter().map(|path| path.label).collect()
                    } else {
                        Vec::new()
                    },
                },
                NeuerChatRow::Directory {
                    directory_person,
                    account_label,
                } => NeuerChatCardLine {
                    label: format!("{}  {account_label}", directory_person.display_name),
                    path_labels: Vec::new(),
                    unavailable_reason: None,
                },
            })
            .collect()
    }

    /// Open the chosen chat path and end **Neuer Chat**.
    pub fn choose_neuer_chat_path(
        &mut self,
        row: usize,
        path_index: usize,
    ) -> Result<(), ProviderError> {
        let path = {
            let rows = self.neuer_chat_rows();
            match rows.get(row) {
                Some(NeuerChatRow::Person { paths, .. }) => paths.get(path_index).cloned(),
                Some(NeuerChatRow::Directory { .. }) | None => None,
            }
        };
        let Some(path) = path else {
            return Err(ProviderError::new("Kein Chat-Pfad"));
        };
        self.open_neuer_chat_path(&path)
    }

    /// One chat path opens that 1:1 and ends **Neuer Chat**. Several paths do nothing.
    pub fn choose_neuer_chat_row(&mut self, index: usize) -> Result<(), ProviderError> {
        let Some(row) = self.neuer_chat_rows().get(index).cloned() else {
            return Err(ProviderError::new("Kein Neuer-Chat-Treffer"));
        };
        match row {
            NeuerChatRow::Person { paths, .. } if paths.len() == 1 => {
                let path = paths[0].clone();
                self.open_neuer_chat_path(&path)
            }
            NeuerChatRow::Person { .. } => Ok(()),
            NeuerChatRow::Directory {
                directory_person, ..
            } => {
                self.open_directory_person(&directory_person)?;
                self.neuer_chat_open = false;
                self.set_section(HubSection::Chats);
                Ok(())
            }
        }
    }

    fn open_neuer_chat_path(&mut self, path: &NeuerChatPath) -> Result<(), ProviderError> {
        if let Some(conversation_id) = path.conversation_id.as_deref() {
            self.open_account_conversation(&path.account_id, conversation_id)?;
        } else if let Some(directory_person) = path.directory_person.clone() {
            self.open_directory_person(&directory_person)?;
        } else {
            return Err(ProviderError::new("Keine 1:1 Conversation"));
        }
        self.neuer_chat_open = false;
        self.set_section(HubSection::Chats);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{ConversationKind, ConversationSummary, DirectoryPerson};
    use xbabel_store::SqliteHubStore;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    fn hub_with_one_direct_and_nia_in_the_directory() -> HubController {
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
                vec![ConversationSummary {
                    id: "19:existing@unq.gbl.spaces".into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Existing".into(),
                    unread_count: 1,
                    latest_line: "Ship the hub".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                }],
            )
            .with_directory_hits(vec![DirectoryPerson {
                id: "nia-org".into(),
                account_id: org,
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            }]),
        );
        hub.refresh_live_inbox();
        hub.set_section(HubSection::Chats);
        hub
    }

    /// Ada has a 1:1 on the work **Account**; Cam is only in the address book.
    fn hub_with_ada_reachable_and_cam_without_a_chat_route() -> HubController {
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
        let entry = |name: &str, email: &str| xbabel_core::AddressBookEntry {
            source_id: "work-book".into(),
            display_name: name.into(),
            emails: vec![email.into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        };
        hub.person_mail_index_mut().ingest_address_book(vec![
            entry("Ada", "ada@work.example"),
            entry("Cam", "cam@work.example"),
        ]);
        hub.set_context_filter(ContextFilter::Work);
        hub.cached_conversations.push(ConversationSummary {
            id: "19:ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@work.example".into()),
            direct_participant_id: None,
        });
        hub.set_section(HubSection::Chats);
        hub.begin_neuer_chat();
        hub
    }

    fn card_line(hub: &HubController, label: &str) -> NeuerChatCardLine {
        hub.neuer_chat_card_lines()
            .into_iter()
            .find(|line| line.label == label)
            .expect("card line")
    }

    #[test]
    fn new_chat_card_marks_a_person_without_a_chat_route_as_no_chat_account_in_german() {
        let mut hub = hub_with_ada_reachable_and_cam_without_a_chat_route();
        hub.resolve_interface_language("de");

        let cam = card_line(&hub, "Cam");

        assert_eq!(cam.unavailable_reason, Some("kein Chat-Konto"));
    }

    #[test]
    fn new_chat_card_marks_a_person_without_a_chat_route_as_no_chat_account_in_english() {
        let mut hub = hub_with_ada_reachable_and_cam_without_a_chat_route();
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");

        let cam = card_line(&hub, "Cam");

        assert_eq!(cam.unavailable_reason, Some("no chat account"));
    }

    #[test]
    fn new_chat_card_leaves_a_person_with_a_chat_route_available() {
        let hub = hub_with_ada_reachable_and_cam_without_a_chat_route();

        let ada = card_line(&hub, "Ada");

        assert_eq!(ada.unavailable_reason, None);
    }

    #[test]
    fn opening_the_new_chat_card_keeps_the_visible_conversation_rows() {
        let mut hub = hub_with_one_direct_and_nia_in_the_directory();
        let rows_before = hub.chat_list_rows();

        hub.begin_neuer_chat();

        assert!(hub.neuer_chat_card_open());
        assert_eq!(hub.chat_list_rows(), rows_before);
        assert_eq!(rows_before[0].title, "Existing");
    }

    #[test]
    fn closing_the_new_chat_card_clears_its_query() {
        let mut hub = hub_with_one_direct_and_nia_in_the_directory();
        hub.begin_neuer_chat();
        hub.set_neuer_chat_text("Nia");
        assert!(!hub.neuer_chat_rows().is_empty());

        hub.close_neuer_chat();

        assert!(!hub.neuer_chat_card_open());
        assert_eq!(hub.neuer_chat_text(), "");
        assert!(hub.neuer_chat_rows().is_empty());
    }

    #[test]
    fn new_chat_field_placeholder_follows_the_interface_language() {
        let mut hub = hub_with_one_direct_and_nia_in_the_directory();
        hub.resolve_interface_language("de");
        assert_eq!(hub.neuer_chat_placeholder(), "An: Name oder E-Mail");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.neuer_chat_placeholder(), "To: name or email");
    }

    /// At the normal Chats column width the field showed 24 characters before it cut the
    /// placeholder («An: Person, Name oder E-», «To: person, name, or emai»). The fix relies
    /// on the placeholder staying within that, not on a wider field.
    const NEW_CHAT_FIELD_VISIBLE_CHARS: usize = 24;

    #[test]
    fn new_chat_placeholder_fits_the_field_at_the_normal_column_width() {
        let mut hub = hub_with_one_direct_and_nia_in_the_directory();
        for language in [InterfaceLanguage::German, InterfaceLanguage::English] {
            hub.set_interface_language(language).expect("language");
            let placeholder = hub.neuer_chat_placeholder();
            assert!(
                placeholder.chars().count() <= NEW_CHAT_FIELD_VISIBLE_CHARS,
                "{placeholder:?} is cut off in the new-chat field"
            );
        }
    }

    #[test]
    fn new_chat_field_hits_are_the_directory_search_hits() {
        let mut hub = hub_with_one_direct_and_nia_in_the_directory();
        hub.begin_neuer_chat();

        hub.set_neuer_chat_text("Nia");

        let names: Vec<String> = hub
            .neuer_chat_rows()
            .into_iter()
            .filter_map(|row| match row {
                NeuerChatRow::Directory {
                    directory_person, ..
                } => Some(directory_person.display_name),
                NeuerChatRow::Person { .. } => None,
            })
            .collect();
        assert_eq!(names, vec!["Nia".to_string()]);
    }

    #[test]
    fn escape_in_the_new_chat_field_closes_the_card() {
        let mut hub = hub_with_one_direct_and_nia_in_the_directory();
        hub.begin_neuer_chat();
        hub.set_neuer_chat_text("Nia");

        assert!(hub.on_neuer_chat_escape());

        assert!(!hub.neuer_chat_card_open());
        assert_eq!(hub.neuer_chat_text(), "");
    }

    #[test]
    fn new_chat_close_button_label_follows_the_interface_language() {
        let mut hub = hub_with_one_direct_and_nia_in_the_directory();
        hub.resolve_interface_language("de");
        assert_eq!(hub.neuer_chat_close_label(), "Neuen Chat schliessen");
        hub.set_interface_language(InterfaceLanguage::English)
            .expect("english");
        assert_eq!(hub.neuer_chat_close_label(), "Close new chat");
    }

    #[test]
    fn new_chat_card_draws_every_row_alike_and_the_unavailable_mark_from_the_hub() {
        let chats: String = include_str!("../../ui_calendar/chats.rs")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let card = chats
            .split("fnrender_neuer_chat_hits")
            .nth(1)
            .expect("card")
            .split("fnopen_neuer_chat_card")
            .next()
            .expect("card body");
        let row = chats
            .split("fnneuer_chat_card_row")
            .nth(1)
            .expect("row")
            .split("fnschedule_list_filter_sync")
            .next()
            .expect("row body");
        assert!(card.contains("self.hub.neuer_chat_card_lines("));
        assert_eq!(card.matches("Self::neuer_chat_card_row(").count(), 1);
        assert!(!card.contains("Self::shell_text("));
        assert!(!card.contains("Self::navigation_control("));
        assert!(row.contains("surface::rail_and_filter_copy("));
        assert!(row.contains(".h(px(NEUER_CHAT_ROW_HEIGHT_PX"));
        assert!(row.contains("line.unavailable_reason"));
        assert!(row.contains("surface::ObsidianText::Muted.color("));
    }

    #[test]
    fn chat_list_column_renders_the_new_chat_card_with_one_field_and_x_above_the_rows() {
        let column = include_str!("../../ui_calendar/chat_list_column.rs");
        let card = include_str!("../../ui_calendar/chats.rs")
            .split("fn render_neuer_chat_hits")
            .nth(1)
            .expect("card")
            .split("fn schedule_list_filter_sync")
            .next()
            .expect("card body");
        let card_at = column.find("render_neuer_chat_hits(").expect("card call");
        let rows_at = column.find("\"chat-conv-scroll\"").expect("rows");
        assert!(card_at < rows_at);
        assert_eq!(card.matches("Input::new(").count(), 1);
        assert!(card.contains("LucideIcon::Close"));
        assert!(card.contains("neuer_chat_close_label()"));
        assert!(card.contains("on_neuer_chat_escape()"));
        assert!(!column.contains("neuer_chat_cancel_label()"));
    }
}
