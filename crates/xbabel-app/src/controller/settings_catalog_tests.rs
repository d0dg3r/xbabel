use super::*;
use xbabel_store::{HubConfig, SqliteHubStore};

#[test]
fn settings_onboarding_catalog_chat_group_keeps_current_catalog_order() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let chat: Vec<OnboardingProviderKind> = hub
        .settings_onboarding_catalog()
        .into_iter()
        .filter(|entry| entry.group == OnboardingProviderGroup::Chat)
        .map(|entry| entry.kind)
        .collect();

    assert_eq!(
        chat,
        vec![
            OnboardingProviderKind::TeamsOrg,
            OnboardingProviderKind::TeamsPersonal,
            OnboardingProviderKind::Slack,
            OnboardingProviderKind::Matrix,
            OnboardingProviderKind::NextcloudTalk,
            OnboardingProviderKind::IpcPlugin,
        ]
    );
}

#[test]
fn settings_onboarding_catalog_calendar_group_keeps_current_catalog_order() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let calendar: Vec<OnboardingProviderKind> = hub
        .settings_onboarding_catalog()
        .into_iter()
        .filter(|entry| entry.group == OnboardingProviderGroup::Calendar)
        .map(|entry| entry.kind)
        .collect();

    assert_eq!(
        calendar,
        vec![
            OnboardingProviderKind::GoogleWorkspace,
            OnboardingProviderKind::AppleIcloud,
            OnboardingProviderKind::Nextcloud,
            OnboardingProviderKind::CustomCaldav,
            OnboardingProviderKind::Ics,
        ]
    );
}

#[test]
fn settings_onboarding_catalog_mail_group_lists_imap() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let mail: Vec<OnboardingProviderKind> = hub
        .settings_onboarding_catalog()
        .into_iter()
        .filter(|entry| entry.group == OnboardingProviderGroup::Mail)
        .map(|entry| entry.kind)
        .collect();

    assert_eq!(mail, vec![OnboardingProviderKind::Imap]);
}

#[test]
fn settings_onboarding_catalog_contacts_group_lists_carddav() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let contacts: Vec<OnboardingProviderKind> = hub
        .settings_onboarding_catalog()
        .into_iter()
        .filter(|entry| entry.group == OnboardingProviderGroup::Contacts)
        .map(|entry| entry.kind)
        .collect();

    assert_eq!(contacts, vec![OnboardingProviderKind::CardDav]);
}

#[test]
fn settings_onboarding_catalog_calls_group_lists_sip() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let calls: Vec<OnboardingProviderKind> = hub
        .settings_onboarding_catalog()
        .into_iter()
        .filter(|entry| entry.group == OnboardingProviderGroup::Calls)
        .map(|entry| entry.kind)
        .collect();

    assert_eq!(calls, vec![OnboardingProviderKind::SipVoip]);
}

#[test]
fn teams_org_onboarding_form_lists_a_named_name_field_with_label() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsOrg);

    let form = hub.settings_onboarding_form();
    let name = form
        .fields
        .iter()
        .find(|field| field.id == OnboardingConnectFieldId::Name)
        .expect("name field");

    assert_eq!(name.label, hub.settings_name_label());
    assert!(!name.secret);
}

#[test]
fn matrix_onboarding_form_url_field_carries_homeserver_placeholder() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    let form = hub.settings_onboarding_form();
    let url = form
        .fields
        .iter()
        .find(|field| field.id == OnboardingConnectFieldId::Url)
        .expect("url field");

    assert_eq!(url.label, hub.settings_matrix_url_label());
    assert_eq!(
        url.placeholder.as_deref(),
        Some("https://matrix.example.com")
    );
    assert!(!url.secret);
}

#[test]
fn slack_onboarding_form_lists_only_optional_hub_name_and_user_oauth_token() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    let form = hub.settings_onboarding_form();
    let ids: Vec<OnboardingConnectFieldId> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(
        ids,
        vec![
            OnboardingConnectFieldId::Name,
            OnboardingConnectFieldId::Secret,
        ]
    );
    let name = form
        .fields
        .iter()
        .find(|field| field.id == OnboardingConnectFieldId::Name)
        .expect("optional Hub name");
    assert_eq!(name.label, hub.settings_display_name_label());
    let secret = form
        .fields
        .iter()
        .find(|field| field.id == OnboardingConnectFieldId::Secret)
        .expect("Slack user OAuth token");
    assert_eq!(secret.label, "Slack user OAuth token");
    assert!(
        form.fields
            .iter()
            .all(|field| field.label != hub.settings_google_client_label())
    );
}

#[test]
fn slack_onboarding_form_secret_field_is_marked_secret() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    let form = hub.settings_onboarding_form();
    let secret = form
        .fields
        .iter()
        .find(|field| field.id == OnboardingConnectFieldId::Secret)
        .expect("secret field");

    assert_eq!(secret.label, hub.settings_slack_secret_label());
    assert!(secret.secret);
}

#[test]
fn switching_onboarding_provider_clears_the_connect_name_field() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::AppleIcloud);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Name, "Leftover iCloud");

    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Name),
        ""
    );
}

#[test]
fn selecting_apple_icloud_starts_the_caldav_address_with_the_apple_endpoint() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "oauth");

    hub.select_onboarding_provider(OnboardingProviderKind::AppleIcloud);

    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url),
        "https://caldav.icloud.com"
    );
}

#[test]
fn selecting_matrix_does_not_store_the_homeserver_placeholder_as_a_value() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::AppleIcloud);

    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url),
        ""
    );
}

#[test]
fn submitting_the_matrix_homeserver_placeholder_treats_the_url_as_empty() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    assert_eq!(
        hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Url,
            "https://matrix.example.com",
        ),
        ""
    );
}

#[test]
fn submitting_a_typed_matrix_homeserver_keeps_that_address() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);

    assert_eq!(
        hub.settings_onboarding_submitted_field_value(
            OnboardingConnectFieldId::Url,
            "https://matrix.example.org",
        ),
        "https://matrix.example.org"
    );
}

#[test]
fn english_onboarding_catalog_groups_are_chat_calendar_mail_contacts_and_calls() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let labels: Vec<String> = hub
        .settings_onboarding_catalog_groups()
        .into_iter()
        .map(|group| group.label)
        .collect();

    assert_eq!(
        labels,
        vec![
            "Chat".to_string(),
            "Calendar".to_string(),
            "Mail".to_string(),
            "Contacts".to_string(),
            "Calls".to_string(),
        ]
    );
}

#[test]
fn german_onboarding_catalog_groups_use_swiss_calendar_contacts_and_calls() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");

    let labels: Vec<String> = hub
        .settings_onboarding_catalog_groups()
        .into_iter()
        .map(|group| group.label)
        .collect();

    assert_eq!(
        labels,
        vec![
            "Chat".to_string(),
            "Kalender".to_string(),
            "Mail".to_string(),
            "Kontakte".to_string(),
            "Anrufe".to_string(),
        ]
    );
}

#[test]
fn selected_calendar_group_lists_only_calendar_provider_tiles() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_onboarding_group(OnboardingProviderGroup::Calendar);

    let kinds: Vec<OnboardingProviderKind> = hub
        .settings_onboarding_catalog_tiles()
        .into_iter()
        .map(|entry| entry.kind)
        .collect();

    assert_eq!(
        kinds,
        vec![
            OnboardingProviderKind::GoogleWorkspace,
            OnboardingProviderKind::AppleIcloud,
            OnboardingProviderKind::Nextcloud,
            OnboardingProviderKind::CustomCaldav,
            OnboardingProviderKind::Ics,
        ]
    );
}

#[test]
fn settings_onboarding_catalog_lists_fourteen_providers_in_deterministic_order() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let kinds: Vec<OnboardingProviderKind> = hub
        .settings_onboarding_catalog()
        .into_iter()
        .map(|entry| entry.kind)
        .collect();

    assert_eq!(
        kinds,
        vec![
            OnboardingProviderKind::TeamsOrg,
            OnboardingProviderKind::TeamsPersonal,
            OnboardingProviderKind::GoogleWorkspace,
            OnboardingProviderKind::AppleIcloud,
            OnboardingProviderKind::Nextcloud,
            OnboardingProviderKind::CustomCaldav,
            OnboardingProviderKind::Ics,
            OnboardingProviderKind::Slack,
            OnboardingProviderKind::Matrix,
            OnboardingProviderKind::NextcloudTalk,
            OnboardingProviderKind::SipVoip,
            OnboardingProviderKind::Imap,
            OnboardingProviderKind::CardDav,
            OnboardingProviderKind::IpcPlugin,
        ]
    );
}

#[test]
fn english_google_catalog_tile_lists_plain_word_capabilities() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let google = hub
        .settings_onboarding_catalog()
        .into_iter()
        .find(|entry| entry.kind == OnboardingProviderKind::GoogleWorkspace)
        .expect("Google");
    assert_eq!(
        google.capability_summary,
        "Calendar · Meeting · Address book · Mail"
    );
}

#[test]
fn settings_onboarding_catalog_entries_carry_badge_summary_hint_fields_and_commit_label() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let catalog = hub.settings_onboarding_catalog();
    let teams = catalog
        .iter()
        .find(|entry| entry.kind == OnboardingProviderKind::TeamsOrg)
        .expect("Teams Org");
    assert_eq!(teams.badge_code, "TO");
    assert_eq!(teams.badge_accent_hex, "#3B49DF");
    assert_eq!(teams.title, "Teams Org");
    assert!(teams.capability_summary.contains("Chat"));
    assert!(teams.capability_summary.contains("Meeting"));
    assert!(teams.security_hint.contains("OS keyring"));
    assert_eq!(
        teams.required_fields,
        OnboardingFieldFlags {
            name: true,
            url: false,
            username: false,
            secret: false,
        }
    );
    assert_eq!(
        teams.primary_commit_label,
        hub.settings_open_teams_sign_in()
    );

    let google = catalog
        .iter()
        .find(|entry| entry.kind == OnboardingProviderKind::GoogleWorkspace)
        .expect("Google");
    assert_eq!(google.badge_code, "G");
    assert_eq!(google.title, "Google Workspace");
    assert_eq!(
        google.required_fields,
        OnboardingFieldFlags {
            name: true,
            url: false,
            username: true,
            secret: true,
        }
    );
    assert_eq!(
        google.primary_commit_label,
        hub.settings_start_google_oauth()
    );

    let ics = catalog
        .iter()
        .find(|entry| entry.kind == OnboardingProviderKind::Ics)
        .expect("ICS");
    assert_eq!(ics.primary_commit_label, hub.settings_add_ics());
    assert_eq!(
        ics.required_fields,
        OnboardingFieldFlags {
            name: true,
            url: true,
            username: false,
            secret: false,
        }
    );

    let icloud = catalog
        .iter()
        .find(|entry| entry.kind == OnboardingProviderKind::AppleIcloud)
        .expect("iCloud");
    assert!(icloud.security_hint.contains("app-specific password"));
    assert_eq!(
        icloud.required_fields,
        OnboardingFieldFlags {
            name: true,
            url: true,
            username: true,
            secret: true,
        }
    );
    assert_eq!(
        icloud.primary_commit_label,
        hub.settings_discover_calendars()
    );
}

#[test]
fn empty_hub_defaults_settings_studio_pane_to_provider_catalog() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::TeamsOrg)
    );
}

#[test]
fn configured_accounts_boot_settings_studio_pane_to_account_detail() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");

    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AccountDetail(AccountId("work".into()))
    );
}

#[test]
fn open_provider_catalog_then_back_to_account_returns_to_detail() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    hub.open_settings_provider_catalog();
    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::TeamsOrg)
    );
    assert_eq!(
        hub.settings_back_to_account_label(),
        Some("Back to account")
    );

    hub.back_to_settings_account();
    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AccountDetail(AccountId("work".into()))
    );
    assert_eq!(hub.settings_back_to_account_label(), None);
}

#[test]
fn choosing_catalog_tile_adapts_onboarding_form_for_that_provider() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    hub.select_onboarding_provider(OnboardingProviderKind::Ics);
    let form = hub.settings_onboarding_form();
    assert_eq!(form.kind, OnboardingProviderKind::Ics);
    assert_eq!(
        form.required_fields,
        OnboardingFieldFlags {
            name: true,
            url: true,
            username: false,
            secret: false,
        }
    );
    assert_eq!(form.primary_commit_label, hub.settings_add_ics());
    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::Ics)
    );

    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    let form = hub.settings_onboarding_form();
    assert_eq!(form.kind, OnboardingProviderKind::Matrix);
    assert!(form.required_fields.secret);
    assert_eq!(form.primary_commit_label, hub.settings_discover_calendars());
}

#[test]
fn onboarding_front_surface_keeps_one_filled_gold_commit_button() {
    use crate::surface::{SurfaceColor, settings_front_actions};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::AppleIcloud);

    let paints = settings_front_actions(hub.settings_onboarding_front_actions());
    let filled = paints
        .iter()
        .filter(|paint| paint.background == Some(SurfaceColor::Opaque(0xD4_A8_4B)))
        .count();
    assert_eq!(filled, 1);
    assert_eq!(paints.len(), 1);
    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        hub.settings_discover_calendars()
    );
}

#[test]
fn settings_search_hit_on_existing_account_field_exits_catalog_mode() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("work".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.open_settings_provider_catalog();
    assert!(matches!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AddProviderCatalog(_)
    ));

    hub.set_settings_search_query("All calendars");
    hub.choose_settings_search_hit(SettingsArea::Accounts, Some(SettingsField::AccountRemove));

    assert_eq!(hub.selected_settings_area(), SettingsArea::Accounts);
    assert_eq!(
        hub.selected_settings_field(),
        Some(SettingsField::AccountRemove)
    );
    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AccountDetail(AccountId("work".into()))
    );
}

#[test]
fn back_to_settings_account_returns_to_account_detail_after_connect() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(matches!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AddProviderCatalog(_)
    ));

    hub.config.accounts.push(AccountConfig {
        id: AccountId("new".into()),
        display_name: "New Account".into(),
        provider: ProviderKind::Matrix,
        context: ContextKind::Personal,
    });
    hub.back_to_settings_account();

    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AccountDetail(AccountId("new".into()))
    );
    hub.select_settings_account(AccountId("new".into()));
    assert_eq!(
        hub.settings_studio_pane_mode(),
        SettingsStudioPaneMode::AccountDetail(AccountId("new".into()))
    );
}
