use super::*;

#[test]
fn typed_query_places_a_person_after_the_channel_and_before_the_command() {
    use xbabel_core::{AddressBookEntry, ChannelSummary, ConversationKind};

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-sync".into(),
            title: "Sync Retro".into(),
            start_epoch_secs: 30_000,
            end_epoch_secs: 33_600,
            source_accounts: vec![AccountId("work-teams".into())],
            ..UnifiedEvent::default()
        })
        .expect("event");
    store
        .upsert_conversation(&xbabel_core::ConversationSummary {
            id: "chat-sync".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Sync with Ada".into(),
            unread_count: 1,
            latest_line: "notes".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@arbeit.example".into()),
            direct_participant_id: None,
        })
        .expect("conversation");
    store
        .upsert_channel(&ChannelSummary {
            id: "19:ops@thread.tacv2".into(),
            account_id: AccountId("work-teams".into()),
            title: "Sync Ops".into(),
            unread_count: 3,
            latest_line: "deploy notes".into(),
            team_id: None,
            image: None,
        })
        .expect("channel");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Sync Ada".into(),
            emails: vec!["sync.ada@arbeit.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("sync").expect("palette");
    let labels: Vec<&str> = hits
        .iter()
        .map(|item| match item {
            PaletteItem::Event { title, .. } => title.as_str(),
            PaletteItem::Conversation { title, .. } => title.as_str(),
            PaletteItem::Channel { title, .. } => title.as_str(),
            PaletteItem::Person { title, .. } => title.as_str(),
            PaletteItem::Command { label, .. } => label,
        })
        .collect();
    assert_eq!(
        labels,
        vec![
            "Sync Retro",
            "Sync with Ada",
            "Sync Ops",
            "Sync Ada",
            "Kalender jetzt syncen"
        ]
    );
}

#[test]
fn typed_query_keeps_at_most_eight_people() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    let rows = [
        ("a@work.example", "India sync"),
        ("b@work.example", "Hotel sync"),
        ("c@work.example", "Golf sync"),
        ("d@work.example", "Foxtrot sync"),
        ("e@work.example", "Echo sync"),
        ("f@work.example", "Delta sync"),
        ("g@work.example", "Charlie sync"),
        ("h@work.example", "Bravo sync"),
        ("i@work.example", "Alpha sync"),
    ];
    hub.person_mail_index_mut().ingest_address_book(
        rows.into_iter()
            .map(|(email, name)| AddressBookEntry {
                source_id: "work-book".into(),
                display_name: name.into(),
                emails: vec![email.into()],
                phones: Vec::new(),
                context: ContextKind::Work,
                image: None,
            })
            .collect(),
    );
    let hits = hub.search_palette("sync").expect("palette");
    assert_eq!(
        person_titles(&hits),
        [
            "Alpha sync",
            "Bravo sync",
            "Charlie sync",
            "Delta sync",
            "Echo sync",
            "Foxtrot sync",
            "Golf sync",
            "Hotel sync",
        ]
    );
}

#[test]
fn typed_query_hides_a_person_outside_the_context() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.set_context_filter(ContextFilter::Personal);
    let hits = hub.search_palette("ada").expect("palette");
    assert!(person_titles(&hits).is_empty());
}

#[test]
fn typed_query_matches_a_person_on_an_email() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@arbeit.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("arbeit").expect("palette");
    assert_eq!(person_titles(&hits), ["Ada"]);
}

#[test]
fn typed_query_matches_a_person_name_when_every_word_occurs() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Anna Meier".into(),
            emails: vec!["anna@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("Meier Anna").expect("palette");
    assert_eq!(person_titles(&hits), ["Anna Meier"]);
}

#[test]
fn typed_query_matches_when_the_name_and_an_email_split_the_words() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Anna Meier".into(),
            emails: vec!["anna@firma.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("meier firma").expect("palette");
    assert_eq!(person_titles(&hits), ["Anna Meier"]);
}

#[test]
fn typed_query_matches_a_person_on_a_stored_phone() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Cam".into(),
            emails: Vec::new(),
            phones: vec!["+41 79 111 11 11".into(), "044 222 22 22".into()],
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("0442222222").expect("palette");
    assert_eq!(person_titles(&hits), ["Cam"]);
}

#[test]
fn typed_query_ranks_a_person_equal_then_prefix_then_contains() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Aaa sync notes".into(),
            emails: vec!["contains@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Sync".into(),
            emails: vec!["equal@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Sync extra".into(),
            emails: vec!["prefix@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
    ]);
    let hits = hub.search_palette("sync").expect("palette");
    assert_eq!(
        person_titles(&hits),
        ["Sync", "Sync extra", "Aaa sync notes"]
    );
}

#[test]
fn typed_query_keeps_two_people_who_share_a_name() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Sam".into(),
            emails: vec!["sam.z@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Sam".into(),
            emails: vec!["sam.a@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
    ]);
    let hits = hub.search_palette("sam").expect("palette");
    let rows: Vec<(&str, &str)> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Person {
                title, subtitle, ..
            } => Some((title.as_str(), subtitle.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        rows,
        [("Sam", "sam.a@work.example"), ("Sam", "sam.z@work.example"),]
    );
}

#[test]
fn typed_query_orders_the_same_person_rank_by_name() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Zebra sync".into(),
            emails: vec!["a@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Alpha sync".into(),
            emails: vec!["z@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
    ]);
    let hits = hub.search_palette("sync").expect("palette");
    assert_eq!(person_titles(&hits), ["Alpha sync", "Zebra sync"]);
}

#[test]
fn typed_query_does_not_match_a_phone_outside_its_stored_form() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Cam".into(),
            emails: Vec::new(),
            phones: vec!["+41 79 111 11 11".into()],
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("079").expect("palette");
    assert!(person_titles(&hits).is_empty());
}

#[test]
fn typed_query_keeps_punctuation_on_the_person_word() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Anna".into(),
            emails: vec!["anna@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("anna,").expect("palette");
    assert!(person_titles(&hits).is_empty());
}

#[test]
fn typed_query_does_not_fold_person_umlauts() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Müller".into(),
            emails: vec!["mueller@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("Muller").expect("palette");
    assert!(person_titles(&hits).is_empty());
}

#[test]
fn typed_query_ignores_the_personen_search_text() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.set_personen_search_text("zzz");
    let hits = hub.search_palette("ada").expect("palette");
    assert_eq!(person_titles(&hits), ["Ada"]);
}

#[test]
fn typed_query_lists_a_person_who_belongs_to_work_and_personal() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@shared.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@shared.example".into()],
            phones: Vec::new(),
            context: ContextKind::Personal,
            image: None,
        },
    ]);
    hub.set_context_filter(ContextFilter::Personal);
    let hits = hub.search_palette("ada").expect("palette");
    assert_eq!(person_titles(&hits), ["Ada"]);
}

#[test]
fn typed_query_labels_a_person_with_every_email_and_the_person_badge() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada.alt@work.example".into(), "ada@work.example".into()],
            phones: vec!["+41 79 000 00 01".into()],
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("ada").expect("palette");
    let row = hits.iter().find_map(|item| match item {
        PaletteItem::Person {
            title,
            subtitle,
            badge,
            ..
        } => Some((title.as_str(), subtitle.as_str(), *badge)),
        _ => None,
    });
    assert_eq!(
        row,
        Some(("Ada", "ada.alt@work.example, ada@work.example", "Person"))
    );
}

#[test]
fn typed_query_labels_a_person_without_email_with_the_phones() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Cam".into(),
            emails: Vec::new(),
            phones: vec!["+41 79 111 11 11".into(), "079 222 22 22".into()],
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("cam").expect("palette");
    let subtitle = hits.iter().find_map(|item| match item {
        PaletteItem::Person { subtitle, .. } => Some(subtitle.as_str()),
        _ => None,
    });
    assert_eq!(subtitle, Some("+41791111111, 0792222222"));
}

#[test]
fn english_palette_labels_a_person_person() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.resolve_interface_language("en");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("ada").expect("palette");
    let badge = hits.iter().find_map(|item| match item {
        PaletteItem::Person { badge, .. } => Some(*badge),
        _ => None,
    });
    assert_eq!(badge, Some("Person"));
}

#[test]
fn whitespace_query_lists_commands_without_people() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("   ").expect("palette");
    assert!(
        hits.iter()
            .any(|item| matches!(item, PaletteItem::Command { .. }))
    );
    assert!(person_titles(&hits).is_empty());
}

#[test]
fn typed_query_lists_the_direct_before_the_person_who_shares_the_email() {
    use xbabel_core::{AddressBookEntry, ConversationKind};

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_conversation(&xbabel_core::ConversationSummary {
            id: "chat-ada".into(),
            account_id: AccountId("work-teams".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@arbeit.example".into()),
            direct_participant_id: None,
        })
        .expect("conversation");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@arbeit.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let hits = hub.search_palette("ada@arbeit.example").expect("palette");
    let kinds: Vec<&str> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Conversation { title, .. } if title == "Ada Lovelace" => {
                Some("conversation")
            }
            PaletteItem::Person { title, .. } if title == "Ada Lovelace" => Some("person"),
            _ => None,
        })
        .collect();
    assert_eq!(kinds, ["conversation", "person"]);
}

#[test]
fn typed_query_skips_a_directory_person_a_mail_subject_and_a_draft() {
    use xbabel_core::{
        AddressBookEntry, DirectoryPerson, DraftProposal, DraftProposalKind, MailMessage,
    };
    use xbabel_store::DraftStore;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .create_draft(&DraftProposal {
            id: "draft-budget".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: AccountId("work-teams".into()),
            conversation_id: Some("19:ada".into()),
            body: "Budgetgeheim bleibt ein Entwurf".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        })
        .expect("draft");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
        id: "mail-budget".into(),
        source_id: "mail".into(),
        context: ContextKind::Work,
        subject: "Budgetgeheim".into(),
        snippet: "nur die Post".into(),
        sent_at_epoch_secs: 1_700_000_100,
        from: vec!["ada@work.example".into()],
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        body: None,
        attachments: Vec::new(),
    }]);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(AccountId("work-teams".into()), Vec::new())
            .with_directory_hits(vec![DirectoryPerson {
                id: "dir-budget".into(),
                account_id: AccountId("work-teams".into()),
                display_name: "Budgetgeheim".into(),
                email: Some("budget@directory.example".into()),
            }]),
    );
    assert_eq!(
        hub.today_drafts_preview()
            .expect("draft is cached")
            .total_count,
        1
    );
    let hits = hub.search_palette("Budgetgeheim").expect("palette");
    let labels: Vec<&str> = hits
        .iter()
        .map(|item| match item {
            PaletteItem::Event { title, .. }
            | PaletteItem::Conversation { title, .. }
            | PaletteItem::Channel { title, .. }
            | PaletteItem::Person { title, .. } => title.as_str(),
            PaletteItem::Command { label, .. } => label,
        })
        .collect();
    assert!(labels.is_empty());
}

#[test]
fn choosing_a_visible_person_opens_the_card_and_clears_the_personen_search() {
    use xbabel_core::{AddressBookEntry, DirectoryPerson, MailMessage};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
        id: "mail-1".into(),
        source_id: "mail".into(),
        context: ContextKind::Work,
        subject: "Hallo Ada".into(),
        snippet: "kurz".into(),
        sent_at_epoch_secs: 1_700_000_100,
        from: vec!["ada@work.example".into()],
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        body: Some("Der ganze Brief".into()),
        attachments: Vec::new(),
    }]);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(AccountId("work-teams".into()), Vec::new())
            .with_directory_hits(vec![DirectoryPerson {
                id: "bea-id".into(),
                account_id: AccountId("work-teams".into()),
                display_name: "Bea".into(),
                email: Some("bea@directory.example".into()),
            }]),
    );
    hub.set_personen_search_text("Bea");
    assert_eq!(hub.personen_directory_hits().len(), 1);
    hub.set_section(HubSection::Calendar);
    let person_id = hub.personen_list()[0].person_id.clone();
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Person { title, .. } if title == "Ada"))
        .expect("person");
    hub.execute_palette_item(&item, 1_700_000_200)
        .expect("open");
    let sheet = hub.person_sheet().expect("mail card");
    assert_eq!(
        (
            hub.section(),
            sheet.person_id.clone(),
            sheet.messages.first().map(|message| message.id.as_str()),
            hub.personen_search_text(),
            hub.personen_directory_hits().len(),
            hub.personen_list()
                .iter()
                .any(|row| row.person_id == person_id),
        ),
        (
            HubSection::Personen,
            Some(person_id),
            Some("mail-1"),
            "",
            0,
            true,
        )
    );
}

#[test]
fn choosing_a_person_keeps_the_other_section_filters() {
    use super::super::chats::ChatTriageTab;
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    hub.set_section(HubSection::Groups);
    hub.set_chat_filter_query("dinner");
    hub.set_chat_triage_tab(ChatTriageTab::Mentions);
    hub.set_section(HubSection::Channels);
    hub.set_chat_filter_query("ops");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Person { .. }))
        .expect("person");
    hub.execute_palette_item(&item, 1_700_000_200)
        .expect("open");
    assert_eq!(
        (
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Chats),
            hub.chat_triage_tab,
            hub.conversation_stream().filter_of(HubSection::Groups),
            hub.groups_triage_tab,
            hub.conversation_stream().filter_of(HubSection::Channels),
        ),
        (
            HubSection::Personen,
            "ada",
            ChatTriageTab::Unread,
            "dinner",
            ChatTriageTab::Mentions,
            "ops",
        )
    );
}

#[test]
fn choosing_a_person_leaves_the_active_call() {
    use super::super::chats::CallBanner;
    use xbabel_core::{AddressBookEntry, CallState};

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.call.call_banner = Some(CallBanner {
        account_id: AccountId("work-teams".into()),
        state: CallState::Connected,
    });
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Person { .. }))
        .expect("person");
    hub.execute_palette_item(&item, 1_700_000_200)
        .expect("open");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn choosing_a_person_does_not_place_a_call_or_start_composing() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Person { .. }))
        .expect("person");
    hub.execute_palette_item(&item, 1_700_000_200)
        .expect("open");
    let no_call = hub.call_banner().is_none();
    let open_chat = hub.selected_conversation_id().map(str::to_string);
    let no_composer = hub.take_composer_prefill().is_none();
    assert_eq!((no_call, open_chat, no_composer), (true, None, true));
}

#[test]
fn choosing_a_person_outside_the_context_keeps_the_section_and_filters() {
    use xbabel_core::AddressBookEntry;

    let mut hub = work_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("keep");
    hub.set_personen_search_text("Bea");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Person { .. }))
        .expect("person");
    hub.set_context_filter(ContextFilter::Personal);
    let err = hub
        .execute_palette_item(&item, 1_700_000_200)
        .expect_err("no longer eligible");
    assert_eq!(
        (
            err.to_string(),
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Chats),
            hub.personen_search_text(),
            hub.person_sheet().is_none(),
        ),
        (
            "Der Eintrag ist in diesem Kontext nicht mehr sichtbar.".to_string(),
            HubSection::Calendar,
            "keep",
            "Bea",
            true,
        )
    );
}

#[test]
fn opening_a_person_clears_the_today_selection() {
    use xbabel_core::AddressBookEntry;

    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-plan".into(),
            title: "Plan".into(),
            start_epoch_secs: 4_000_000_000,
            end_epoch_secs: 4_000_003_600,
            source_accounts: vec![AccountId("work-teams".into())],
            ..UnifiedEvent::default()
        })
        .expect("event");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.set_section(HubSection::Today);
    hub.select_event("ev-plan");
    assert!(hub.selected_event().is_some());
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Person { .. }))
        .expect("person");
    hub.execute_palette_item(&item, 1_700_000_200)
        .expect("open");
    assert!(hub.selected_event().is_none());
}

fn work_hub() -> HubController {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot(config, Box::new(store)).expect("boot")
}

fn person_titles(hits: &[PaletteItem]) -> Vec<&str> {
    hits.iter()
        .filter_map(|item| match item {
            PaletteItem::Person { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect()
}
