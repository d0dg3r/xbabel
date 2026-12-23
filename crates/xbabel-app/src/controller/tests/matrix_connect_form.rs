//! Matrix connect form on the **Hub**: optional name, homeserver, MXID, password, device id.

use super::*;

#[test]
fn matrix_onboarding_form_lists_hub_name_first_not_the_device_id() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    let form = hub.settings_onboarding_form();
    let ids: Vec<OnboardingConnectFieldId> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(
        ids,
        vec![
            OnboardingConnectFieldId::Name,
            OnboardingConnectFieldId::Url,
            OnboardingConnectFieldId::Username,
            OnboardingConnectFieldId::Secret,
            OnboardingConnectFieldId::DeviceId,
        ]
    );
    let first = form.fields.first().expect("first field");
    assert_eq!(first.label, hub.settings_display_name_label());
    assert_ne!(first.label, hub.settings_matrix_device_label());
}

#[test]
fn matrix_connect_with_typed_hub_name_stores_that_name_on_the_account() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Name, "Homelab Matrix");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://matrix.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "@joe:example.test");
    hub.set_onboarding_connect_field(
        OnboardingConnectFieldId::Secret,
        "syt_matrix_access_token_secret",
    );
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::DeviceId, "XBABELDEV1");

    hub.connect_matrix_from_onboarding(ContextKind::Personal)
        .expect("connect");

    assert_eq!(hub.config().accounts[0].display_name, "Homelab Matrix");
}

#[test]
fn matrix_connect_with_empty_hub_name_falls_back_to_matrix_mxid() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://matrix.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "@joe:example.test");
    hub.set_onboarding_connect_field(
        OnboardingConnectFieldId::Secret,
        "syt_matrix_access_token_secret",
    );
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::DeviceId, "XBABELDEV1");

    hub.connect_matrix_from_onboarding(ContextKind::Personal)
        .expect("connect");

    assert_eq!(
        hub.config().accounts[0].display_name,
        "Matrix · @joe:example.test"
    );
}

#[test]
fn matrix_connect_with_empty_device_id_stores_xbabel() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://matrix.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "@joe:example.test");
    hub.set_onboarding_connect_field(
        OnboardingConnectFieldId::Secret,
        "syt_matrix_access_token_secret",
    );

    hub.connect_matrix_from_onboarding(ContextKind::Personal)
        .expect("connect");

    assert_eq!(hub.config().matrix_accounts[0].device_id, "XBABEL");
}

#[test]
fn matrix_connect_with_typed_device_id_stores_that_device_id() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://matrix.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "@joe:example.test");
    hub.set_onboarding_connect_field(
        OnboardingConnectFieldId::Secret,
        "syt_matrix_access_token_secret",
    );
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::DeviceId, "LAPTOP1");

    hub.connect_matrix_from_onboarding(ContextKind::Personal)
        .expect("connect");

    assert_eq!(hub.config().matrix_accounts[0].device_id, "LAPTOP1");
}

#[test]
fn missing_matrix_homeserver_names_the_homeserver_not_a_slack_token() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "@joe:example.test");
    hub.set_onboarding_connect_field(
        OnboardingConnectFieldId::Secret,
        "syt_matrix_access_token_secret",
    );

    let sentence = hub
        .connect_matrix_from_onboarding(ContextKind::Personal)
        .expect_err("missing homeserver");

    assert_eq!(sentence, hub.settings_need_matrix_url());
    assert_ne!(sentence, hub.settings_slack_need_secret());
    assert!(!sentence.starts_with("Error:"));
}

#[test]
fn missing_matrix_mxid_names_the_mxid_not_a_slack_token() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://matrix.example.test");
    hub.set_onboarding_connect_field(
        OnboardingConnectFieldId::Secret,
        "syt_matrix_access_token_secret",
    );

    let sentence = hub
        .connect_matrix_from_onboarding(ContextKind::Personal)
        .expect_err("missing MXID");

    assert_eq!(sentence, hub.settings_need_matrix_mxid());
    assert!(sentence.contains("MXID"), "{sentence}");
    assert_ne!(sentence, hub.settings_slack_need_secret());
}

#[test]
fn missing_matrix_token_names_the_access_token_not_a_slack_token() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "https://matrix.example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "@joe:example.test");

    let sentence = hub
        .connect_matrix_from_onboarding(ContextKind::Personal)
        .expect_err("missing token");

    assert_eq!(sentence, hub.settings_need_matrix_token());
    assert!(
        sentence.to_lowercase().contains("access token"),
        "{sentence}"
    );
    assert_ne!(sentence, hub.settings_slack_need_secret());
}

#[test]
fn english_matrix_gold_button_is_connect_not_discover_calendars() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    let label = hub.settings_onboarding_form().primary_commit_label;
    assert_eq!(label, "Connect");
    assert_ne!(label, "Connect & discover calendars");
}

#[test]
fn german_matrix_gold_button_is_verbinden() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Verbinden"
    );
}

#[test]
fn english_matrix_secret_field_is_labelled_access_token() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    let secret = hub
        .settings_onboarding_form()
        .fields
        .into_iter()
        .find(|field| field.id == OnboardingConnectFieldId::Secret)
        .expect("secret field");
    assert_eq!(secret.label, "Matrix access token");
    assert!(secret.secret);
}

#[test]
fn english_matrix_hint_names_homeserver_mxid_and_os_keyring() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.to_lowercase().contains("homeserver"), "{hint}");
    assert!(hint.contains("MXID"), "{hint}");
    assert!(hint.contains("OS keyring"), "{hint}");
}

#[test]
fn german_matrix_hint_names_homeserver_mxid_and_os_keyring() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.contains("Homeserver"), "{hint}");
    assert!(hint.contains("MXID"), "{hint}");
    assert!(hint.contains("OS-Schlüsselbund"), "{hint}");
    assert!(!hint.contains('ß'));
}
