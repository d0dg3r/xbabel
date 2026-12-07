//! Chats and Groups follow the Teams web window: 183 days without activity, counted from the
//! newest activity in the **Hub**, leave the list (ADR-0033).

use super::*;

/// Far from the wall clock on purpose: the window counts from the newest activity, not from now.
const NEWEST: i64 = 1_000_000_000; // 2001-09-09
const DAY: i64 = 86_400;

fn org_hub_with(provider: TeamsOrgLibraryChat) -> HubController {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org,
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();
    hub
}

fn last_active(provider: TeamsOrgLibraryChat, id: &str, days_ago: i64) -> TeamsOrgLibraryChat {
    provider.with_conversation_messages(id, Vec::new(), (NEWEST - days_ago * DAY) * 1000)
}

#[test]
fn a_direct_without_activity_for_183_days_leaves_the_chats_list() {
    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![
            direct_summary(&org, "19:newest", ContextKind::Work, 0),
            direct_summary(&org, "19:stale", ContextKind::Work, 0),
            direct_summary(&org, "19:recent", ContextKind::Work, 0),
        ],
    );
    let provider = last_active(provider, "19:newest", 0);
    let provider = last_active(provider, "19:stale", 184);
    let provider = last_active(provider, "19:recent", 182);
    let hub = org_hub_with(provider);

    let ids: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(ids, ["19:newest", "19:recent"]);
}

#[test]
fn a_group_and_a_meeting_chat_without_activity_for_183_days_leave_the_groups_list() {
    let org = AccountId("teams-org".into());
    let summary = |id: &str, kind: ConversationKind| ConversationSummary {
        kind,
        ..direct_summary(&org, id, ContextKind::Work, 0)
    };
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![
            direct_summary(&org, "19:newest", ContextKind::Work, 0),
            summary("19:old-group", ConversationKind::Group),
            summary("19:old-meeting", ConversationKind::MeetingChat),
            summary("19:recent-meeting", ConversationKind::MeetingChat),
        ],
    );
    let provider = last_active(provider, "19:newest", 0);
    let provider = last_active(provider, "19:old-group", 184);
    let provider = last_active(provider, "19:old-meeting", 184);
    let provider = last_active(provider, "19:recent-meeting", 182);
    let hub = org_hub_with(provider);

    let ids: Vec<_> = hub
        .group_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(ids, ["19:recent-meeting"]);
}

#[test]
fn a_pinned_direct_stays_listed_however_old() {
    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![
            direct_summary(&org, "19:newest", ContextKind::Work, 0),
            direct_summary(&org, "19:pinned", ContextKind::Work, 0),
        ],
    )
    .with_list_flags(vec![("19:pinned".into(), true, false, false)]);
    let provider = last_active(provider, "19:newest", 0);
    let provider = last_active(provider, "19:pinned", 184);
    let hub = org_hub_with(provider);

    let ids: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(ids, ["19:pinned", "19:newest"]);
}

#[test]
fn a_direct_without_a_known_activity_time_stays_listed() {
    let org = AccountId("teams-org".into());
    let provider = TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![direct_summary(&org, "19:cold", ContextKind::Work, 0)],
    );
    let hub = org_hub_with(provider);

    let ids: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert_eq!(ids, ["19:cold"]);
}
