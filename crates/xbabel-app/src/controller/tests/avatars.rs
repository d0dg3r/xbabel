use super::*;
use std::time::SystemTime;
use xbabel_core::{ChannelSummary, ChatLine, ConversationKind, ConversationSummary};
use xbabel_store::AvatarCache;
use xbabel_teams::org_chat::{TeamsOrgLibraryChat, org_team_photo_cache_key};
use xbabel_teams::participant_avatar::participant_avatar_cache_key;

/// Neutral **Avatar** key of an Org **Participant** by object id (ADR-0032).
fn org_participant_key(object_id: &str) -> String {
    participant_avatar_cache_key(&format!("8:orgid:{object_id}"))
}

fn test_hub_with_avatar_cache() -> (HubController, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("avatar cache tempdir");
    let store = SqliteHubStore::open_in_memory().expect("in-memory store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot hub");
    hub.set_avatar_cache(AvatarCache::new(dir.path().to_path_buf()));
    (hub, dir)
}

#[test]
fn hub_serves_cached_avatar_path_on_chat_list_row_and_open_stream() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let cached = hub
        .avatar_cache()
        .store(
            &org_participant_key("ada-oid"),
            b"\x89PNG\r\n\x1a\nfake",
            "image/png",
            now,
        )
        .expect("store cached avatar");
    let expected = cached.to_string_lossy().into_owned();

    let org = AccountId("teams-org".into());
    let conv_id = "19:ada_me@unq.gbl.spaces".to_string();
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: conv_id.clone(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 1,
            latest_line: "Hallo".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@contoso.example.com".into()),
            direct_participant_id: Some("ada-oid".into()),
        }],
    )
    .with_conversation_messages(
        conv_id.clone(),
        vec![
            ChatLine::plain("m1", "Hallo"),
            ChatLine::plain("m2", "Hi Ada").with_from_self(true),
        ],
        1_700_000_000,
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation(&conv_id).expect("open direct chat");
    hub.settle_open_history();

    let rows = hub.chat_list_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].image.as_deref(), Some(expected.as_str()));

    let stream = hub.prepared_stream().expect("prepared stream");
    assert_eq!(stream.header_image.as_deref(), Some(expected.as_str()));
    assert_eq!(stream.messages.len(), 2);
    assert_eq!(
        stream.messages[0].sender_image.as_deref(),
        Some(expected.as_str())
    );
    assert_eq!(stream.messages[1].sender_image, None);
}

#[test]
fn hub_serves_cached_team_logo_path_on_channel_list_row() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let team_guid = "11111111-2222-3333-4444-555555555555";
    let cached = hub
        .avatar_cache()
        .store(
            &org_team_photo_cache_key(team_guid),
            b"\x89PNG\r\n\x1a\nlogo",
            "image/png",
            now,
        )
        .expect("store cached team logo");
    let expected = cached.to_string_lossy().into_owned();

    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected_with_channels(
        org.clone(),
        Vec::new(),
        vec![
            ChannelSummary {
                id: "19:general@thread.tacv2".into(),
                account_id: org.clone(),
                title: "Engineering / General".into(),
                unread_count: 0,
                latest_line: "Release ready".into(),
                team_id: Some(team_guid.into()),
                image: None,
            },
            ChannelSummary {
                id: "19:deploys@thread.tacv2".into(),
                account_id: org,
                title: "Engineering / Deploys".into(),
                unread_count: 0,
                latest_line: "v2 shipped".into(),
                team_id: Some(team_guid.into()),
                image: None,
            },
        ],
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Channels);

    let rows = hub.channel_list_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].image.as_deref(), Some(expected.as_str()));
    assert_eq!(rows[1].image.as_deref(), Some(expected.as_str()));
}

#[test]
fn hub_serves_cached_person_avatar_on_personen_list_and_sheet() {
    use xbabel_core::AddressBookEntry;

    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let remote_url = "https://lh3.googleusercontent.com/ada-photo";
    let cached = hub
        .avatar_cache()
        .store(
            &crate::controller::avatars::url_avatar_cache_key(remote_url),
            b"\x89PNG\r\n\x1a\nada",
            "image/png",
            now,
        )
        .expect("store cached person avatar");
    let expected = cached.to_string_lossy().into_owned();

    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "google-1".into(),
            display_name: "Ada Lovelace".into(),
            emails: vec!["ada@contoso.example.com".into()],
            phones: Vec::new(),
            image: Some(remote_url.into()),
            context: ContextKind::Work,
        }]);

    let rows = hub.personen_list();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].image.as_deref(), Some(expected.as_str()));

    let search_rows = hub.personen_search_rows();
    assert_eq!(search_rows.len(), 1);
    match &search_rows[0] {
        PersonenListEntry::Person(row) => {
            assert_eq!(row.image.as_deref(), Some(expected.as_str()));
        }
        PersonenListEntry::Directory { .. } => panic!("expected Person row"),
    }

    let person_id = rows[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_000);
    let sheet = hub.person_sheet().expect("person sheet");
    assert_eq!(sheet.image.as_deref(), Some(expected.as_str()));
}

#[test]
fn hub_serves_cached_avatar_path_on_today_unread_row() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let cached = hub
        .avatar_cache()
        .store(
            &org_participant_key("grace-oid"),
            b"\x89PNG\r\n\x1a\ngrace",
            "image/png",
            now,
        )
        .expect("store cached avatar");
    let expected = cached.to_string_lossy().into_owned();

    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:grace_me@unq.gbl.spaces".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Grace Hopper".into(),
            unread_count: 2,
            latest_line: "Status update".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("grace@contoso.example.com".into()),
            direct_participant_id: Some("grace-oid".into()),
        }],
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();

    let unread = hub.today_unread_column();
    assert_eq!(unread.rows.len(), 1);
    assert_eq!(unread.rows[0].image.as_deref(), Some(expected.as_str()));
}

#[test]
fn hub_serves_cached_avatar_path_on_call_cockpit_tiles_and_chips() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let ada_cached = hub
        .avatar_cache()
        .store(
            &org_participant_key("ada-oid"),
            b"\x89PNG\r\n\x1a\nada",
            "image/png",
            now,
        )
        .expect("store ada avatar")
        .to_string_lossy()
        .into_owned();
    let linus_cached = hub
        .avatar_cache()
        .store(
            &crate::controller::avatars::person_email_avatar_cache_key("linus@example.com"),
            b"\x89PNG\r\n\x1a\nlinus",
            "image/png",
            now,
        )
        .expect("store linus avatar")
        .to_string_lossy()
        .into_owned();

    let org = AccountId("teams-org".into());
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:group@thread.v2".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Core Team".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.refresh_live_inbox();
    hub.place_call("19:group@thread.v2").expect("group call");
    hub.apply_call_event(
        org,
        CallEvent::Media(CallMediaSurface {
            tiles: vec![
                CallTile {
                    participant: Participant {
                        id: "8:orgid:ada-oid".into(),
                        display_name: "Ada".into(),
                        email: Some("ada@example.com".into()),
                    },
                },
                CallTile {
                    participant: Participant {
                        id: "linus-id".into(),
                        display_name: "Linus".into(),
                        email: Some("linus@example.com".into()),
                    },
                },
            ],
            shared_screen: None,
        }),
    );

    let stage = hub.call_stage_view_model().expect("call stage");
    assert_eq!(stage.remote_tiles.len(), 2);
    assert_eq!(
        stage.remote_tiles[0].image.as_deref(),
        Some(ada_cached.as_str())
    );
    assert_eq!(
        stage.remote_tiles[1].image.as_deref(),
        Some(linus_cached.as_str())
    );

    let mails = hub.call_cockpit_mails(1_700_000_000);
    assert_eq!(mails.participant_chips.len(), 2);
    assert_eq!(
        mails.participant_chips[0].image.as_deref(),
        Some(ada_cached.as_str())
    );
    assert_eq!(
        mails.participant_chips[1].image.as_deref(),
        Some(linus_cached.as_str())
    );
}

#[test]
fn hub_pending_avatar_queue_deduplicates_and_skips_hits_and_negative_cache() {
    use xbabel_core::AddressBookEntry;

    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    // Pre-populate one hit and one active 24h negative cache marker.
    hub.avatar_cache()
        .store(
            &org_participant_key("hit-oid"),
            b"\x89PNG\r\n\x1a\nhit",
            "image/png",
            now,
        )
        .expect("store hit");
    hub.avatar_cache()
        .mark_missing(&org_participant_key("missing-oid"), now)
        .expect("mark missing");

    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected_with_channels(
        org.clone(),
        vec![
            ConversationSummary {
                id: "19:hit@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Hit User".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: Some("hit-oid".into()),
            },
            ConversationSummary {
                id: "19:missing@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Missing User".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: Some("missing-oid".into()),
            },
            ConversationSummary {
                id: "19:fresh@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Fresh User".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: Some("8:orgid:fresh-oid".into()),
            },
        ],
        vec![
            ChannelSummary {
                id: "19:eng-general@thread.tacv2".into(),
                account_id: org.clone(),
                title: "Engineering".into(),
                unread_count: 0,
                latest_line: String::new(),
                team_id: Some("team-guid-eng".into()),
                image: None,
            },
            ChannelSummary {
                id: "19:no-team-id@thread.tacv2".into(),
                account_id: org.clone(),
                title: "Orphan Channel".into(),
                unread_count: 0,
                latest_line: String::new(),
                team_id: None,
                image: None,
            },
        ],
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();

    let google_photo = "https://lh3.googleusercontent.com/fresh-person";
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "google-1".into(),
            display_name: "Fresh Person".into(),
            emails: vec!["fresh@gmail.example.com".into()],
            phones: Vec::new(),
            image: Some(google_photo.into()),
            context: ContextKind::Personal,
        }]);

    let first = hub.take_pending_avatar_fetches(now);
    let keys: Vec<&str> = first.iter().map(|req| req.cache_key.as_str()).collect();
    assert!(keys.contains(&org_participant_key("fresh-oid").as_str()));
    assert!(keys.contains(&org_team_photo_cache_key("team-guid-eng").as_str()));
    assert!(!keys.contains(&org_team_photo_cache_key("19:eng-general@thread.tacv2").as_str()));
    assert!(!keys.contains(&org_team_photo_cache_key("19:no-team-id@thread.tacv2").as_str()));
    assert!(
        keys.contains(&crate::controller::avatars::url_avatar_cache_key(google_photo).as_str())
    );
    assert!(!keys.contains(&org_participant_key("hit-oid").as_str()));
    assert!(!keys.contains(&org_participant_key("missing-oid").as_str()));

    // Second call while still in-flight must return empty (deduplicated).
    let second = hub.take_pending_avatar_fetches(now);
    assert!(second.is_empty());
}

#[test]
fn hub_applying_avatar_fetch_result_stores_image_and_updates_view_models() {
    use xbabel_store::AvatarLookup;

    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected_with_channels(
        org.clone(),
        vec![ConversationSummary {
            id: "19:ada@unq.gbl.spaces".into(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 1,
            latest_line: "Ping".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@contoso.example.com".into()),
            direct_participant_id: Some("ada-oid".into()),
        }],
        vec![
            ChannelSummary {
                id: "19:eng-general@thread.tacv2".into(),
                account_id: org.clone(),
                title: "Engineering / General".into(),
                unread_count: 0,
                latest_line: "Deploy".into(),
                team_id: Some("team-guid-eng".into()),
                image: None,
            },
            ChannelSummary {
                id: "19:eng-ops@thread.tacv2".into(),
                account_id: org,
                title: "Engineering / Ops".into(),
                unread_count: 0,
                latest_line: "Alerts".into(),
                team_id: Some("team-guid-eng".into()),
                image: None,
            },
        ],
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();

    assert_eq!(hub.chat_list_rows()[0].image, None);
    assert_eq!(hub.channel_list_rows()[0].image, None);
    assert_eq!(hub.channel_list_rows()[1].image, None);

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 2);

    for req in &pending {
        let changed = hub.apply_avatar_fetch_result(
            req,
            Ok(Some(FetchedAvatarBytes {
                bytes: b"\x89PNG\r\n\x1a\nimg".to_vec(),
                content_type: "image/png".into(),
            })),
            now,
        );
        assert!(changed);
        assert!(matches!(
            hub.avatar_cache().lookup(&req.cache_key, now),
            AvatarLookup::Hit(_)
        ));
    }

    let chat_img = hub.chat_list_rows()[0].image.clone();
    assert!(chat_img.is_some());
    assert_eq!(hub.today_unread_column().rows[0].image, chat_img);

    let chan_rows = hub.channel_list_rows();
    let chan_img = chan_rows[0].image.clone();
    assert!(chan_img.is_some());
    assert_eq!(chan_rows[1].image, chan_img);
    assert_eq!(hub.visible_channels()[0].image, chan_img);
    assert_eq!(hub.visible_channels()[1].image, chan_img);
}

#[test]
fn hub_applying_404_avatar_fetch_result_records_negative_cache_and_skips_requeue() {
    use xbabel_store::AvatarLookup;

    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:nobody@unq.gbl.spaces".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "No Photo".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: Some("nobody-oid".into()),
        }],
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    let changed = hub.apply_avatar_fetch_result(&pending[0], Ok(None), now);
    assert!(!changed);
    assert_eq!(
        hub.avatar_cache().lookup(&pending[0].cache_key, now),
        AvatarLookup::NegativeHit
    );
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
}

#[test]
fn group_and_channel_senders_do_not_inherit_header_logo_and_resolve_per_sender() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let now = SystemTime::now();
    let team_guid = "team-guid-ops";
    let team_logo = hub
        .avatar_cache()
        .store(
            &org_team_photo_cache_key(team_guid),
            b"\x89PNG\r\n\x1a\nlogo",
            "image/png",
            now,
        )
        .expect("store team logo")
        .to_string_lossy()
        .into_owned();
    let ada_avatar = hub
        .avatar_cache()
        .store(
            &org_participant_key("ada-oid"),
            b"\x89PNG\r\n\x1a\nada",
            "image/png",
            now,
        )
        .expect("store ada avatar")
        .to_string_lossy()
        .into_owned();

    let org = AccountId("teams-org".into());
    let chan_id = "19:ops-general@thread.tacv2".to_string();
    let group_id = "19:core-group@thread.v2".to_string();
    let provider = TeamsOrgLibraryChat::connected_with_channels(
        org.clone(),
        vec![ConversationSummary {
            id: group_id.clone(),
            account_id: org.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Group,
            title: "Core Group".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        vec![ChannelSummary {
            id: chan_id.clone(),
            account_id: org,
            title: "Ops / General".into(),
            unread_count: 0,
            latest_line: "deploy".into(),
            team_id: Some(team_guid.into()),
            image: None,
        }],
    )
    .with_conversation_messages(
        chan_id.clone(),
        vec![
            ChatLine::plain("m1", "No avatar sender")
                .with_sender(Some("8:orgid:unknown-oid"), Some("Unknown Colleague")),
            ChatLine::plain("m2", "Ada here")
                .with_sender(Some("8:orgid:ada-oid"), Some("Ada Lovelace")),
            ChatLine::plain("m3", "Own reply").with_from_self(true),
        ],
        1_700_000_000,
    )
    .with_conversation_messages(
        group_id.clone(),
        vec![
            ChatLine::plain("g1", "Unresolved group sender")
                .with_sender(Some("8:orgid:nobody-oid"), Some("Nobody")),
            ChatLine::plain("g2", "Ada in group")
                .with_sender(Some("8:orgid:ada-oid"), Some("Ada Lovelace")),
        ],
        1_700_000_010,
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();

    hub.set_section(HubSection::Channels);
    hub.open_channel(&chan_id).expect("open channel");
    hub.settle_open_history();
    let chan_stream = hub.prepared_stream().expect("channel stream");
    assert_eq!(
        chan_stream.header_image.as_deref(),
        Some(team_logo.as_str())
    );
    assert_eq!(chan_stream.messages.len(), 3);
    assert_eq!(chan_stream.messages[0].sender_image, None);
    assert_eq!(chan_stream.messages[0].author_label, "Unknown Colleague");
    assert_eq!(
        chan_stream.messages[1].sender_image.as_deref(),
        Some(ada_avatar.as_str())
    );
    assert_eq!(chan_stream.messages[1].author_label, "Ada Lovelace");
    assert_eq!(chan_stream.messages[2].sender_image, None);

    hub.set_section(HubSection::Groups);
    hub.open_conversation(&group_id).expect("open group");
    hub.settle_open_history();
    let group_stream = hub.prepared_stream().expect("group stream");
    assert_eq!(group_stream.messages.len(), 2);
    assert_eq!(group_stream.messages[0].sender_image, None);
    assert_eq!(
        group_stream.messages[1].sender_image.as_deref(),
        Some(ada_avatar.as_str())
    );
}

#[test]
fn hub_failed_avatar_fetch_backs_off_for_five_minutes_before_requeue() {
    use std::time::Duration;

    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let t0 = SystemTime::now();
    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:flaky@unq.gbl.spaces".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Flaky User".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: Some("flaky-oid".into()),
        }],
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();

    let first = hub.take_pending_avatar_fetches(t0);
    assert_eq!(first.len(), 1);
    let changed = hub.apply_avatar_fetch_result(&first[0], Err("HTTP 503".into()), t0);
    assert!(!changed);

    // Next 1-second tick must NOT re-queue the failing key.
    assert!(
        hub.take_pending_avatar_fetches(t0 + Duration::from_secs(1))
            .is_empty()
    );
    // Still backed off just before 5 minutes.
    assert!(
        hub.take_pending_avatar_fetches(t0 + Duration::from_secs(299))
            .is_empty()
    );
    // Once 5-minute cooldown has elapsed, the key is eligible again.
    let retried = hub.take_pending_avatar_fetches(t0 + Duration::from_secs(300));
    assert_eq!(retried.len(), 1);
    assert_eq!(retried[0].cache_key, first[0].cache_key);
}

#[test]
fn hub_manual_refresh_clears_negative_avatar_cache_and_retry_backoff() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let t0 = SystemTime::now();
    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:refresh@unq.gbl.spaces".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Refresh User".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: Some("refresh-oid".into()),
        }],
    );
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();

    let first = hub.take_pending_avatar_fetches(t0);
    assert_eq!(first.len(), 1);
    hub.apply_avatar_fetch_result(&first[0], Ok(None), t0);
    assert!(hub.take_pending_avatar_fetches(t0).is_empty());

    // Explicit manual refresh clears .missing markers so contacts are retried immediately.
    hub.retry_missing_avatars();
    hub.refresh_live_inbox_at(10);
    let retried = hub.take_pending_avatar_fetches(t0);
    assert_eq!(retried.len(), 1);
    assert_eq!(retried[0].cache_key, first[0].cache_key);
}

#[test]
fn hub_waits_for_connected_teams_org_provider_before_queuing_org_avatars() {
    let (mut hub, _dir) = test_hub_with_avatar_cache();
    let t0 = SystemTime::now();
    let org = AccountId("teams-org".into());

    // Pre-populate SQLite-cached conversation & channel before TeamsOrg provider is attached.
    hub.cached_conversations.push(ConversationSummary {
        id: "19:boot@unq.gbl.spaces".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Boot Contact".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: Some("boot-oid".into()),
    });
    hub.cached_channels.push(ChannelSummary {
        id: "19:boot-chan@thread.tacv2".into(),
        account_id: org.clone(),
        title: "Engineering · General".into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: Some("boot-team-guid".into()),
        image: None,
    });

    assert!(
        hub.take_pending_avatar_fetches(t0).is_empty(),
        "must not queue TeamsOrg avatars before TeamsOrg ChatProvider is Connected"
    );

    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(org, Vec::new()));
    let pending = hub.take_pending_avatar_fetches(t0);
    assert_eq!(pending.len(), 2);
}
