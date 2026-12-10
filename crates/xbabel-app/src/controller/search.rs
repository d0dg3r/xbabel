use xbabel_core::{AccountId, DirectoryPerson, PersonId, normalize_email};

use super::people::{
    CallsPeopleAction, CallsPeoplePath, CallsPeopleRow, NeuerChatPath, NeuerChatRow,
    PersonenListEntry, PersonenRow,
};

/// **Personen**, **Neuer Chat**, and the field Chats, Calls, and the cockpit share.
pub(crate) struct PeopleSearch {
    personen_text: String,
    neuer_chat_text: String,
    shared_text: String,
    shared_hits: Vec<DirectoryPerson>,
    personen_hits: Vec<DirectoryPerson>,
    personen_error: Option<String>,
    neuer_chat_hits: Vec<DirectoryPerson>,
}

/// People, accounts, and direct chats the search may list.
pub(crate) struct SearchRoster {
    pub people: Vec<SearchPerson>,
    pub accounts: Vec<SearchAccount>,
    pub directs: Vec<SearchDirect>,
    pub sip_audio: bool,
    pub audio_label: String,
    pub video_label: String,
}

pub(crate) struct SearchPerson {
    pub person_id: PersonId,
    pub display_name: String,
    pub emails: Vec<String>,
    pub phones: Vec<String>,
    pub image: Option<String>,
    pub visible: bool,
}

pub(crate) struct SearchAccount {
    pub account_id: AccountId,
    pub label: String,
    pub offers_audio: bool,
    pub offers_video: bool,
    pub in_context: bool,
}

/// One path from a shared-field row. Never opens a person card and never adds a **Person**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SharedChoice {
    Person {
        person_id: PersonId,
        path: CallsPeoplePath,
    },
    Directory {
        directory_person: DirectoryPerson,
        path: CallsPeoplePath,
    },
}

pub(crate) struct SearchDirect {
    pub account_id: AccountId,
    pub conversation_id: String,
    pub email: String,
    pub in_context: bool,
}

impl PeopleSearch {
    pub(crate) fn new() -> Self {
        Self {
            personen_text: String::new(),
            neuer_chat_text: String::new(),
            shared_text: String::new(),
            shared_hits: Vec::new(),
            personen_hits: Vec::new(),
            personen_error: None,
            neuer_chat_hits: Vec::new(),
        }
    }

    pub(crate) fn store_neuer_chat(&mut self, hits: Vec<DirectoryPerson>) {
        self.neuer_chat_hits = hits;
    }

    /// **Neuer Chat** rows. Chat paths only: no **Call**, no SIP, no «Hinzufügen».
    pub(crate) fn neuer_chat_rows(&self, roster: &SearchRoster) -> Vec<NeuerChatRow> {
        let needle = self.neuer_chat_text.trim().to_lowercase();
        let people: Vec<&SearchPerson> = roster
            .people
            .iter()
            .filter(|person| person.visible && person_matches(person, &needle))
            .collect();
        let visible_emails: std::collections::HashSet<String> = people
            .iter()
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        let mut rows: Vec<NeuerChatRow> = people
            .iter()
            .map(|person| NeuerChatRow::Person {
                paths: self.neuer_chat_paths(person, roster),
                person_id: person.person_id.clone(),
                display_name: person.display_name.clone(),
            })
            .collect();
        if needle.is_empty() {
            return rows;
        }
        for hit in &self.neuer_chat_hits {
            let Some(account) = roster
                .accounts
                .iter()
                .find(|account| account.account_id == hit.account_id && account.in_context)
            else {
                continue;
            };
            if hit
                .email
                .as_deref()
                .is_some_and(|email| visible_emails.contains(&normalize_email(email)))
            {
                continue;
            }
            rows.push(NeuerChatRow::Directory {
                directory_person: hit.clone(),
                account_label: account.label.clone(),
            });
        }
        rows
    }

    pub(crate) fn store_personen(&mut self, hits: Vec<DirectoryPerson>, error: Option<String>) {
        self.personen_hits = hits;
        self.personen_error = error;
    }

    pub(crate) fn personen_hits(&self) -> &[DirectoryPerson] {
        &self.personen_hits
    }

    pub(crate) fn shared_hits(&self) -> &[DirectoryPerson] {
        &self.shared_hits
    }

    pub(crate) fn personen_error(&self) -> Option<&str> {
        self.personen_error.as_deref()
    }

    /// **Personen** rows. «Hinzufügen» only when the email is not already a **Person**.
    pub(crate) fn personen_rows(&self, roster: &SearchRoster) -> Vec<PersonenListEntry> {
        let needle = self.personen_text.trim().to_lowercase();
        let people: Vec<&SearchPerson> = roster
            .people
            .iter()
            .filter(|person| person.visible && person_matches(person, &needle))
            .collect();
        let visible_emails: std::collections::HashSet<String> = people
            .iter()
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        let known_emails: std::collections::HashSet<String> = roster
            .people
            .iter()
            .flat_map(|person| person.emails.iter().map(|email| normalize_email(email)))
            .collect();
        let mut rows: Vec<PersonenListEntry> = people
            .iter()
            .map(|person| {
                PersonenListEntry::Person(PersonenRow {
                    person_id: person.person_id.clone(),
                    display_name: person.display_name.clone(),
                    emails_or_phones: if person.emails.is_empty() {
                        person.phones.clone()
                    } else {
                        person.emails.clone()
                    },
                    image: person.image.clone(),
                })
            })
            .collect();
        if needle.is_empty() {
            return rows;
        }
        for hit in &self.personen_hits {
            let Some(account) = roster
                .accounts
                .iter()
                .find(|account| account.account_id == hit.account_id && account.in_context)
            else {
                continue;
            };
            if hit
                .email
                .as_deref()
                .is_some_and(|email| visible_emails.contains(&normalize_email(email)))
            {
                continue;
            }
            let offers_add = hit.email.as_deref().is_some_and(|email| {
                let normalized = normalize_email(email);
                !normalized.is_empty() && !known_emails.contains(&normalized)
            });
            rows.push(PersonenListEntry::Directory {
                directory_person: hit.clone(),
                account_label: account.label.clone(),
                offers_add,
            });
        }
        rows
    }

    pub(crate) fn store_shared(&mut self, hits: Vec<DirectoryPerson>) {
        self.shared_hits = hits;
    }

    /// Shared-field rows. A **DirectoryPerson** whose email matches a visible **Person** is not a second row.
    pub(crate) fn shared_rows(&self, roster: &SearchRoster) -> Vec<CallsPeopleRow> {
        let needle = self.shared_text.trim().to_lowercase();
        let people: Vec<&SearchPerson> = roster
            .people
            .iter()
            .filter(|person| person.visible && person_matches(person, &needle))
            .collect();
        let visible_emails: std::collections::HashSet<String> = people
            .iter()
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        let mut rows: Vec<CallsPeopleRow> = people
            .iter()
            .map(|person| CallsPeopleRow::Person {
                paths: self.shared_paths_for_person(person, roster),
                person_id: person.person_id.clone(),
                display_name: person.display_name.clone(),
            })
            .collect();
        if needle.is_empty() {
            return rows;
        }
        for hit in &self.shared_hits {
            let Some(account) = roster
                .accounts
                .iter()
                .find(|account| account.account_id == hit.account_id && account.in_context)
            else {
                continue;
            };
            if hit
                .email
                .as_deref()
                .is_some_and(|email| visible_emails.contains(&normalize_email(email)))
            {
                continue;
            }
            rows.push(CallsPeopleRow::Directory {
                paths: account_paths(account, roster),
                directory_person: hit.clone(),
                account_label: account.label.clone(),
            });
        }
        rows
    }

    /// Run the row only when it has one path.
    pub(crate) fn choose_shared_row(
        &self,
        roster: &SearchRoster,
        index: usize,
    ) -> Option<SharedChoice> {
        match self.shared_rows(roster).get(index) {
            Some(CallsPeopleRow::Person {
                person_id, paths, ..
            }) if paths.len() == 1 => Some(SharedChoice::Person {
                person_id: person_id.clone(),
                path: paths[0].path.clone(),
            }),
            Some(CallsPeopleRow::Directory {
                directory_person,
                paths,
                ..
            }) if paths.len() == 1 => Some(SharedChoice::Directory {
                directory_person: directory_person.clone(),
                path: paths[0].path.clone(),
            }),
            _ => None,
        }
    }

    pub(crate) fn personen_text(&self) -> &str {
        &self.personen_text
    }

    pub(crate) fn neuer_chat_text(&self) -> &str {
        &self.neuer_chat_text
    }

    pub(crate) fn shared_text(&self) -> &str {
        &self.shared_text
    }

    pub(crate) fn set_personen_text(&mut self, text: &str) -> Option<String> {
        note_changed_text(&mut self.personen_text, text)
    }

    pub(crate) fn set_neuer_chat_text(&mut self, text: &str) -> Option<String> {
        note_changed_text(&mut self.neuer_chat_text, text)
    }

    /// `Some` trimmed query when the text changed and is not blank. The same text asks for nothing.
    pub(crate) fn set_shared_text(&mut self, text: &str) -> Option<String> {
        note_changed_text(&mut self.shared_text, text)
    }

    /// Focus keeps the shared text and does not ask for another search.
    pub(crate) fn focus_shared(&mut self) {}
}

fn account_paths(account: &SearchAccount, roster: &SearchRoster) -> Vec<CallsPeopleAction> {
    let mut paths = vec![CallsPeopleAction {
        label: account.label.clone(),
        path: CallsPeoplePath::Chat {
            account_id: account.account_id.clone(),
        },
    }];
    if account.offers_audio {
        paths.push(CallsPeopleAction {
            label: roster.audio_label.clone(),
            path: CallsPeoplePath::Audio {
                account_id: account.account_id.clone(),
            },
        });
    }
    if account.offers_video {
        paths.push(CallsPeopleAction {
            label: roster.video_label.clone(),
            path: CallsPeoplePath::Video {
                account_id: account.account_id.clone(),
            },
        });
    }
    paths
}

impl PeopleSearch {
    fn neuer_chat_paths(&self, person: &SearchPerson, roster: &SearchRoster) -> Vec<NeuerChatPath> {
        let emails: std::collections::HashSet<String> = person.emails.iter().cloned().collect();
        let mut directs: Vec<&SearchDirect> = roster
            .directs
            .iter()
            .filter(|direct| direct.in_context && emails.contains(&normalize_email(&direct.email)))
            .collect();
        directs.sort_by(|left, right| {
            account_label(roster, &left.account_id)
                .cmp(&account_label(roster, &right.account_id))
                .then_with(|| left.account_id.0.cmp(&right.account_id.0))
                .then_with(|| left.conversation_id.cmp(&right.conversation_id))
        });
        let mut paths = Vec::new();
        let mut reached = std::collections::HashSet::new();
        for direct in directs {
            if !reached.insert(direct.account_id.clone()) {
                continue;
            }
            paths.push(NeuerChatPath {
                account_id: direct.account_id.clone(),
                label: account_label(roster, &direct.account_id),
                conversation_id: Some(direct.conversation_id.clone()),
                directory_person: None,
            });
        }
        if self.neuer_chat_text.trim().is_empty() {
            return paths;
        }
        for hit in &self.neuer_chat_hits {
            let Some(email) = hit.email.as_deref() else {
                continue;
            };
            if !emails.contains(&normalize_email(email))
                || !roster
                    .accounts
                    .iter()
                    .any(|account| account.account_id == hit.account_id && account.in_context)
                || !reached.insert(hit.account_id.clone())
            {
                continue;
            }
            paths.push(NeuerChatPath {
                account_id: hit.account_id.clone(),
                label: account_label(roster, &hit.account_id),
                conversation_id: None,
                directory_person: Some(hit.clone()),
            });
        }
        paths
    }

    fn shared_paths_for_person(
        &self,
        person: &SearchPerson,
        roster: &SearchRoster,
    ) -> Vec<CallsPeopleAction> {
        let emails: std::collections::HashSet<String> = person.emails.iter().cloned().collect();
        let mut directs: Vec<&SearchDirect> = roster
            .directs
            .iter()
            .filter(|direct| direct.in_context && emails.contains(&normalize_email(&direct.email)))
            .collect();
        directs.sort_by(|left, right| {
            account_label(roster, &left.account_id)
                .cmp(&account_label(roster, &right.account_id))
                .then_with(|| left.account_id.0.cmp(&right.account_id.0))
                .then_with(|| left.conversation_id.cmp(&right.conversation_id))
        });
        let mut paths = Vec::new();
        let mut reached = std::collections::HashSet::new();
        for direct in directs {
            if !reached.insert(direct.account_id.clone()) {
                continue;
            }
            if let Some(account) = roster
                .accounts
                .iter()
                .find(|account| account.account_id == direct.account_id)
            {
                paths.extend(account_paths(account, roster));
            }
        }
        if !self.shared_text.trim().is_empty() {
            for hit in &self.shared_hits {
                let Some(email) = hit.email.as_deref() else {
                    continue;
                };
                if !emails.contains(&normalize_email(email))
                    || !reached.insert(hit.account_id.clone())
                {
                    continue;
                }
                if let Some(account) = roster
                    .accounts
                    .iter()
                    .find(|account| account.account_id == hit.account_id && account.in_context)
                {
                    paths.extend(account_paths(account, roster));
                }
            }
        }
        if roster.sip_audio {
            for phone in &person.phones {
                paths.push(CallsPeopleAction {
                    label: phone.clone(),
                    path: CallsPeoplePath::SipAudio {
                        phone: phone.clone(),
                    },
                });
            }
        }
        paths
    }
}

fn account_label(roster: &SearchRoster, account_id: &AccountId) -> String {
    roster
        .accounts
        .iter()
        .find(|account| &account.account_id == account_id)
        .map(|account| account.label.clone())
        .unwrap_or_default()
}

fn person_matches(person: &SearchPerson, needle: &str) -> bool {
    needle.is_empty()
        || person.display_name.to_lowercase().contains(needle)
        || person
            .emails
            .iter()
            .any(|email| email.to_lowercase().contains(needle))
        || person
            .phones
            .iter()
            .any(|phone| phone.to_lowercase().contains(needle))
}

fn note_changed_text(slot: &mut String, text: &str) -> Option<String> {
    if *slot == text {
        return None;
    }
    *slot = text.to_string();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{PeopleSearch, SearchAccount, SearchDirect, SearchPerson, SearchRoster};

    #[test]
    fn personen_and_neuer_chat_keep_their_own_texts() {
        let mut search = PeopleSearch::new();
        search.set_personen_text("Ada");
        search.set_neuer_chat_text("Bea");
        search.set_shared_text("Cam");

        assert_eq!(search.personen_text(), "Ada");
        assert_eq!(search.neuer_chat_text(), "Bea");
        assert_eq!(search.shared_text(), "Cam");
    }

    #[test]
    fn one_shared_text_change_asks_for_one_search() {
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text(" Ada "), Some("Ada".to_string()));
        assert_eq!(search.set_shared_text(" Ada "), None);
        assert_eq!(search.set_shared_text("Bea"), Some("Bea".to_string()));
    }

    #[test]
    fn focus_does_not_ask_for_another_shared_search() {
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("Ada"), Some("Ada".to_string()));
        search.focus_shared();
        assert_eq!(search.shared_text(), "Ada");
        assert_eq!(search.set_shared_text("Ada"), None);
    }

    #[test]
    fn personen_and_neuer_chat_each_ask_once_without_touching_the_shared_text() {
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("Cam"), Some("Cam".to_string()));
        assert_eq!(search.set_personen_text(" Ada "), Some("Ada".to_string()));
        assert_eq!(search.set_neuer_chat_text("Bea"), Some("Bea".to_string()));
        assert_eq!(search.set_personen_text(" Ada "), None);
        assert_eq!(search.set_neuer_chat_text("Bea"), None);
        assert_eq!(search.personen_text(), " Ada ");
        assert_eq!(search.neuer_chat_text(), "Bea");
        assert_eq!(search.shared_text(), "Cam");
        assert_eq!(search.set_shared_text("Cam"), None);
    }

    #[test]
    fn a_directory_person_matching_a_visible_person_is_one_shared_row() {
        use xbabel_core::{AccountId, DirectoryPerson, PersonId};

        use super::super::people::CallsPeopleRow;

        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("a"), Some("a".to_string()));
        search.store_shared(vec![
            DirectoryPerson {
                id: "ada-org".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Ada Lovelace".into(),
                email: Some("Ada@work.example".into()),
            },
            DirectoryPerson {
                id: "nia-org".into(),
                account_id: AccountId("teams-org".into()),
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            },
        ]);

        let names: Vec<String> = search
            .shared_rows(&SearchRoster {
                people: vec![SearchPerson {
                    person_id: PersonId("person:ada@work.example".into()),
                    display_name: "Ada".into(),
                    emails: vec!["ada@work.example".into()],
                    phones: Vec::new(),
                    image: None,
                    visible: true,
                }],
                accounts: vec![SearchAccount {
                    account_id: AccountId("teams-org".into()),
                    label: "Arbeit".into(),
                    offers_audio: true,
                    offers_video: true,
                    in_context: true,
                }],
                directs: Vec::new(),
                sip_audio: false,
                audio_label: "Anrufen".into(),
                video_label: "Video".into(),
            })
            .into_iter()
            .map(|row| match row {
                CallsPeopleRow::Person { display_name, .. } => display_name,
                CallsPeopleRow::Directory {
                    directory_person, ..
                } => directory_person.display_name,
            })
            .collect();

        assert_eq!(names, vec!["Ada".to_string(), "Nia".to_string()]);
    }

    #[test]
    fn the_shared_field_offers_chat_audio_video_and_sip() {
        use xbabel_core::{AccountId, PersonId};

        use super::super::people::{CallsPeoplePath, CallsPeopleRow};

        let org = AccountId("teams-org".into());
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("a"), Some("a".to_string()));
        let rows = search.shared_rows(&SearchRoster {
            people: vec![
                SearchPerson {
                    person_id: PersonId("person:ada@work.example".into()),
                    display_name: "Ada".into(),
                    emails: vec!["ada@work.example".into()],
                    phones: Vec::new(),
                    image: None,
                    visible: true,
                },
                SearchPerson {
                    person_id: PersonId("person:cam".into()),
                    display_name: "Cam".into(),
                    emails: Vec::new(),
                    phones: vec!["+41791234567".into()],
                    image: None,
                    visible: true,
                },
            ],
            accounts: vec![SearchAccount {
                account_id: org.clone(),
                label: "Arbeit".into(),
                offers_audio: true,
                offers_video: true,
                in_context: true,
            }],
            directs: vec![SearchDirect {
                account_id: org.clone(),
                conversation_id: "19:ada".into(),
                email: "ada@work.example".into(),
                in_context: true,
            }],
            sip_audio: true,
            audio_label: "Anrufen".into(),
            video_label: "Video".into(),
        });

        let ada = match &rows[0] {
            CallsPeopleRow::Person { paths, .. } => paths.clone(),
            CallsPeopleRow::Directory { .. } => panic!("Ada was a DirectoryPerson"),
        };
        assert_eq!(
            ada.into_iter()
                .map(|action| action.path)
                .collect::<Vec<_>>(),
            vec![
                CallsPeoplePath::Chat {
                    account_id: org.clone(),
                },
                CallsPeoplePath::Audio {
                    account_id: org.clone(),
                },
                CallsPeoplePath::Video { account_id: org },
            ]
        );
        let cam = match &rows[1] {
            CallsPeopleRow::Person { paths, .. } => paths.clone(),
            CallsPeopleRow::Directory { .. } => panic!("Cam was a DirectoryPerson"),
        };
        assert_eq!(
            cam.into_iter()
                .map(|action| action.path)
                .collect::<Vec<_>>(),
            vec![CallsPeoplePath::SipAudio {
                phone: "+41791234567".into(),
            }]
        );
    }

    #[test]
    fn a_shared_row_click_runs_only_when_the_row_has_one_path() {
        use xbabel_core::{AccountId, PersonId};

        use super::super::people::CallsPeoplePath;
        use super::SharedChoice;

        let org = AccountId("teams-org".into());
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("a"), Some("a".to_string()));
        let roster = SearchRoster {
            people: vec![
                SearchPerson {
                    person_id: PersonId("person:ada@work.example".into()),
                    display_name: "Ada".into(),
                    emails: vec!["ada@work.example".into()],
                    phones: Vec::new(),
                    image: None,
                    visible: true,
                },
                SearchPerson {
                    person_id: PersonId("person:cam".into()),
                    display_name: "Cam".into(),
                    emails: Vec::new(),
                    phones: vec!["+41791234567".into()],
                    image: None,
                    visible: true,
                },
            ],
            accounts: vec![SearchAccount {
                account_id: org.clone(),
                label: "Arbeit".into(),
                offers_audio: true,
                offers_video: true,
                in_context: true,
            }],
            directs: vec![SearchDirect {
                account_id: org,
                conversation_id: "19:ada".into(),
                email: "ada@work.example".into(),
                in_context: true,
            }],
            sip_audio: true,
            audio_label: "Anrufen".into(),
            video_label: "Video".into(),
        };

        assert!(search.choose_shared_row(&roster, 0).is_none());
        assert_eq!(
            search.choose_shared_row(&roster, 1),
            Some(SharedChoice::Person {
                person_id: PersonId("person:cam".into()),
                path: CallsPeoplePath::SipAudio {
                    phone: "+41791234567".into(),
                },
            })
        );
    }

    #[test]
    fn personen_offers_add_when_the_email_is_not_already_a_person() {
        use xbabel_core::{AccountId, DirectoryPerson, PersonId};

        use super::super::people::PersonenListEntry;

        let org = AccountId("teams-org".into());
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_personen_text("a"), Some("a".to_string()));
        search.store_personen(
            vec![
                DirectoryPerson {
                    id: "nia-org".into(),
                    account_id: org.clone(),
                    display_name: "Nia".into(),
                    email: Some("nia@org.example".into()),
                },
                DirectoryPerson {
                    id: "bea-org".into(),
                    account_id: org.clone(),
                    display_name: "Bea Hidden".into(),
                    email: Some("bea@work.example".into()),
                },
            ],
            None,
        );
        let offers: Vec<(String, bool)> = search
            .personen_rows(&SearchRoster {
                people: vec![
                    SearchPerson {
                        person_id: PersonId("person:ada@work.example".into()),
                        display_name: "Ada".into(),
                        emails: vec!["ada@work.example".into()],
                        phones: Vec::new(),
                        image: None,
                        visible: true,
                    },
                    SearchPerson {
                        person_id: PersonId("person:bea@work.example".into()),
                        display_name: "Bea".into(),
                        emails: vec!["bea@work.example".into()],
                        phones: Vec::new(),
                        image: None,
                        visible: false,
                    },
                ],
                accounts: vec![SearchAccount {
                    account_id: org,
                    label: "Arbeit".into(),
                    offers_audio: true,
                    offers_video: false,
                    in_context: true,
                }],
                directs: Vec::new(),
                sip_audio: false,
                audio_label: "Anrufen".into(),
                video_label: "Video".into(),
            })
            .into_iter()
            .filter_map(|row| match row {
                PersonenListEntry::Directory {
                    directory_person,
                    offers_add,
                    ..
                } => Some((directory_person.display_name, offers_add)),
                PersonenListEntry::Person(_) => None,
            })
            .collect();

        assert_eq!(
            offers,
            vec![("Nia".to_string(), true), ("Bea Hidden".to_string(), false)]
        );
    }

    #[test]
    fn a_directory_failure_leaves_the_person_list_and_shows_the_error() {
        use xbabel_core::{AccountId, PersonId};

        use super::super::people::PersonenListEntry;

        let mut search = PeopleSearch::new();
        assert_eq!(search.set_personen_text("Ada"), Some("Ada".to_string()));
        search.store_personen(Vec::new(), Some("substrate people down".into()));
        let names: Vec<String> = search
            .personen_rows(&SearchRoster {
                people: vec![SearchPerson {
                    person_id: PersonId("person:ada@work.example".into()),
                    display_name: "Ada".into(),
                    emails: vec!["ada@work.example".into()],
                    phones: Vec::new(),
                    image: None,
                    visible: true,
                }],
                accounts: vec![SearchAccount {
                    account_id: AccountId("teams-org".into()),
                    label: "Arbeit".into(),
                    offers_audio: false,
                    offers_video: false,
                    in_context: true,
                }],
                directs: Vec::new(),
                sip_audio: false,
                audio_label: "Anrufen".into(),
                video_label: "Video".into(),
            })
            .into_iter()
            .map(|row| match row {
                PersonenListEntry::Person(person) => person.display_name,
                PersonenListEntry::Directory {
                    directory_person, ..
                } => directory_person.display_name,
            })
            .collect();

        assert_eq!(names, vec!["Ada".to_string()]);
        assert_eq!(search.personen_error(), Some("substrate people down"));
    }

    #[test]
    fn neuer_chat_stays_chat_only() {
        use xbabel_core::{AccountId, DirectoryPerson, PersonId};

        use super::super::people::NeuerChatRow;

        let org = AccountId("teams-org".into());
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_neuer_chat_text("a"), Some("a".to_string()));
        search.store_neuer_chat(vec![DirectoryPerson {
            id: "nia-org".into(),
            account_id: org.clone(),
            display_name: "Nia".into(),
            email: Some("nia@org.example".into()),
        }]);
        let rows = search.neuer_chat_rows(&SearchRoster {
            people: vec![SearchPerson {
                person_id: PersonId("person:ada@work.example".into()),
                display_name: "Ada".into(),
                emails: vec!["ada@work.example".into()],
                phones: vec!["+41791234567".into()],
                image: None,
                visible: true,
            }],
            accounts: vec![SearchAccount {
                account_id: org.clone(),
                label: "Arbeit".into(),
                offers_audio: true,
                offers_video: true,
                in_context: true,
            }],
            directs: vec![SearchDirect {
                account_id: org.clone(),
                conversation_id: "19:ada".into(),
                email: "ada@work.example".into(),
                in_context: true,
            }],
            sip_audio: true,
            audio_label: "Anrufen".into(),
            video_label: "Video".into(),
        });

        match &rows[0] {
            NeuerChatRow::Person { paths, .. } => {
                assert_eq!(paths.len(), 1);
                assert_eq!(paths[0].account_id, org);
                assert_eq!(paths[0].conversation_id.as_deref(), Some("19:ada"));
                assert!(paths[0].directory_person.is_none());
            }
            NeuerChatRow::Directory { .. } => panic!("Ada was a DirectoryPerson"),
        }
        match &rows[1] {
            NeuerChatRow::Directory {
                directory_person, ..
            } => assert_eq!(directory_person.display_name, "Nia"),
            NeuerChatRow::Person { .. } => panic!("Nia was a Person"),
        }
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn the_shell_writes_the_shared_field_once_and_focus_does_not_search_again() {
        let main = include_str!("../main.rs");
        assert!(main.contains("focus_shared"));
        assert!(!main.contains("directory_search_query"));
        assert!(!main.contains("schedule_directory_search"));
        assert!(main.contains("set_calls_people_search_text"));
    }

    #[test]
    fn the_shell_views_read_the_search_module() {
        let calendar = concat!(
            include_str!("../ui_calendar/mod.rs"),
            include_str!("../ui_calendar/chats.rs"),
            include_str!("../ui_calendar/chat_list_column.rs"),
            include_str!("../ui_calendar/chat_thread.rs"),
            include_str!("../ui_calendar/calls.rs"),
            include_str!("../ui_calendar/today.rs"),
            include_str!("../ui_calendar/today_slot.rs"),
            include_str!("../ui_calendar/grids.rs"),
            include_str!("../ui_calendar/week.rs"),
            include_str!("../ui_calendar/center.rs"),
        );
        let people = include_str!("../ui_people.rs");
        let cockpit = concat!(
            include_str!("../ui_call_cockpit/mod.rs"),
            include_str!("../ui_call_cockpit/dial.rs"),
            include_str!("../ui_call_cockpit/media.rs"),
            include_str!("../ui_call_cockpit/widgets.rs"),
        );
        let compact = calendar
            .split("fn render_compact_directory_search")
            .nth(1)
            .expect("compact field")
            .split("fn render_neuer_chat_hits")
            .next()
            .expect("compact field body");
        assert!(compact.contains("people_search().shared_text()"));
        assert!(compact.contains("CallsPeoplePath::Chat"));
        assert!(compact.contains("CallsPeoplePath::Audio"));
        assert!(compact.contains("CallsPeoplePath::Video"));
        assert!(compact.contains("CallsPeoplePath::SipAudio"));
        assert!(compact.contains("choose_calls_people_row"));
        assert!(!compact.contains("Hinzufügen"));
        assert!(calendar.contains("\"chats-list\""));
        assert!(calendar.contains("\"call-idle\""));
        let ignores_line_breaks = |source: &str, needle: &str| {
            let source: String = source.split_whitespace().collect();
            let needle: String = needle.split_whitespace().collect();
            source.contains(&needle)
        };
        assert!(ignores_line_breaks(
            cockpit,
            "render_compact_directory_search(\"call-cockpit\""
        ));
        assert!(ignores_line_breaks(
            people,
            "people_search().personen_error()"
        ));
        assert!(people.contains("offers_add"));
        let neuer = calendar
            .split("fn render_neuer_chat_hits")
            .nth(1)
            .expect("Neuer Chat")
            .split("fn schedule_list_filter_sync")
            .next()
            .expect("Neuer Chat body");
        assert!(neuer.contains("NeuerChatCardLine"));
        assert!(!neuer.contains("SipAudio"));
        assert!(!neuer.contains("Hinzufügen"));
        assert!(!neuer.contains("CallsPeoplePath"));
    }

    #[test]
    fn each_search_follows_the_active_context() {
        use xbabel_core::{AccountId, DirectoryPerson, PersonId};

        use super::super::people::{CallsPeopleRow, NeuerChatRow, PersonenListEntry};

        let work = AccountId("teams-org".into());
        let home = AccountId("teams-home".into());
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("a"), Some("a".to_string()));
        assert_eq!(search.set_personen_text("a"), Some("a".to_string()));
        assert_eq!(search.set_neuer_chat_text("a"), Some("a".to_string()));
        let hidden = DirectoryPerson {
            id: "bea-home".into(),
            account_id: home.clone(),
            display_name: "Bea".into(),
            email: Some("bea@home.example".into()),
        };
        search.store_shared(vec![hidden.clone()]);
        search.store_personen(vec![hidden.clone()], None);
        search.store_neuer_chat(vec![hidden]);
        let roster = SearchRoster {
            people: vec![
                SearchPerson {
                    person_id: PersonId("person:ada".into()),
                    display_name: "Ada".into(),
                    emails: vec!["ada@work.example".into()],
                    phones: Vec::new(),
                    image: None,
                    visible: true,
                },
                SearchPerson {
                    person_id: PersonId("person:bea".into()),
                    display_name: "Bea".into(),
                    emails: vec!["bea@home.example".into()],
                    phones: Vec::new(),
                    image: None,
                    visible: false,
                },
            ],
            accounts: vec![
                SearchAccount {
                    account_id: work,
                    label: "Arbeit".into(),
                    offers_audio: false,
                    offers_video: false,
                    in_context: true,
                },
                SearchAccount {
                    account_id: home,
                    label: "Privat".into(),
                    offers_audio: false,
                    offers_video: false,
                    in_context: false,
                },
            ],
            directs: Vec::new(),
            sip_audio: false,
            audio_label: "Anrufen".into(),
            video_label: "Video".into(),
        };

        let shared_names: Vec<String> = search
            .shared_rows(&roster)
            .into_iter()
            .map(|row| match row {
                CallsPeopleRow::Person { display_name, .. } => display_name,
                CallsPeopleRow::Directory {
                    directory_person, ..
                } => directory_person.display_name,
            })
            .collect();
        let personen_names: Vec<String> = search
            .personen_rows(&roster)
            .into_iter()
            .map(|row| match row {
                PersonenListEntry::Person(person) => person.display_name,
                PersonenListEntry::Directory {
                    directory_person, ..
                } => directory_person.display_name,
            })
            .collect();
        let neuer_names: Vec<String> = search
            .neuer_chat_rows(&roster)
            .into_iter()
            .map(|row| match row {
                NeuerChatRow::Person { display_name, .. } => display_name,
                NeuerChatRow::Directory {
                    directory_person, ..
                } => directory_person.display_name,
            })
            .collect();

        assert_eq!(shared_names, vec!["Ada".to_string()]);
        assert_eq!(personen_names, vec!["Ada".to_string()]);
        assert_eq!(neuer_names, vec!["Ada".to_string()]);
    }
}
