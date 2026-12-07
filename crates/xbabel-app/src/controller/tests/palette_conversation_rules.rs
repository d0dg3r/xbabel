use super::*;
use xbabel_core::{CallState, ConversationKind, ConversationSummary};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

fn work_config(id: &str, name: &str) -> AccountConfig {
    AccountConfig {
        id: AccountId(id.into()),
        display_name: name.into(),
        provider: ProviderKind::TeamsOrg,
        context: ContextKind::Work,
    }
}

fn direct(id: &str, account: &str, title: &str, email: Option<&str>) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: "latest line".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: email.map(str::to_string),
        direct_participant_id: None,
    }
}

fn hub_with(accounts: Vec<AccountConfig>, chats: Vec<ConversationSummary>) -> HubController {
    let config = HubConfig {
        accounts,
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    for chat in &chats {
        store.upsert_conversation(chat).expect("conversation");
    }
    HubController::boot(config, Box::new(store)).expect("boot")
}

fn conversation_titles(hits: &[PaletteItem]) -> Vec<&str> {
    hits.iter()
        .filter_map(|item| match item {
            PaletteItem::Conversation { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect()
}

fn ready_org_chat(kind: ConversationKind, id: &str, title: &str) -> HubController {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![work_config("teams-org", "Arbeit")],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let mut row = direct(id, "teams-org", title, None);
    row.kind = kind;
    row.account_id = org.clone();
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, vec![row]).with_conversation_messages(
            id,
            Vec::new(),
            1_700_000_000_000,
        ),
    );
    hub.refresh_live_inbox();
    hub
}

#[test]
fn opening_without_a_teams_session_keeps_the_section() {
    let mut hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-ada", "work-teams", "Ada Lovelace", None)],
    );
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("ada");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Conversation { .. }))
        .expect("direct");
    let err = hub
        .execute_palette_item(&item, 1_700_000_000)
        .expect_err("session");
    assert_eq!(
        (
            err.to_string(),
            hub.section(),
            hub.conversation_stream().filter_of(HubSection::Chats),
        ),
        (
            "Session ist nicht im Teams-Client".to_string(),
            HubSection::Calendar,
            "ada",
        )
    );
}

#[test]
fn opening_without_a_chat_provider_keeps_the_section() {
    let account = AccountId("work-teams".into());
    let mut hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-ada", "work-teams", "Ada Lovelace", None)],
    );
    hub.mark_session_teams_client(&account);
    hub.set_section(HubSection::Calendar);
    hub.set_chat_filter_query("keep");
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Conversation { .. }))
        .expect("direct");
    let err = hub
        .execute_palette_item(&item, 1_700_000_000)
        .expect_err("provider");
    assert_eq!(
        (err.to_string(), hub.section(), hub.chat_filter_query()),
        (
            "Kein Chat-Provider für dieses Konto".to_string(),
            HubSection::Calendar,
            "keep",
        )
    );
}

#[test]
fn opening_a_conversation_clears_the_today_selection() {
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-plan".into(),
            title: "Plan".into(),
            start_epoch_secs: 4_000_000_000,
            end_epoch_secs: 4_000_003_600,
            source_accounts: vec![AccountId("teams-org".into())],
            ..UnifiedEvent::default()
        })
        .expect("event");
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![work_config("teams-org", "Arbeit")],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let id = "19:ada_me@unq.gbl.spaces";
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, vec![direct(id, "teams-org", "Ada Lovelace", None)])
            .with_conversation_messages(id, Vec::new(), 1_700_000_000_000),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Today);
    hub.select_event("ev-plan");
    assert!(hub.selected_event().is_some());
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Conversation { .. }))
        .expect("direct");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    assert!(hub.selected_event().is_none());
}

#[test]
fn opening_a_conversation_leaves_the_active_call() {
    let mut hub = ready_org_chat(
        ConversationKind::Direct,
        "19:ada_me@unq.gbl.spaces",
        "Ada Lovelace",
    );
    hub.call.call_banner = Some(super::super::chats::CallBanner {
        account_id: AccountId("teams-org".into()),
        state: CallState::Connected,
    });
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Conversation { .. }))
        .expect("direct");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn english_palette_says_the_entry_is_no_longer_visible() {
    let mut hub = ready_org_chat(
        ConversationKind::Direct,
        "19:ada_me@unq.gbl.spaces",
        "Ada Lovelace",
    );
    hub.resolve_interface_language("en");
    let item = hub
        .search_palette("ada")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Conversation { .. }))
        .expect("direct");
    hub.set_context_filter(ContextFilter::Personal);
    let err = hub
        .execute_palette_item(&item, 1_700_000_000)
        .expect_err("hidden by context");
    assert_eq!(
        err.to_string(),
        "That entry is no longer visible in this context."
    );
}

#[test]
fn typed_query_keeps_punctuation_on_the_word() {
    let hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-anna", "work-teams", "Anna Meier", None)],
    );
    let hits = hub.search_palette("anna,").expect("palette");
    assert!(conversation_titles(&hits).is_empty());
}

#[test]
fn typed_query_does_not_fold_umlauts() {
    let hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-mueller", "work-teams", "Müller", None)],
    );
    let hits = hub.search_palette("Muller").expect("palette");
    assert!(conversation_titles(&hits).is_empty());
}

#[test]
fn typed_query_includes_a_muted_conversation() {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![work_config("teams-org", "Arbeit")],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let id = "19:ada_me@unq.gbl.spaces";
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org, vec![direct(id, "teams-org", "Ada Lovelace", None)])
            .with_list_flags(vec![(id.into(), false, true, false)]),
    );
    hub.refresh_live_inbox();
    let hits = hub.search_palette("ada").expect("palette");
    assert_eq!(conversation_titles(&hits), ["Ada Lovelace"]);
}

#[test]
fn typed_query_ignores_triage_and_the_section_filter() {
    use super::super::chats::ChatTriageTab;

    let mut hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-ada", "work-teams", "Ada Lovelace", None)],
    );
    hub.set_section(HubSection::Chats);
    hub.set_chat_triage_tab(ChatTriageTab::Unread);
    hub.set_chat_filter_query("zzz");
    let hits = hub.search_palette("ada").expect("palette");
    assert_eq!(conversation_titles(&hits), ["Ada Lovelace"]);
}

#[test]
fn typed_query_lists_the_same_title_on_two_accounts() {
    let personal = AccountConfig {
        id: AccountId("personal-teams".into()),
        display_name: "Privat".into(),
        provider: ProviderKind::TeamsPersonal,
        context: ContextKind::Personal,
    };
    let hub = hub_with(
        vec![work_config("work-teams", "Arbeit"), personal],
        vec![direct("chat-work", "work-teams", "Ada Lovelace", None), {
            let mut row = direct("chat-personal", "personal-teams", "Ada Lovelace", None);
            row.context = ContextKind::Personal;
            row
        }],
    );
    let hits = hub.search_palette("ada").expect("palette");
    let mut accounts: Vec<&str> = hits
        .iter()
        .filter_map(|item| match item {
            PaletteItem::Conversation {
                title, account_id, ..
            } if title == "Ada Lovelace" => Some(account_id.0.as_str()),
            _ => None,
        })
        .collect();
    accounts.sort_unstable();
    assert_eq!(accounts, ["personal-teams", "work-teams"]);
}

#[test]
fn typed_query_skips_a_channel() {
    let mut hub = hub_with(vec![work_config("work-teams", "Arbeit")], Vec::new());
    let mut channel = direct("channel-1", "work-teams", "Release channel", None);
    channel.kind = ConversationKind::Channel;
    hub.cached_conversations.push(channel);
    let hits = hub.search_palette("release").expect("palette");
    assert!(conversation_titles(&hits).is_empty());
}

#[test]
fn whitespace_query_lists_commands_without_conversations() {
    let hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-ada", "work-teams", "Ada Lovelace", None)],
    );
    let hits = hub.search_palette("   ").expect("palette");
    assert!(
        hits.iter()
            .any(|item| matches!(item, PaletteItem::Command { .. }))
    );
    assert!(conversation_titles(&hits).is_empty());
}

#[test]
fn typed_query_uses_the_cache_not_the_provider_list() {
    let org = AccountId("work-teams".into());
    let mut hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-ada", "work-teams", "Ada Lovelace", None)],
    );
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        org,
        vec![direct(
            "19:zed@unq.gbl.spaces",
            "work-teams",
            "Zed from provider",
            None,
        )],
    ));
    let cached = hub.search_palette("ada").expect("palette");
    assert_eq!(conversation_titles(&cached), ["Ada Lovelace"]);
    let listed = hub.search_palette("zed").expect("palette");
    assert!(conversation_titles(&listed).is_empty());
}

#[test]
fn typed_query_labels_a_direct_without_email_with_the_hub() {
    let hub = hub_with(
        vec![work_config("work-teams", "Arbeit")],
        vec![direct("chat-ada", "work-teams", "Ada Lovelace", None)],
    );
    let hits = hub.search_palette("ada").expect("palette");
    let row = hits.iter().find_map(|item| match item {
        PaletteItem::Conversation {
            subtitle, badge, ..
        } => Some((subtitle.as_str(), *badge)),
        _ => None,
    });
    assert_eq!(row, Some(("Arbeit", "Chat")));
}

#[test]
fn typed_query_breaks_equal_rank_with_the_pinned_chat() {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![work_config("teams-org", "Arbeit")],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let pinned = "19:notes@unq.gbl.spaces";
    let other = "19:alpha@unq.gbl.spaces";
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org,
            vec![
                direct(other, "teams-org", "Alpha sync", None),
                direct(pinned, "teams-org", "Notes sync", None),
            ],
        )
        .with_list_flags(vec![(pinned.into(), true, false, false)]),
    );
    hub.refresh_live_inbox();
    let hits = hub.search_palette("sync").expect("palette");
    assert_eq!(conversation_titles(&hits), ["Notes sync", "Alpha sync"]);
}

#[test]
fn choosing_a_meeting_chat_opens_groups() {
    let id = "19:sprint@unq.gbl.spaces";
    let mut hub = ready_org_chat(ConversationKind::MeetingChat, id, "Sprint meeting");
    hub.set_section(HubSection::Calendar);
    let item = hub
        .search_palette("sprint")
        .expect("palette")
        .into_iter()
        .find(|item| matches!(item, PaletteItem::Conversation { .. }))
        .expect("meeting chat");
    hub.execute_palette_item(&item, 1_700_000_000)
        .expect("open");
    assert_eq!(
        (hub.section(), hub.selected_conversation_id()),
        (HubSection::Groups, Some(id))
    );
}
