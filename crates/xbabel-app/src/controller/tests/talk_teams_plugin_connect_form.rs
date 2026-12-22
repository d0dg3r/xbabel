//! Talk, Teams, and plugin connect forms on the **Hub**.

use super::*;

#[test]
fn english_talk_gold_button_is_connect_not_discover_calendars() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);

    let label = hub.settings_onboarding_form().primary_commit_label;
    assert_eq!(label, "Connect");
    assert_ne!(label, "Connect & discover calendars");
}

#[test]
fn german_talk_gold_button_is_verbinden() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);

    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Verbinden"
    );
}

#[test]
fn talk_onboarding_form_lists_optional_hub_name_address_username_and_app_password() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);

    let form = hub.settings_onboarding_form();
    let ids: Vec<OnboardingConnectFieldId> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(
        ids,
        vec![
            OnboardingConnectFieldId::Name,
            OnboardingConnectFieldId::Url,
            OnboardingConnectFieldId::Username,
            OnboardingConnectFieldId::Secret,
        ]
    );
    assert_eq!(form.fields[0].label, hub.settings_display_name_label());
    assert_eq!(form.fields[1].label, hub.settings_talk_url_label());
    assert_eq!(form.fields[2].label, hub.settings_talk_user_label());
    assert_eq!(form.fields[3].label, hub.settings_talk_secret_label());
    assert!(form.fields[3].secret);
}

#[test]
fn english_talk_hint_names_the_nextcloud_app_password() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);

    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.to_lowercase().contains("app password"), "{hint}");
}

#[test]
fn german_talk_hint_names_the_nextcloud_app_password() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);

    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.contains("App-Passwort"), "{hint}");
    assert!(!hint.contains('ß'));
}

#[test]
fn teams_org_onboarding_form_lists_only_the_optional_hub_name() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsOrg);

    let ids: Vec<OnboardingConnectFieldId> = hub
        .settings_onboarding_form()
        .fields
        .iter()
        .map(|field| field.id)
        .collect();
    assert_eq!(ids, vec![OnboardingConnectFieldId::Name]);
}

#[test]
fn teams_personal_onboarding_form_lists_only_the_optional_hub_name() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsPersonal);

    let ids: Vec<OnboardingConnectFieldId> = hub
        .settings_onboarding_form()
        .fields
        .iter()
        .map(|field| field.id)
        .collect();
    assert_eq!(ids, vec![OnboardingConnectFieldId::Name]);
}

#[test]
fn english_teams_org_gold_button_opens_teams_sign_in() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsOrg);

    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Open Teams sign-in"
    );
}

#[test]
fn german_teams_org_gold_button_opens_teams_sign_in() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsOrg);

    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Teams-Anmeldung öffnen"
    );
}

#[test]
fn english_teams_personal_gold_button_opens_teams_sign_in() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsPersonal);

    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Open Teams sign-in"
    );
}

#[test]
fn teams_org_connect_starts_in_work() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsOrg);

    assert_eq!(
        hub.settings_onboarding_form().connect_context,
        Some(ContextKind::Work)
    );
}

#[test]
fn teams_personal_connect_starts_in_personal() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsPersonal);

    assert_eq!(
        hub.settings_onboarding_form().connect_context,
        Some(ContextKind::Personal)
    );
}

#[test]
fn plugin_onboarding_form_lists_hub_name_command_path_and_optional_arguments() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);

    let form = hub.settings_onboarding_form();
    let ids: Vec<OnboardingConnectFieldId> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(
        ids,
        vec![
            OnboardingConnectFieldId::Name,
            OnboardingConnectFieldId::Url,
            OnboardingConnectFieldId::Username,
        ]
    );
    assert_eq!(form.fields[1].label, hub.settings_plugin_command_label());
    assert_eq!(form.fields[2].label, hub.settings_plugin_args_label());
}

#[test]
fn plugin_onboarding_form_has_no_secret_field() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);

    assert!(
        !hub.settings_onboarding_form()
            .fields
            .iter()
            .any(|field| field.id == OnboardingConnectFieldId::Secret || field.secret)
    );
}

#[test]
fn english_plugin_gold_button_is_connect_not_discover_calendars() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);

    let label = hub.settings_onboarding_form().primary_commit_label;
    assert_eq!(label, "Connect");
    assert_ne!(label, "Connect & discover calendars");
}

#[test]
fn german_plugin_gold_button_is_verbinden() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);

    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Verbinden"
    );
}

#[test]
fn talk_onboarding_form_reports_no_connect_color() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);

    assert!(!hub.settings_onboarding_form().show_connect_color);
}

#[test]
fn teams_org_onboarding_form_reports_no_connect_color() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsOrg);

    assert!(!hub.settings_onboarding_form().show_connect_color);
}

#[test]
fn teams_personal_onboarding_form_reports_no_connect_color() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsPersonal);

    assert!(!hub.settings_onboarding_form().show_connect_color);
}

#[test]
fn plugin_onboarding_form_reports_no_connect_color() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);

    assert!(!hub.settings_onboarding_form().show_connect_color);
}

#[test]
fn ics_onboarding_form_still_reports_connect_color() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Ics);

    assert!(hub.settings_onboarding_form().show_connect_color);
}

#[test]
fn missing_talk_address_names_the_talk_address() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "joe");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Secret, "talk-app-password");

    let sentence = hub
        .connect_talk_from_onboarding(ContextKind::Personal)
        .expect_err("missing Talk address");

    assert_eq!(sentence, hub.settings_need_talk_url());
    assert!(sentence.to_lowercase().contains("talk"), "{sentence}");
    assert!(!sentence.starts_with("Error:"));
}

#[test]
fn missing_talk_username_names_the_talk_username() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://cloud.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Secret, "talk-app-password");

    let sentence = hub
        .connect_talk_from_onboarding(ContextKind::Personal)
        .expect_err("missing Talk username");

    assert_eq!(sentence, hub.settings_need_talk_username());
    assert!(sentence.to_lowercase().contains("username"), "{sentence}");
    assert_ne!(sentence, "Enter the Talk username and app password.");
}

#[test]
fn missing_talk_app_password_names_the_app_password() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://cloud.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "joe");

    let sentence = hub
        .connect_talk_from_onboarding(ContextKind::Personal)
        .expect_err("missing Talk app password");

    assert_eq!(sentence, hub.settings_need_talk_app_password());
    assert!(
        sentence.to_lowercase().contains("app password"),
        "{sentence}"
    );
    assert_ne!(sentence, "Enter the Talk username and app password.");
}

#[test]
fn missing_plugin_command_path_names_the_command_path() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Name, "Homelab plugin");

    let sentence = hub
        .connect_plugin_from_onboarding(ContextKind::Personal)
        .expect_err("missing plugin command path");

    assert_eq!(sentence, hub.settings_need_plugin_path());
    assert!(sentence.to_lowercase().contains("plugin"), "{sentence}");
    assert!(
        sentence.to_lowercase().contains("command") || sentence.to_lowercase().contains("path"),
        "{sentence}"
    );
    assert!(!sentence.starts_with("Error:"));
}

#[test]
fn german_missing_talk_username_names_the_nextcloud_username() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://cloud.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Secret, "talk-app-password");

    let sentence = hub
        .connect_talk_from_onboarding(ContextKind::Personal)
        .expect_err("missing Talk username");

    assert_eq!(sentence, "Der Nextcloud-Benutzername fehlt.");
    assert!(!sentence.contains('ß'));
}

#[test]
fn german_missing_talk_app_password_names_the_app_password() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://cloud.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "joe");

    let sentence = hub
        .connect_talk_from_onboarding(ContextKind::Personal)
        .expect_err("missing Talk app password");

    assert_eq!(sentence, "Das Nextcloud-App-Passwort fehlt.");
    assert!(!sentence.contains('ß'));
}
