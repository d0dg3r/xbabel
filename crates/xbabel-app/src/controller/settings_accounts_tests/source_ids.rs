use super::*;
use xbabel_calendar::caldav::DiscoveredCalendar;
use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

fn calendar_source(id: &str, account: &str) -> CalendarSourceConfig {
    CalendarSourceConfig {
        id: id.into(),
        account_id: AccountId(account.into()),
        kind: CalendarSourceKind::CalDav,
        context: ContextKind::Personal,
        name: "Privat".into(),
        color_hex: "#475569".into(),
        enabled: true,
        writable: true,
        url: "https://dav.example.com/privat/".into(),
        username: None,
    }
}

/// Source 1 was removed with its **Account**, so `len() + 1` hands out the number 3 again.
fn hub_after_one_source_was_removed(taken: &str) -> HubController {
    let config = HubConfig {
        calendar_sources: vec![
            calendar_source("src-caldav-2", "caldav-2"),
            calendar_source(taken, "removed-neighbour"),
        ],
        ..HubConfig::default()
    };
    HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot")
}

fn calendar_source_ids(hub: &HubController) -> Vec<String> {
    hub.config()
        .calendar_sources
        .iter()
        .map(|source| source.id.clone())
        .collect()
}

fn assert_ids_unique(ids: &[String]) {
    let mut sorted = ids.to_vec();
    sorted.sort();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        ids.len(),
        "duplicate CalendarSource id in {ids:?}"
    );
}

#[test]
fn a_teams_account_added_after_a_removal_gets_a_calendar_source_id_nobody_holds() {
    let mut hub = hub_after_one_source_was_removed("src-teams-3");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    assert_ids_unique(&calendar_source_ids(&hub));
}

#[test]
fn caldav_calendars_added_after_a_removal_get_calendar_source_ids_nobody_holds() {
    let mut hub = hub_after_one_source_was_removed("src-caldav-3");
    hub.add_caldav_sources(
        "iCloud",
        "owner@example.com",
        "app-password",
        ContextKind::Personal,
        vec![DiscoveredCalendar {
            name: "Arbeit".into(),
            url: "https://dav.example.com/arbeit/".into(),
            color_hex: "#22C55E".into(),
            writable: true,
        }],
    )
    .expect("caldav account");
    assert_ids_unique(&calendar_source_ids(&hub));
}

#[test]
fn google_calendars_added_after_a_removal_get_calendar_source_ids_nobody_holds() {
    let mut hub = hub_after_one_source_was_removed("src-google-3");
    hub.add_google_calendar_sources(
        "Google".into(),
        Some("owner@example.com".into()),
        ContextKind::Personal,
        &GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: None,
            refresh_token: "1//refresh".into(),
            token_endpoint: None,
            granted_at_epoch_secs: None,
            scopes: Vec::new(),
        },
        "https://www.googleapis.com/calendar/v3",
        vec![GoogleCalendarInfo {
            id: "primary".into(),
            summary: "Privat".into(),
            primary: true,
            writable: true,
            background_color: None,
        }],
    )
    .expect("google account");
    assert_ids_unique(&calendar_source_ids(&hub));
}

#[test]
fn an_ics_feed_added_after_a_removal_gets_a_calendar_source_id_nobody_holds() {
    let mut hub = hub_after_one_source_was_removed("src-ics-3");
    hub.add_ics_source(
        "Feiertage",
        "https://feiertage.example.com/zh.ics",
        ContextKind::Personal,
        "#475569",
    )
    .expect("ics feed");
    assert_ids_unique(&calendar_source_ids(&hub));
}

fn teams_calendar(account: &str, context: ContextKind) -> CalendarSourceConfig {
    CalendarSourceConfig {
        id: "src-teams-14".into(),
        account_id: AccountId(account.into()),
        kind: CalendarSourceKind::OutlookTeams,
        context,
        name: format!("{account} Kalender"),
        color_hex: "#60A5FA".into(),
        enabled: true,
        writable: true,
        url: "https://graph.microsoft.com/v1.0/me/calendars/primary".into(),
        username: None,
    }
}

/// The owner's config of 2026-12-11: both Teams **Account**s carried `src-teams-14`, and
/// Accept on an Org event went to the Personal **Account**.
#[test]
fn an_rsvp_on_an_org_event_from_a_repaired_config_goes_to_the_org_calendar_source() {
    use xbabel_core::{RsvpStatus, UnifiedEvent};

    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let shared_id = HubConfig {
        calendar_sources: vec![
            teams_calendar("teams:personal:4", ContextKind::Personal),
            teams_calendar("teams:org:4", ContextKind::Work),
        ],
        ..HubConfig::default()
    };
    xbabel_store::save_config(&path, &shared_id).expect("save config");
    let config = xbabel_store::load_config(&path).expect("load config");
    let org_source_id = config
        .calendar_sources
        .iter()
        .find(|source| source.account_id.0 == "teams:org:4")
        .map(|source| source.id.clone())
        .expect("org calendar source");

    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-test".into(),
            title: "Test".into(),
            start_epoch_secs: 23 * 3600,
            end_epoch_secs: 24 * 3600,
            source_ids: vec![org_source_id],
            source_accounts: vec![AccountId("teams:org:4".into())],
            ..UnifiedEvent::default()
        })
        .expect("seed event");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.select_event("ev-test");

    let answer = hub
        .rsvp_selected_event(RsvpStatus::Accepted)
        .expect("rsvp")
        .expect("an answer to run");
    let answered = run_event_answer(
        answer,
        &hub.secrets,
        &xbabel_mail::FakeReplySender::default(),
    );
    hub.apply_event_answer(answered).expect("applied");

    let asked: Vec<&str> = hub
        .last_sync_errors()
        .iter()
        .map(|error| error.source_name.as_str())
        .collect();
    assert_eq!(asked, ["teams:org:4 Kalender"]);
}
