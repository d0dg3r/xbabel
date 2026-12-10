//! The **Account** identity line on **Settings** never shows the raw **Account** id.
use super::*;
use xbabel_core::{AccountId, ContextKind, ProviderKind};
use xbabel_store::AccountConfig;

fn hub_with_bare_teams_account() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:7".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    HubController::boot(config, Box::new(store)).expect("boot")
}

#[test]
fn account_card_without_a_known_identity_shows_no_account_id() {
    let hub = hub_with_bare_teams_account();
    let row = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .next()
        .expect("teams row");
    assert_eq!(row.identity, "");
}

#[test]
fn detail_subtitle_without_a_known_identity_shows_only_the_provider_kind() {
    let mut hub = hub_with_bare_teams_account();
    hub.resolve_interface_language("de");
    hub.select_settings_account(AccountId("teams:org:7".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.subtitle(), "Microsoft Teams · Organisation");
}

#[test]
fn teams_sessions_row_without_a_known_identity_names_the_account() {
    let hub = hub_with_bare_teams_account();
    let label = hub.settings_teams_session_label(&AccountId("teams:org:7".into()), "Inaktiv");
    assert_eq!(label, "Example AG · Inaktiv");
}

#[test]
fn teams_sessions_row_with_a_known_identity_shows_it() {
    use xbabel_core::{CalendarSourceConfig, CalendarSourceKind};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:7".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-teams-7".into(),
            account_id: AccountId("teams:org:7".into()),
            kind: CalendarSourceKind::OutlookTeams,
            context: ContextKind::Work,
            name: "Example AG".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
            username: Some("joe@example.com".into()),
        }],
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let label = hub.settings_teams_session_label(&AccountId("teams:org:7".into()), "Inaktiv");
    assert_eq!(label, "Example AG · joe@example.com · Inaktiv");
}
