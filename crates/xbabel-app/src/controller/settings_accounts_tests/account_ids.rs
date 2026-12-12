use super::*;
use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind};

fn account(id: &str) -> AccountConfig {
    AccountConfig {
        id: AccountId(id.into()),
        display_name: id.into(),
        provider: ProviderKind::ExternalPlugin("caldav".into()),
        context: ContextKind::Personal,
    }
}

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

/// **Account** 1 was removed, so `len() + 1` hands out the number 3, which `taken` holds.
fn hub_holding_account(taken: &str) -> HubController {
    let config = HubConfig {
        accounts: vec![account("caldav-2"), account(taken)],
        calendar_sources: vec![
            calendar_source("src-caldav-2", "caldav-2"),
            calendar_source("src-held-3", taken),
        ],
        ..HubConfig::default()
    };
    HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot")
}

fn assert_account_ids_unique(hub: &HubController) {
    let ids: Vec<&str> = hub
        .config()
        .accounts
        .iter()
        .map(|account| account.id.0.as_str())
        .collect();
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate Account id in {ids:?}");
}

#[test]
fn a_teams_org_account_added_after_a_removal_gets_an_account_id_nobody_holds() {
    let mut hub = hub_holding_account("teams:org:3");
    hub.add_teams_account("Arbeit", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams account");
    assert_account_ids_unique(&hub);
}

#[test]
fn a_caldav_account_added_after_a_removal_gets_an_account_id_nobody_holds() {
    use xbabel_calendar::caldav::DiscoveredCalendar;

    let mut hub = hub_holding_account("caldav-3");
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
    assert_account_ids_unique(&hub);
}

#[test]
fn a_google_account_added_after_a_removal_gets_an_account_id_nobody_holds() {
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

    let mut hub = hub_holding_account("google-3");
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
    assert_account_ids_unique(&hub);
}

#[test]
fn an_ics_feed_added_after_a_removal_gets_an_account_id_nobody_holds() {
    let mut hub = hub_holding_account("ics-3");
    hub.add_ics_source(
        "Feiertage",
        "https://feiertage.example.com/zh.ics",
        ContextKind::Personal,
        "#475569",
    )
    .expect("ics feed");
    assert_account_ids_unique(&hub);
}
