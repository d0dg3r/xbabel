//! `load_config` drops the Outlook/Teams **CalendarSource** of a Teams Personal **Account**:
//! the Personal Teams page never holds a calendar-scoped Graph token, so the source could
//! only report «No live Graph token is active» on every sync.

use xbabel_core::{AccountId, CalendarSourceKind, ContextKind, ProviderKind};
use xbabel_store::{AccountConfig, CalendarSourceConfig, HubConfig, load_config, save_config};

fn teams_account(id: &str, provider: ProviderKind, context: ContextKind) -> AccountConfig {
    AccountConfig {
        id: AccountId(id.into()),
        display_name: id.into(),
        provider,
        context,
    }
}

fn teams_calendar(id: &str, account: &str, context: ContextKind) -> CalendarSourceConfig {
    CalendarSourceConfig {
        id: id.into(),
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

/// The owner's two Teams **Account**s, each with its own Outlook/Teams **CalendarSource**.
fn owner_config(personal_source: &str, org_source: &str) -> HubConfig {
    HubConfig {
        accounts: vec![
            teams_account(
                "teams:personal:4",
                ProviderKind::TeamsPersonal,
                ContextKind::Personal,
            ),
            teams_account("teams:org:4", ProviderKind::TeamsOrg, ContextKind::Work),
        ],
        calendar_sources: vec![
            teams_calendar(personal_source, "teams:personal:4", ContextKind::Personal),
            teams_calendar(org_source, "teams:org:4", ContextKind::Work),
        ],
        ..HubConfig::default()
    }
}

fn saved_and_loaded(config: &HubConfig) -> HubConfig {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    save_config(&path, config).expect("save config");
    load_config(&path).expect("load config")
}

#[test]
fn the_calendar_source_of_a_teams_personal_account_is_dropped_on_load() {
    let loaded = saved_and_loaded(&owner_config("src-teams-13", "src-teams-14"));

    let accounts: Vec<&str> = loaded
        .calendar_sources
        .iter()
        .map(|source| source.account_id.0.as_str())
        .collect();
    assert_eq!(accounts, ["teams:org:4"]);
}

#[test]
fn a_context_default_calendar_that_named_the_dropped_source_is_cleared_on_load() {
    let config = HubConfig {
        personal_default_calendar_id: Some("src-teams-13".into()),
        ..owner_config("src-teams-13", "src-teams-14")
    };

    let loaded = saved_and_loaded(&config);

    assert_eq!(loaded.personal_default_calendar_id, None);
}

/// The owner's config of 2026-12-11: both sources carried `src-teams-14`, and the stored
/// **UnifiedEvent**s of the Org **Account** name that id.
#[test]
fn the_org_calendar_source_keeps_the_id_the_dropped_personal_source_shared() {
    let loaded = saved_and_loaded(&owner_config("src-teams-14", "src-teams-14"));

    let ids: Vec<(&str, &str)> = loaded
        .calendar_sources
        .iter()
        .map(|source| (source.account_id.0.as_str(), source.id.as_str()))
        .collect();
    assert_eq!(ids, [("teams:org:4", "src-teams-14")]);
}

#[test]
fn a_work_default_calendar_that_names_the_shared_id_stays_on_the_org_source() {
    let config = HubConfig {
        work_default_calendar_id: Some("src-teams-14".into()),
        ..owner_config("src-teams-14", "src-teams-14")
    };

    let loaded = saved_and_loaded(&config);

    assert_eq!(
        loaded.work_default_calendar_id.as_deref(),
        Some("src-teams-14")
    );
}

#[test]
fn loading_a_config_with_a_teams_personal_calendar_source_leaves_the_file_as_it_was() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    save_config(&path, &owner_config("src-teams-13", "src-teams-14")).expect("save config");
    let before = std::fs::read_to_string(&path).expect("read config");

    load_config(&path).expect("load config");

    assert_eq!(std::fs::read_to_string(&path).expect("read config"), before);
}
