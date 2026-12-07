use super::*;

#[test]
fn english_person_sheet_title_keeps_the_word_person() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("en");
    assert_eq!(hub.person_sheet_title("Ada"), "Person · Ada");
}

#[test]
fn the_person_card_reads_the_directory_hit_the_search_keeps() {
    use xbabel_core::DirectoryPerson;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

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
        TeamsOrgLibraryChat::connected(org.clone(), Vec::new()).with_directory_hits(vec![
            DirectoryPerson {
                id: "nia-org".into(),
                account_id: org,
                display_name: "Nia".into(),
                email: Some("nia@org.example".into()),
            },
        ]),
    );
    hub.set_personen_search_text("nia");

    assert!(std::ptr::eq(
        hub.personen_directory_hits(),
        hub.people_search().personen_hits(),
    ));
}

#[test]
fn personen_write_labels_follow_interface_language() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("de");
    assert_eq!(hub.personen_add_label(), "Hinzufügen");
    assert_eq!(hub.personen_new_label(), "Neu");
    assert_eq!(hub.neuer_chat_cancel_label(), "Abbrechen");
    assert_eq!(hub.personen_save_label(), "Speichern");
    assert_eq!(hub.personen_name_placeholder(), "Name");
    assert_eq!(hub.personen_email_placeholder(), "E-Mail");
    assert_eq!(hub.personen_phone_placeholder(), "Telefon");
    assert_eq!(hub.personen_edit_label(), "Bearbeiten");
    assert_eq!(hub.personen_remove_label(), "Entfernen");
    assert_eq!(hub.personen_add_to_source_label(), "Zur Quelle");
    assert_eq!(hub.personen_reconcile_label(), "Abgleichen");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(hub.personen_add_label(), "Add");
    assert_eq!(hub.personen_new_label(), "New");
    assert_eq!(hub.neuer_chat_cancel_label(), "Cancel");
    assert_eq!(hub.personen_save_label(), "Save");
    assert_eq!(hub.personen_name_placeholder(), "Name");
    assert_eq!(hub.personen_email_placeholder(), "Email");
    assert_eq!(hub.personen_phone_placeholder(), "Phone");
    assert_eq!(hub.personen_edit_label(), "Edit");
    assert_eq!(hub.personen_remove_label(), "Remove");
    assert_eq!(hub.personen_add_to_source_label(), "Add to source");
    assert_eq!(hub.personen_reconcile_label(), "Reconcile");
}

#[test]
fn person_sheet_from_participant_lists_flat_history_and_respects_context() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "ab".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.person_mail_index_mut().ingest_mail(vec![
        MailMessage {
            id: "w".into(),
            source_id: "m".into(),
            context: ContextKind::Work,
            subject: "Work".into(),
            snippet: "w".into(),
            sent_at_epoch_secs: 1_700_000_200,
            from: vec!["ada@example.com".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        },
        MailMessage {
            id: "p".into(),
            source_id: "m".into(),
            context: ContextKind::Personal,
            subject: "Personal".into(),
            snippet: "p".into(),
            sent_at_epoch_secs: 1_700_000_100,
            from: vec!["ada@example.com".into()],
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        },
    ]);

    hub.set_context_filter(ContextFilter::Work);
    hub.open_person_sheet_for_participant("Ada", Some("ada@example.com"), 1_700_000_300);
    let sheet = hub.person_sheet().expect("sheet");
    assert_eq!(sheet.messages.len(), 1);
    assert_eq!(sheet.messages[0].id, "w");
    assert!(sheet.empty_reason.is_none());
}

#[test]
fn mails_on_a_direct_opens_the_sheet_with_the_participant_email() {
    let mut hub = boot_hub();
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada".into(),
        account_id: AccountId("teams-org".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@example.com".into()),
        direct_participant_id: None,
    });
    hub.open_thread = Some(super::chats::OpenThread {
        conversation_id: "19:ada".into(),
        lines: Vec::new(),
    });
    hub.open_person_sheet_for_open_conversation(1_700_000_000);
    let sheet = hub.person_sheet().expect("sheet");
    assert_eq!(sheet.email.as_deref(), Some("ada@example.com"));
    assert!(sheet.empty_reason.is_none());
}

#[test]
fn participant_without_email_shows_honest_empty_state() {
    let mut hub = boot_hub();
    hub.open_person_sheet_for_participant("Mystery", None, 1_700_000_000);
    let sheet = hub.person_sheet().expect("sheet");
    assert!(sheet.messages.is_empty());
    assert_eq!(sheet.empty_reason.as_deref(), Some("keine Mail-Identität"));
}

#[test]
fn english_person_without_email_explains_the_missing_identity() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("en");
    hub.open_person_sheet_for_participant("Mystery", None, 1_700_000_000);
    let sheet = hub.person_sheet().expect("sheet");
    assert_eq!(sheet.empty_reason.as_deref(), Some("No mail identity"));
}

#[test]
fn german_person_sheet_closes_with_swiss_spelling() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("de");
    assert_eq!(hub.person_close(), "Schliessen");
}

#[test]
fn english_person_sheet_closes() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("en");
    assert_eq!(hub.person_close(), "Close");
}

#[test]
fn english_person_sheet_names_a_missing_subject() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("en");
    assert_eq!(hub.person_missing_subject(), "(no subject)");
}

#[test]
fn german_person_sheet_names_a_missing_subject() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("de");
    assert_eq!(hub.person_missing_subject(), "(ohne Betreff)");
}

#[test]
fn manual_email_links_locally_and_body_open_is_local_only() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
        id: "m1".into(),
        source_id: "imap".into(),
        context: ContextKind::Personal,
        subject: "Hi".into(),
        snippet: "hello".into(),
        sent_at_epoch_secs: 1_700_000_000,
        from: vec!["ada@example.com".into()],
        to: Vec::new(),
        cc: Vec::new(),
        bcc: Vec::new(),
        body: Some("full body".into()),
        attachments: vec![MailAttachmentMeta {
            name: "a.pdf".into(),
            size_bytes: 12,
            content_type: "application/pdf".into(),
        }],
    }]);

    hub.open_person_sheet_for_participant("Ada", None, 1_700_000_100);
    hub.assign_manual_email_to_open_person("ada@example.com", 1_700_000_100)
        .expect("assign");
    let sheet = hub.person_sheet().expect("sheet");
    assert_eq!(sheet.messages.len(), 1);

    hub.open_mail_message_in_sheet("m1", None, Vec::new())
        .expect("open");
    assert!(hub.person_sheet_message_opened("m1"));
    let sheet = hub.person_sheet().expect("sheet");
    assert_eq!(sheet.selected_body.as_deref(), Some("full body"));
    assert_eq!(sheet.selected_attachments.len(), 1);
    assert_eq!(sheet.selected_attachments[0].name, "a.pdf");
}

#[test]
fn group_conversation_requires_participant_pick() {
    let hub = boot_hub();
    assert!(hub.open_person_sheet_from_group_requires_pick());
}

#[test]
fn dialer_and_person_phone_place_sip_call_on_context_account() {
    use xbabel_core::SipTransport;

    let mut hub = boot_hub();
    let endpoint_id = hub
        .add_sip_account(
            "Work SIP",
            "sip:pbx.example.test",
            "1001",
            "pw",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip");

    hub.dial_sip_target(&endpoint_id, "+41 79 123 45 67")
        .expect("dial e164");
    assert_eq!(
        hub.call_banner().map(|b| b.state),
        Some(CallState::Connected)
    );
    let account_id = hub.config().sip_endpoints[0].account_id.clone();
    hub.hangup_call(&account_id).expect("hangup");

    let person_id = hub
        .person_mail_index_mut()
        .ensure_person_for_email("Ada", "ada@example.com");
    hub.assign_phone_to_person(&person_id, "+41 79 123 45 67")
        .expect("assign phone");
    assert_eq!(
        hub.person_mail_index()
            .person(&person_id)
            .expect("person")
            .phones,
        vec!["+41791234567".to_string()]
    );

    hub.dial_person_phone(&person_id, "+41791234567", ContextKind::Work)
        .expect("dial person");
    assert_eq!(
        hub.call_banner().map(|b| b.state),
        Some(CallState::Connected)
    );
}

#[test]
fn rail_offers_groups_after_chats_with_language_hover_and_shortcuts() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("de");
    let german: Vec<(HubSection, char, String, RailIcon)> = hub
        .area_rail()
        .into_iter()
        .map(|entry| {
            (
                entry.section,
                entry.shortcut_digit,
                entry.hover_name,
                entry.icon,
            )
        })
        .collect();
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let english: Vec<(HubSection, char, String, RailIcon)> = hub
        .area_rail()
        .into_iter()
        .map(|entry| {
            (
                entry.section,
                entry.shortcut_digit,
                entry.hover_name,
                entry.icon,
            )
        })
        .collect();

    assert_eq!(
        german,
        vec![
            (HubSection::Today, '1', "Heute".to_string(), RailIcon::Today),
            (
                HubSection::Calendar,
                '2',
                "Kalender".to_string(),
                RailIcon::Calendar,
            ),
            (HubSection::Chats, '3', "Chats".to_string(), RailIcon::Chats),
            (
                HubSection::Groups,
                '4',
                "Gruppen".to_string(),
                RailIcon::Groups,
            ),
            (
                HubSection::Channels,
                '5',
                "Kanäle".to_string(),
                RailIcon::Channels,
            ),
            (
                HubSection::Personen,
                '6',
                "Personen".to_string(),
                RailIcon::Personen,
            ),
            (HubSection::Calls, '7', "Calls".to_string(), RailIcon::Calls),
            (
                HubSection::Drafts,
                '8',
                "Entwürfe".to_string(),
                RailIcon::Drafts,
            ),
            (
                HubSection::Settings,
                '9',
                "Einstellungen".to_string(),
                RailIcon::Settings,
            ),
        ]
    );
    assert_eq!(
        english,
        vec![
            (HubSection::Today, '1', "Today".to_string(), RailIcon::Today),
            (
                HubSection::Calendar,
                '2',
                "Calendar".to_string(),
                RailIcon::Calendar,
            ),
            (HubSection::Chats, '3', "Chats".to_string(), RailIcon::Chats),
            (
                HubSection::Groups,
                '4',
                "Groups".to_string(),
                RailIcon::Groups,
            ),
            (
                HubSection::Channels,
                '5',
                "Channels".to_string(),
                RailIcon::Channels,
            ),
            (
                HubSection::Personen,
                '6',
                "People".to_string(),
                RailIcon::Personen,
            ),
            (HubSection::Calls, '7', "Calls".to_string(), RailIcon::Calls),
            (
                HubSection::Drafts,
                '8',
                "Drafts".to_string(),
                RailIcon::Drafts,
            ),
            (
                HubSection::Settings,
                '9',
                "Settings".to_string(),
                RailIcon::Settings,
            ),
        ]
    );
    assert!(hub.switch_section_by_shortcut("4", false));
    assert_eq!(hub.section(), HubSection::Groups);
    assert!(hub.switch_section_by_shortcut("5", false));
    assert_eq!(hub.section(), HubSection::Channels);
    assert!(hub.switch_section_by_shortcut("6", false));
    assert_eq!(hub.section(), HubSection::Personen);
    assert!(hub.switch_section_by_shortcut("7", false));
    assert_eq!(hub.section(), HubSection::Calls);
    assert!(hub.switch_section_by_shortcut("8", false));
    assert_eq!(hub.section(), HubSection::Drafts);
    assert!(hub.switch_section_by_shortcut("9", false));
    assert_eq!(hub.section(), HubSection::Settings);
}

#[test]
fn personen_list_shows_cached_people_of_the_active_context() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Sam".into(),
            emails: vec!["sam.z@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Sam".into(),
            emails: vec!["sam.a@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada.alt@work.example".into(), "ada@work.example".into()],
            phones: vec!["+41 79 000 00 01".into()],
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Bea".into(),
            emails: vec!["bea@personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        },
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Cam".into(),
            emails: Vec::new(),
            phones: vec!["+41 79 111 11 11".into(), "079 222 22 22".into()],
            image: None,
            context: ContextKind::Work,
        },
    ]);
    hub.set_context_filter(ContextFilter::Work);

    let rows = hub.personen_list();
    let shown: Vec<(String, Vec<String>)> = rows
        .iter()
        .map(|row| (row.display_name.clone(), row.emails_or_phones.clone()))
        .collect();
    assert_eq!(
        shown,
        vec![
            (
                "Ada".into(),
                vec!["ada.alt@work.example".into(), "ada@work.example".into(),]
            ),
            (
                "Cam".into(),
                vec!["+41791111111".into(), "0792222222".into()]
            ),
            ("Sam".into(), vec!["sam.a@work.example".into()]),
            ("Sam".into(), vec!["sam.z@work.example".into()]),
        ]
    );
    assert_eq!(
        rows[0].person_id,
        PersonId("person:ada.alt@work.example".into())
    );
    assert!(rows.iter().all(|row| !row.display_name.eq("Bea")));
}

#[test]
fn choosing_a_personen_row_stays_there_and_shows_the_mail_card() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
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
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();

    hub.choose_personen_row(&person_id, 1_700_000_200);

    assert_eq!(hub.section(), HubSection::Personen);
    let sheet = hub.person_sheet().expect("mail card");
    assert_eq!(sheet.person_id.as_ref(), Some(&person_id));
    assert_eq!(sheet.display_name, "Ada");
    assert_eq!(sheet.messages.len(), 1);
    assert_eq!(sheet.messages[0].id, "mail-1");
    assert_eq!(sheet.messages[0].subject, "Hallo Ada");
}

#[test]
fn an_empty_context_shows_an_empty_personen_list() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.set_context_filter(ContextFilter::Personal);
    hub.open_personen();

    assert_eq!(hub.section(), HubSection::Personen);
    assert!(hub.personen_list().is_empty());
}

#[test]
fn command_palette_finds_a_cached_person_and_the_unified_event() {
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-sprint".into(),
            title: "Sprint Planning".into(),
            start_epoch_secs: 100,
            end_epoch_secs: 200,
            ..UnifiedEvent::default()
        })
        .expect("event");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.open_personen();

    let people = hub.search_palette("Ada Lovelace").expect("palette");
    assert!(people.iter().any(|item| matches!(
        item,
        PaletteItem::Person { title, .. } if title == "Ada Lovelace"
    )));
    let events = hub.search_palette("Sprint Planning").expect("palette");
    assert!(events.iter().any(|item| matches!(
        item,
        PaletteItem::Event { title, .. } if title == "Sprint Planning"
    )));
}

#[test]
fn person_card_shows_the_same_path_buttons_from_every_origin() {
    let (mut hub, person_id) = ada_with_org_conversation();
    let now = 1_700_000_200;

    hub.open_personen();
    hub.choose_personen_row(&person_id, now);
    let from_personen = hub.person_path_buttons();
    assert_arbeit_chat_path(&from_personen);
    hub.close_person_sheet();

    hub.open_person_sheet_from_conversation("19:ada", now);
    let from_conversation = hub.person_path_buttons();
    assert_eq!(from_conversation, from_personen);

    hub.close_person_sheet();
    hub.call.active_call_conversation_id = Some("19:ada".into());
    hub.call.call_banner = Some(super::chats::CallBanner {
        account_id: AccountId("teams-org".into()),
        state: CallState::Connected,
    });
    hub.open_person_sheet_from_call(now);
    let from_call = hub.person_path_buttons();
    assert_eq!(from_call, from_personen);

    hub.close_person_sheet();
    hub.call.call_banner = None;
    hub.call.active_call_conversation_id = None;
    hub.cached_events.push(UnifiedEvent {
        id: "ev-ada".into(),
        title: "Sync".into(),
        start_epoch_secs: 1_700_000_000,
        end_epoch_secs: 1_700_000_600,
        source_accounts: vec![AccountId("teams-org".into())],
        meeting_links: vec![MeetingLink {
            platform: MeetingPlatform::Jitsi,
            url: "https://meet.jit.si/ada".into(),
        }],
        ..UnifiedEvent::default()
    });
    hub.join_event_meeting("ev-ada", now).expect("MeetingStage");
    hub.open_person_sheet_from_meeting_participant(
        &xbabel_core::Participant {
            id: "ada".into(),
            display_name: "Ada".into(),
            email: Some("ada@work.example".into()),
        },
        now,
    );
    let from_meeting = hub.person_path_buttons();
    assert_eq!(from_meeting, from_personen);
}

#[test]
fn existing_direct_opens_that_conversation_and_does_not_start_another() {
    let (mut hub, person_id) = ada_with_org_conversation();
    hub.note_live_session(AccountId("teams-org".into()), 9222);
    hub.attach_chat_provider(Box::new(ListingChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.open_personen();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    let before: Vec<String> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.id.clone())
        .collect();
    assert_eq!(before, vec!["19:ada".to_string()]);

    hub.open_person_chat_path(&AccountId("teams-org".into()))
        .expect("focus existing 1:1");

    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        hub.open_thread().map(|open| open.conversation_id.as_str()),
        Some("19:ada")
    );
    let after: Vec<String> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.id.clone())
        .collect();
    assert_eq!(after, vec!["19:ada".to_string()]);
    assert!(hub.chat_error().is_none());
}

#[test]
fn call_path_switches_to_calls() {
    let (mut hub, person_id) = ada_with_org_conversation();
    hub.note_live_session(AccountId("teams-org".into()), 9222);
    hub.attach_chat_provider(Box::new(ListingChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: AccountId("teams-org".into()),
        state: None,
    }));
    hub.open_personen();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    assert!(hub.person_path_buttons().iter().any(|button| {
        button.label == "Arbeit"
            && matches!(
                &button.path,
                PersonPath::Audio { account_id }
                    if account_id == &AccountId("teams-org".into())
            )
    }));

    hub.place_person_call_path(
        &AccountId("teams-org".into()),
        xbabel_core::CallStartMedia::Audio,
    )
    .expect("audio call");

    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(hub.active_call_conversation_id(), Some("19:ada"));
    assert!(hub.active_stage().is_none());
    assert!(!hub.active_call_camera());
}

#[test]
fn video_account_offers_audio_and_video() {
    let (mut hub, person_id) = ada_with_org_conversation();
    hub.open_personen();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    let buttons = hub.person_path_buttons();
    let org = AccountId("teams-org".into());
    assert!(buttons.iter().any(|button| {
        button.label == "Arbeit"
            && matches!(&button.path, PersonPath::Audio { account_id } if account_id == &org)
    }));
    assert!(buttons.iter().any(|button| {
        button.label == "Arbeit"
            && matches!(&button.path, PersonPath::Video { account_id } if account_id == &org)
    }));
}

#[test]
fn sip_path_offers_audio_only() {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("sip-work".into()),
            display_name: "Nebenstelle".into(),
            provider: ProviderKind::Sip,
            context: ContextKind::Work,
        }],
        sip_endpoints: vec![xbabel_core::SipEndpointConfig {
            id: "ep-1".into(),
            account_id: AccountId("sip-work".into()),
            context: ContextKind::Work,
            name: "Desk".into(),
            enabled: true,
            registrar: "sip:pbx.example".into(),
            username: "100".into(),
            transport: xbabel_core::SipTransport::Udp,
            stun_url: None,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Cam".into(),
            emails: Vec::new(),
            phones: vec!["+41791234567".into()],
            image: None,
            context: ContextKind::Work,
        }]);
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);

    let buttons = hub.person_path_buttons();
    assert!(buttons.iter().any(|button| {
        button.label == "+41791234567"
            && matches!(&button.path, PersonPath::SipAudio { phone } if phone == "+41791234567")
    }));
    assert!(
        buttons
            .iter()
            .all(|button| !matches!(button.path, PersonPath::Video { .. }))
    );
}

#[test]
fn account_that_cannot_call_shows_unavailable_and_does_not_dial() {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-personal".into()),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@live.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }]);
    hub.set_context_filter(ContextFilter::Personal);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada-personal".into(),
        account_id: AccountId("teams-personal".into()),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@live.example".into()),
        direct_participant_id: None,
    });
    hub.attach_call_provider(Box::new(ReadyCall {
        account_id: AccountId("teams-personal".into()),
        state: None,
    }));
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);

    let error = hub
        .place_person_call_path(
            &AccountId("teams-personal".into()),
            xbabel_core::CallStartMedia::Audio,
        )
        .expect_err("must not dial");

    assert_eq!(
        error.message,
        "Personal-Anruf für Ada ist erst in Welle 2 verfügbar (teams.live.com noch nicht erfasst)"
    );
    assert_eq!(
        hub.chat_error(),
        Some(
            "Personal-Anruf für Ada ist erst in Welle 2 verfügbar (teams.live.com noch nicht erfasst)"
        )
    );
    assert_eq!(hub.section(), HubSection::Personen);
    assert!(hub.call_banner().is_none());
    assert!(hub.active_call_conversation_id().is_none());
}

#[test]
fn several_paths_are_separate_buttons() {
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("teams-org".into()),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("teams-personal".into()),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada-org".into(),
        account_id: AccountId("teams-org".into()),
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
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada-personal".into(),
        account_id: AccountId("teams-personal".into()),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@work.example".into()),
        direct_participant_id: None,
    });
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);

    let buttons = hub.person_path_buttons();
    let chat_labels: Vec<&str> = buttons
        .iter()
        .filter(|button| matches!(button.path, PersonPath::Chat { .. }))
        .map(|button| button.label.as_str())
        .collect();
    assert_eq!(chat_labels, vec!["Arbeit", "Privat"]);
}

#[test]
fn person_without_a_path_keeps_the_mail_list() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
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
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);

    assert!(hub.person_path_buttons().is_empty());
    let sheet = hub.person_sheet().expect("mail card");
    assert_eq!(sheet.messages.len(), 1);
    assert_eq!(sheet.messages[0].id, "mail-1");
    assert_eq!(sheet.messages[0].subject, "Hallo Ada");
}

#[test]
fn personen_search_text_stays_separate_and_empty_lists_the_active_context() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Bea".into(),
            emails: vec!["bea@personal.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        },
    ]);
    hub.set_context_filter(ContextFilter::Work);
    hub.set_chat_filter_query("Chats needle");
    hub.search_directory_in_context("Calls needle")
        .expect("Calls search");

    hub.set_personen_search_text("");

    assert_eq!(hub.personen_search_text(), "");
    assert_eq!(hub.chat_filter_query(), "Chats needle");
    assert_eq!(hub.calls_people_search_text(), "Calls needle");
    let names: Vec<String> = hub
        .personen_search_rows()
        .iter()
        .map(|row| match row {
            PersonenListEntry::Person(person) => person.display_name.clone(),
            PersonenListEntry::Directory { .. } => {
                panic!("empty Personen search listed a DirectoryPerson")
            }
        })
        .collect();
    assert_eq!(names, vec!["Ada".to_string()]);
}

#[test]
fn chats_calls_and_the_cockpit_keep_one_shared_search_text() {
    let mut hub = boot_hub();
    hub.set_section(HubSection::Chats);
    hub.set_calls_people_search_text("Ada");
    hub.set_personen_search_text("Bea");
    hub.set_neuer_chat_text("Cam");
    assert_eq!(hub.people_search().shared_text(), "Ada");
    assert_eq!(hub.people_search().personen_text(), "Bea");
    assert_eq!(hub.people_search().neuer_chat_text(), "Cam");

    hub.set_section(HubSection::Calls);
    assert_eq!(hub.people_search().shared_text(), "Ada");
    hub.set_active_call_conversation(Some("19:ada".into()));
    hub.set_section(HubSection::Chats);
    hub.return_to_active_call();
    assert_eq!(hub.section(), HubSection::Calls);
    assert_eq!(hub.people_search().shared_text(), "Ada");
    assert_eq!(hub.people_search().personen_text(), "Bea");
    assert_eq!(hub.people_search().neuer_chat_text(), "Cam");
    assert_eq!(hub.set_calls_people_search_text("Ada"), None);
}
