//! **Settings** search over the connect and reauth field labels and hints.

use super::*;
use crate::controller::{SettingsArea, SettingsField, SettingsSearchHit};

fn hits(language: &str, query: &str) -> (HubController, Vec<SettingsSearchHit>) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub.set_settings_search_query(query);
    let hits = hub.settings_search_hits();
    (hub, hits)
}

fn form(kind: OnboardingProviderKind) -> Option<SettingsField> {
    Some(SettingsField::ConnectForm(kind))
}

fn finds(language: &str, query: &str, kind: OnboardingProviderKind) -> bool {
    hits(language, query)
        .1
        .iter()
        .any(|hit| hit.area == SettingsArea::Accounts && hit.field == form(kind))
}

#[test]
fn search_for_the_slack_token_label_opens_the_slack_connect_form() {
    let kind = OnboardingProviderKind::Slack;
    for (language, query) in [
        ("en", "User OAuth Token"),
        ("de", "User OAuth Token"),
        ("de", "Slack-Benutzer-OAuth-Token"),
    ] {
        let (mut hub, found) = hits(language, query);
        let hit = found
            .iter()
            .find(|hit| hit.field == form(kind))
            .unwrap_or_else(|| panic!("{language} {query}: {found:?}"));
        assert!(hit.label.starts_with("Slack · "), "{}", hit.label);
        hub.choose_settings_search_hit(hit.area, hit.field);
        assert_eq!(hub.selected_settings_area(), SettingsArea::Accounts);
        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AddProviderCatalog(kind)
        );
    }
}

#[test]
fn search_finds_the_new_field_labels_in_german_and_english() {
    use OnboardingProviderKind as Kind;
    for (language, query, kind) in [
        ("en", "Device ID", Kind::Matrix),
        ("de", "Geräte-ID", Kind::Matrix),
        ("en", "App-specific password", Kind::AppleIcloud),
        ("de", "App-spezifisches Passwort", Kind::AppleIcloud),
        ("en", "ICS color", Kind::Ics),
        ("de", "ICS-Farbe", Kind::Ics),
        ("en", "SIP registrar", Kind::SipVoip),
        ("de", "SIP-Registrar", Kind::SipVoip),
    ] {
        assert!(finds(language, query, kind), "{language} {query}");
    }
}

#[test]
fn search_finds_the_slack_and_apple_hints() {
    assert!(finds("en", "xoxp-", OnboardingProviderKind::Slack));
    assert!(finds("de", "xoxp-", OnboardingProviderKind::Slack));
    assert!(finds(
        "en",
        "needs an app-specific password",
        OnboardingProviderKind::AppleIcloud
    ));
    assert!(finds(
        "de",
        "braucht ein App-spezifisches Passwort",
        OnboardingProviderKind::AppleIcloud
    ));
}

#[test]
fn account_labels_invent_no_hits_outside_accounts_and_no_hits_for_an_empty_query() {
    for query in [
        "Device ID",
        "App-specific password",
        "SIP registrar",
        "xoxp-",
    ] {
        let (_, found) = hits("en", query);
        assert!(!found.is_empty(), "{query}");
        assert!(
            found.iter().all(|hit| hit.area == SettingsArea::Accounts),
            "{query}: {found:?}"
        );
    }
    let (mut hub, found) = hits("en", "");
    assert!(found.is_empty());
    hub.select_settings_area(SettingsArea::Devices);
    hub.set_settings_search_query("");
    assert_eq!(hub.selected_settings_area(), SettingsArea::Devices);
}

#[test]
fn settings_shell_switches_the_connect_form_to_the_chosen_hit_and_paints_the_color_label() {
    let studio: String = include_str!("../../ui_settings/studio.rs")
        .split_whitespace()
        .collect();
    assert!(studio.contains("this.hub.choose_settings_search_hit(area,field);"));
    let (mut hub, found) = hits("en", "SIP registrar");
    let hit = found.first().expect("hit");
    hub.choose_settings_search_hit(hit.area, hit.field);
    assert_eq!(
        hub.settings_onboarding_form().kind,
        OnboardingProviderKind::SipVoip
    );
    let cards: String = include_str!("../../ui_settings/studio_cards.rs")
        .split_whitespace()
        .collect();
    assert!(cards.contains("self.hub.settings_connect_color_label()"));
}
