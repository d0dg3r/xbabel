use super::*;

#[test]
fn typed_query_places_a_channel_after_the_conversation_and_before_the_command() {
    use xbabel_core::{ChannelSummary, ConversationKind};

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
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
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
            "Kalender jetzt syncen"
        ]
    );
}

#[test]
fn typed_query_keeps_at_most_eight_channels() {
    use xbabel_core::ChannelSummary;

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
    for index in 1..=9 {
        store
            .upsert_channel(&ChannelSummary {
                id: format!("19:ch-{index}@thread.tacv2"),
                account_id: AccountId("work-teams".into()),
                title: format!("Note sync {index}"),
                unread_count: 0,
                latest_line: String::new(),
                team_id: None,
                image: None,
            })
            .expect("channel");
    }
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("sync").expect("palette");
    let titles: Vec<&str> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Channel { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        titles,
        [
            "Note sync 1",
            "Note sync 2",
            "Note sync 3",
            "Note sync 4",
            "Note sync 5",
            "Note sync 6",
            "Note sync 7",
            "Note sync 8",
        ]
    );
}

#[test]
fn typed_query_ranks_a_channel_equal_then_prefix_then_contains() {
    use xbabel_core::ChannelSummary;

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
    for (id, title) in [
        ("19:contains@thread.tacv2", "Aaa sync notes"),
        ("19:equal@thread.tacv2", "Sync"),
        ("19:prefix@thread.tacv2", "Sync extra"),
    ] {
        store
            .upsert_channel(&ChannelSummary {
                id: id.into(),
                account_id: AccountId("work-teams".into()),
                title: title.into(),
                unread_count: 0,
                latest_line: String::new(),
                team_id: None,
                image: None,
            })
            .expect("channel");
    }
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("sync").expect("palette");
    let titles: Vec<&str> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Channel { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(titles, ["Sync", "Sync extra", "Aaa sync notes"]);
}

#[test]
fn typed_query_matches_a_channel_title_when_every_word_occurs() {
    use xbabel_core::ChannelSummary;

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
        .upsert_channel(&ChannelSummary {
            id: "19:eng@thread.tacv2".into(),
            account_id: AccountId("work-teams".into()),
            title: "Eng Ops".into(),
            unread_count: 0,
            latest_line: String::new(),
            team_id: None,
            image: None,
        })
        .expect("channel");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("Ops Eng").expect("palette");
    let titles: Vec<&str> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Channel { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(titles, ["Eng Ops"]);
}

#[test]
fn typed_query_labels_a_channel_with_the_hub_and_kanal_badge() {
    use xbabel_core::ChannelSummary;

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
        .upsert_channel(&ChannelSummary {
            id: "19:ops@thread.tacv2".into(),
            account_id: AccountId("work-teams".into()),
            title: "Sync Ops".into(),
            unread_count: 4,
            latest_line: "deploy notes".into(),
            team_id: None,
            image: None,
        })
        .expect("channel");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let hits = hub.search_palette("ops").expect("palette");
    let row = hits.iter().find_map(|item| match item {
        PaletteItem::Channel {
            title,
            subtitle,
            badge,
            ..
        } if title == "Sync Ops" => Some((subtitle.as_str(), *badge)),
        _ => None,
    });
    assert_eq!(row, Some(("Arbeit", "Kanal")));
}

#[test]
fn english_palette_labels_a_channel_channel() {
    use xbabel_core::ChannelSummary;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work-teams".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_channel(&ChannelSummary {
            id: "19:ops@thread.tacv2".into(),
            account_id: AccountId("work-teams".into()),
            title: "Sync Ops".into(),
            unread_count: 0,
            latest_line: String::new(),
            team_id: None,
            image: None,
        })
        .expect("channel");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let hits = hub.search_palette("ops").expect("palette");
    let badge = hits.iter().find_map(|item| match item {
        PaletteItem::Channel { title, badge, .. } if title == "Sync Ops" => Some(*badge),
        _ => None,
    });
    assert_eq!(badge, Some("Channel"));
}

#[test]
fn choosing_a_visible_channel_opens_it_on_channels_and_marks_it_read() {
    use xbabel_core::{ChannelSummary, ChatLine};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let channel_id = "19:channel-general@thread.tacv2";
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
        TeamsOrgLibraryChat::connected_with_channels(
            org,
            Vec::new(),
            vec![ChannelSummary {
                id: channel_id.into(),
                account_id: AccountId("teams-org".into()),
                title: "General".into(),
                unread_count: 2,
                latest_line: "notes".into(),
                team_id: None,
                image: None,
            }],
        )
        .with_conversation_messages(
            channel_id,
            vec![ChatLine::plain("8000", "notes")],
            8000,
        ),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Channels);
    hub.set_chat_filter_query("zzz");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("general")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Channel { title, .. } if title == "General"))
        .expect("channel");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    hub.settle_open_history();
    let unread = hub
        .cached_channels
        .iter()
        .find(|channel| channel.id == channel_id)
        .expect("cached")
        .unread_count;
    assert_eq!(
        (
            hub.section(),
            hub.selected_conversation_id(),
            unread,
            hub.conversation_stream().filter_of(HubSection::Channels),
        ),
        (HubSection::Channels, Some(channel_id), 0, "")
    );
}

fn channel_titles(hits: &[PaletteItem]) -> Vec<&str> {
    hits.iter()
        .filter_map(|item| match item {
            PaletteItem::Channel { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect()
}

fn stored_channel(
    id: &str,
    account: &str,
    title: &str,
    latest: &str,
) -> xbabel_core::ChannelSummary {
    xbabel_core::ChannelSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        title: title.into(),
        unread_count: 1,
        latest_line: latest.into(),
        team_id: None,
        image: None,
    }
}

fn hub_with_channels(channels: Vec<xbabel_core::ChannelSummary>) -> HubController {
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
    for channel in &channels {
        store.upsert_channel(channel).expect("channel");
    }
    HubController::boot(config, Box::new(store)).expect("boot")
}

fn ready_general_channel() -> HubController {
    use xbabel_core::ChatLine;
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let org = AccountId("teams-org".into());
    let channel_id = "19:channel-general@thread.tacv2";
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
        TeamsOrgLibraryChat::connected_with_channels(
            org,
            Vec::new(),
            vec![stored_channel(channel_id, "teams-org", "General", "notes")],
        )
        .with_conversation_messages(
            channel_id,
            vec![ChatLine::plain("8000", "notes")],
            8000,
        ),
    );
    hub.refresh_live_inbox();
    hub
}

#[test]
fn typed_query_hides_a_channel_outside_the_context() {
    let mut hub = hub_with_channels(vec![stored_channel(
        "19:ops@thread.tacv2",
        "work-teams",
        "Ops",
        "notes",
    )]);
    hub.set_context_filter(ContextFilter::Personal);
    let hits = hub.search_palette("ops").expect("palette");
    assert!(channel_titles(&hits).is_empty());
}

#[test]
fn typed_query_ignores_the_channels_text_filter() {
    let mut hub = hub_with_channels(vec![stored_channel(
        "19:ops@thread.tacv2",
        "work-teams",
        "Ops",
        "notes",
    )]);
    hub.set_section(HubSection::Channels);
    hub.set_chat_filter_query("zzz");
    let hits = hub.search_palette("ops").expect("palette");
    assert_eq!(channel_titles(&hits), ["Ops"]);
}

#[test]
fn typed_query_does_not_match_a_channel_latest_line() {
    let hub = hub_with_channels(vec![stored_channel(
        "19:general@thread.tacv2",
        "work-teams",
        "General",
        "deploy notes",
    )]);
    let by_latest = hub.search_palette("deploy").expect("palette");
    assert!(channel_titles(&by_latest).is_empty());
    let by_title = hub.search_palette("general").expect("palette");
    assert_eq!(channel_titles(&by_title), ["General"]);
}

#[test]
fn typed_query_keeps_punctuation_on_the_channel_word() {
    let hub = hub_with_channels(vec![stored_channel(
        "19:ops@thread.tacv2",
        "work-teams",
        "Ops",
        "notes",
    )]);
    let hits = hub.search_palette("ops,").expect("palette");
    assert!(channel_titles(&hits).is_empty());
}

#[test]
fn typed_query_does_not_fold_channel_umlauts() {
    let hub = hub_with_channels(vec![stored_channel(
        "19:mueller@thread.tacv2",
        "work-teams",
        "Müller",
        "notes",
    )]);
    let hits = hub.search_palette("Muller").expect("palette");
    assert!(channel_titles(&hits).is_empty());
}

#[test]
fn typed_query_orders_equal_channel_ranks_by_title() {
    let hub = hub_with_channels(vec![
        stored_channel("19:bravo@thread.tacv2", "work-teams", "Bravo sync", ""),
        stored_channel("19:alpha@thread.tacv2", "work-teams", "Alpha sync", ""),
    ]);
    let hits = hub.search_palette("sync").expect("palette");
    assert_eq!(channel_titles(&hits), ["Alpha sync", "Bravo sync"]);
}

#[test]
fn typed_query_skips_slack_matrix_and_talk_spaces() {
    use xbabel_core::{ConversationKind, ConversationSummary};

    let mut hub = hub_with_channels(vec![stored_channel(
        "19:ops@thread.tacv2",
        "work-teams",
        "Ops",
        "notes",
    )]);
    for (id, title) in [
        ("slack-ops", "Slack Ops"),
        ("matrix-ops", "Matrix Ops"),
        ("talk-ops", "Talk Ops"),
    ] {
        hub.cached_conversations.push(ConversationSummary {
            id: id.into(),
            account_id: AccountId(id.into()),
            context: ContextKind::Work,
            kind: ConversationKind::Channel,
            title: title.into(),
            unread_count: 0,
            latest_line: "notes".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        });
    }
    let hits = hub.search_palette("ops").expect("palette");
    assert_eq!(channel_titles(&hits), ["Ops"]);
}

#[test]
fn typed_query_uses_the_channel_cache_not_the_provider_list() {
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut hub = hub_with_channels(vec![stored_channel(
        "19:ada@thread.tacv2",
        "work-teams",
        "Ada Channel",
        "notes",
    )]);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected_with_channels(
        AccountId("work-teams".into()),
        Vec::new(),
        vec![stored_channel(
            "19:zed@thread.tacv2",
            "work-teams",
            "Zed from provider",
            "notes",
        )],
    ));
    let cached = hub.search_palette("ada").expect("palette");
    assert_eq!(channel_titles(&cached), ["Ada Channel"]);
    let listed = hub.search_palette("zed").expect("palette");
    assert!(channel_titles(&listed).is_empty());
}

#[test]
fn whitespace_query_lists_commands_without_channels() {
    let hub = hub_with_channels(vec![stored_channel(
        "19:ops@thread.tacv2",
        "work-teams",
        "Ops",
        "notes",
    )]);
    let hits = hub.search_palette("   ").expect("palette");
    assert!(
        hits.iter()
            .any(|item| matches!(item, PaletteItem::Command { .. }))
    );
    assert!(channel_titles(&hits).is_empty());
}

#[test]
fn choosing_a_channel_keeps_chats_groups_and_personen_filters() {
    use super::super::chats::ChatTriageTab;

    let mut hub = ready_general_channel();
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    hub.set_section(HubSection::Groups);
    hub.set_chat_filter_query("dinner");
    hub.set_chat_triage_tab(ChatTriageTab::Mentions);
    hub.set_personen_search_text("Bea");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("general")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Channel { .. }))
        .expect("channel");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    assert_eq!(
        (
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Chats),
            hub.chat_triage_tab,
            hub.conversation_stream().filter_of(HubSection::Groups),
            hub.groups_triage_tab,
            hub.people_search().personen_text(),
        ),
        (
            HubSection::Channels,
            "ada",
            ChatTriageTab::Unread,
            "dinner",
            ChatTriageTab::Mentions,
            "Bea",
        )
    );
}

#[test]
fn choosing_a_channel_leaves_the_active_call() {
    use super::super::chats::CallBanner;
    use xbabel_core::CallState;

    let mut hub = ready_general_channel();
    hub.call.call_banner = Some(CallBanner {
        account_id: AccountId("teams-org".into()),
        state: CallState::Connected,
    });
    let item = hub
        .search_palette("general")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Channel { .. }))
        .expect("channel");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn choosing_a_channel_outside_the_context_keeps_the_section_and_filters() {
    let mut hub = ready_general_channel();
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("general")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Channel { .. }))
        .expect("channel");
    hub.set_context_filter(ContextFilter::Personal);
    let err = hub
        .execute_palette_item(&item, 1_700_000_000)
        .expect_err("no longer eligible");
    assert_eq!(
        (
            err.to_string(),
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Chats),
        ),
        (
            "Der Eintrag ist in diesem Kontext nicht mehr sichtbar.".to_string(),
            HubSection::Calendar,
            "ada",
        )
    );
}

#[test]
fn opening_a_channel_without_a_teams_session_keeps_the_section() {
    let mut hub = hub_with_channels(vec![stored_channel(
        "19:general@thread.tacv2",
        "work-teams",
        "General",
        "notes",
    )]);
    hub.set_section(HubSection::Channels);
    hub.set_chat_filter_query("keep");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("general")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Channel { .. }))
        .expect("channel");
    let err = hub
        .execute_palette_item(&item, 1_700_000_000)
        .expect_err("session");
    assert_eq!(
        (
            err.to_string(),
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Channels),
        ),
        (
            "Session ist nicht im Teams-Client".to_string(),
            HubSection::Calendar,
            "keep",
        )
    );
}

#[test]
fn opening_a_channel_without_a_chat_provider_keeps_the_section() {
    let account = AccountId("work-teams".into());
    let mut hub = hub_with_channels(vec![stored_channel(
        "19:general@thread.tacv2",
        "work-teams",
        "General",
        "notes",
    )]);
    hub.mark_session_teams_client(&account);
    hub.set_section(HubSection::Channels);
    hub.set_chat_filter_query("keep");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("general")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Channel { .. }))
        .expect("channel");
    let err = hub
        .execute_palette_item(&item, 1_700_000_000)
        .expect_err("provider");
    assert_eq!(
        (
            err.to_string(),
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Channels),
        ),
        (
            "Kein Chat-Provider für dieses Konto".to_string(),
            HubSection::Calendar,
            "keep",
        )
    );
}
