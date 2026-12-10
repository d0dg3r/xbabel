use super::*;

#[test]
fn english_hub_backup_file_error_rejects_a_foreign_file() {
    let hub = english_hub();
    assert_eq!(hub.settings_hub_backup_not_a_file(), "File is not a backup");
}

#[test]
fn english_hub_backup_import_error_says_nothing_is_waiting() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_import_not_waiting(),
        "No backup import is waiting for confirmation"
    );
}

#[test]
fn english_hub_backup_import_error_says_teams_is_still_stopping_a_start() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_import_teams_still_stopping(),
        "Teams is still stopping a start; confirm the backup import again in a moment"
    );
}

#[test]
fn english_hub_backup_directory_error_names_the_missing_directory() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_directory_missing(),
        "No Hub directory for backups"
    );
}

#[test]
fn english_hub_backup_passphrase_error_rejects_the_wrong_passphrase() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_passphrase_wrong(),
        "Backup passphrase does not match"
    );
}

#[test]
fn english_hub_backup_passphrase_error_rejects_a_mismatch() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_passphrase_mismatch(),
        "Backup passphrases do not match"
    );
}

#[test]
fn english_hub_backup_passphrase_error_rejects_an_empty_passphrase() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_passphrase_empty(),
        "Backup passphrase is empty"
    );
}

#[test]
fn english_hub_backup_name_error_rejects_an_empty_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_hub_backup_name_empty(), "Backup name is empty");
}

#[test]
fn english_babelfish_translation_error_rejects_an_empty_target() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_babelfish_translation_required(),
        "Babelfish translation target must not be empty"
    );
}

#[test]
fn english_babelfish_model_error_rejects_an_empty_model() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_babelfish_model_required(),
        "Babelfish model must not be empty"
    );
}

#[test]
fn english_ollama_url_error_rejects_an_empty_url() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ollama_url_required(),
        "Ollama base URL must not be empty"
    );
}

#[test]
fn english_jitsi_url_error_rejects_an_empty_url() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_jitsi_url_required(),
        "Jitsi base URL must not be empty"
    );
}

#[test]
fn english_missing_account_error_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_account_not_found("acct-1"),
        "Account 'acct-1' not found"
    );
}

#[test]
fn english_password_placeholder_names_an_app_specific_password() {
    let hub = english_hub();
    assert_eq!(hub.settings_password_placeholder(), "App-specific password");
}

#[test]
fn english_username_placeholder_names_apple_id() {
    let hub = english_hub();
    assert_eq!(hub.settings_username_placeholder(), "Apple ID / username");
}

#[test]
fn english_account_name_placeholder_uses_icloud_personal() {
    let hub = english_hub();
    assert_eq!(hub.settings_name_placeholder(), "e.g. iCloud Personal");
}

#[test]
fn english_settings_delete_failed_says_delete_failed() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_delete_failed("busy"), "Delete failed: busy");
}

#[test]
fn english_settings_says_chat_account_deleted() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_chat_account_deleted(), "Chat account deleted.");
}

#[test]
fn english_settings_says_account_deleted() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_account_deleted(), "Account deleted.");
}

#[test]
fn english_onboarding_context_personal_says_context_personal() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.context_choice_label(ContextKind::Personal),
        "Context: Personal"
    );
}

#[test]
fn english_onboarding_context_work_says_context_work() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.context_choice_label(ContextKind::Work), "Context: Work");
}

#[test]
fn english_babelfish_card_says_local_opt_in() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_babelfish_card(), "Babelfish (local, opt-in)");
}

#[test]
fn english_hub_settings_card_names_calendars_quiet_hours_and_jitsi() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.settings_hub_card(),
        "Settings (default calendars, quiet hours & Jitsi)"
    );
}

#[test]
fn english_read_only_source_says_read_only() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_access_label(false), "Read only");
}

#[test]
fn german_read_only_source_says_nur_lesen_in_lower_case() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.settings_access_label(false), "Nur lesen");
}

#[test]
fn english_writable_source_says_writable() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_access_label(true), "Writable");
}

#[test]
fn english_settings_names_connected_chat_accounts() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_connected_chats(), "Connected chat accounts");
}

#[test]
fn german_settings_names_connected_chat_accounts_konten() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.settings_connected_chats(), "Verbundene Chat-Konten");
}

#[test]
fn settings_studio_chrome_strings_are_bilingual() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.settings_connect_account_or_service(),
        "+ Connect account or service"
    );
    assert_eq!(
        hub.settings_calendar_sources_heading(2),
        "Calendar sources (2)"
    );
    assert_eq!(hub.settings_mail_sources_heading(1), "Mail sources (1)");
    assert_eq!(
        hub.settings_address_book_sources_heading(3),
        "Address books (3)"
    );
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_connect_account_or_service(),
        "+ Konto oder Dienst verbinden"
    );
    assert_eq!(
        hub.settings_calendar_sources_heading(2),
        "Kalenderquellen (2)"
    );
    assert_eq!(hub.settings_mail_sources_heading(1), "Mailquellen (1)");
    assert_eq!(
        hub.settings_address_book_sources_heading(3),
        "Adressbuchquellen (3)"
    );
}

#[test]
fn english_settings_delete_account_is_delete_account() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_delete_account(), "Delete account");
}

#[test]
fn english_settings_empty_sources_says_none_are_configured() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_empty_sources(), "No sources configured yet.");
}

#[test]
fn english_palette_rail_label_names_search_and_commands() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.palette_rail_label(), "Search / commands (Ctrl+K)");
}

#[test]
fn english_context_heading_is_context() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.context_heading(), "CONTEXT");
}

#[test]
fn english_context_filter_all_is_all() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.context_filter_label(ContextFilter::All), "All");
}

#[test]
fn english_settings_switch_says_off_when_disabled() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_switch_label(false), "Off");
}

#[test]
fn english_settings_switch_says_on_when_enabled() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_switch_label(true), "On");
}

#[test]
fn english_settings_save_label_is_save() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_save_label(), "Save");
}

#[test]
fn english_settings_failure_says_error() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.visible_failure("empty name"), "Error: empty name");
}

#[test]
fn english_drafts_section_heading_is_drafts() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.set_section(HubSection::Drafts);
    assert_eq!(hub.section_heading(), "Drafts");
}

#[test]
fn system_code_de_resolves_to_german_when_nothing_is_saved() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.interface_language(), InterfaceLanguage::German);
}

#[test]
fn system_code_en_resolves_to_english_when_nothing_is_saved() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.interface_language(), InterfaceLanguage::English);
}

#[test]
fn system_code_de_ch_resolves_to_german_when_nothing_is_saved() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de-CH");
    assert_eq!(hub.interface_language(), InterfaceLanguage::German);
}

#[test]
fn system_code_de_de_resolves_to_german_when_nothing_is_saved() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de-DE");
    assert_eq!(hub.interface_language(), InterfaceLanguage::German);
}

#[test]
fn system_code_de_at_resolves_to_german_when_nothing_is_saved() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de-AT");
    assert_eq!(hub.interface_language(), InterfaceLanguage::German);
}

#[test]
fn saved_interface_language_overrides_system_code_on_next_resolve() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        interface_language: Some(InterfaceLanguage::English),
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.interface_language(), InterfaceLanguage::English);
}

#[test]
fn hub_config_without_interface_language_still_loads() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        "default_jitsi_base_url = \"https://meet.jit.si\"\n\n[work_quiet_hours]\nenabled = true\nactive_start_hour = 8\nactive_end_hour = 18\n",
    )
    .expect("write old config");
    let config = xbabel_store::load_config(&path).expect("old hub config still loads");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.interface_language(), InterfaceLanguage::English);
}

#[test]
fn german_language_control_is_labelled_sprache() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.interface_language_control().label, "Sprache");
}

#[test]
fn english_language_control_is_labelled_language() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.interface_language_control().label, "Language");
}

#[test]
fn german_language_control_names_deutsch_and_englisch() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    let control = hub.interface_language_control();
    assert_eq!(
        (control.german_option, control.english_option),
        ("Deutsch".to_string(), "Englisch".to_string())
    );
}

#[test]
fn english_language_control_names_german_and_english() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let control = hub.interface_language_control();
    assert_eq!(
        (control.german_option, control.english_option),
        ("German".to_string(), "English".to_string())
    );
}

#[test]
fn english_rail_names_today_today() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let today = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Today)
        .expect("today rail");
    assert_eq!(today.hover_name, "Today");
}

#[test]
fn english_rail_keeps_the_chats_product_name() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let chats = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Chats)
        .expect("chats rail");
    assert_eq!(chats.hover_name, "Chats");
}

#[test]
fn english_rail_keeps_the_calls_product_name() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let calls = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Calls)
        .expect("calls rail");
    assert_eq!(calls.hover_name, "Calls");
}

#[test]
fn german_settings_rail_says_konten_like_the_settings_page() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(hub.settings_rail_label(), "Konten & Einstellungen");
}

#[test]
fn english_settings_rail_keeps_the_accounts_name() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_rail_label(), "Accounts & Settings");
}

#[test]
fn english_drafts_rail_is_drafts() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        babelfish: xbabel_store::BabelfishConfig {
            enabled: true,
            ..xbabel_store::BabelfishConfig::default()
        },
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let drafts = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Drafts)
        .expect("drafts rail");
    assert_eq!(drafts.hover_name, "Drafts");
}

#[test]
fn changing_interface_language_updates_the_rail_immediately() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("save language");
    let today = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Today)
        .expect("today rail");
    assert_eq!(today.hover_name, "Today");
}

#[test]
fn set_interface_language_is_saved_for_the_next_resolve() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(path.clone()),
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.resolve_interface_language("de");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("save language");
    let saved = xbabel_store::load_config(&path).expect("reload saved choice");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut again = HubController::boot(saved, Box::new(store)).expect("boot again");
    again.resolve_interface_language("de");
    assert_eq!(again.interface_language(), InterfaceLanguage::English);
}

#[test]
fn english_rail_heading_is_areas() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.areas_heading(), "AREAS");
}

#[test]
fn english_code_block_copy_label_reads_copy() {
    let hub = english_hub();
    assert_eq!(hub.code_block_copy_label(), "Copy");
}

#[test]
fn english_calendar_sources_heading_is_plain_words() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.settings_calendar_sources_heading(2),
        "Calendar sources (2)"
    );
}

#[test]
fn english_mail_sources_heading_is_plain_words() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_mail_sources_heading(1), "Mail sources (1)");
}

#[test]
fn english_address_book_sources_heading_is_plain_words() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.settings_address_book_sources_heading(3),
        "Address books (3)"
    );
}

#[test]
fn english_work_quiet_hours_window_reads_work() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_quiet_hours_window(xbabel_core::ContextKind::Work),
        "Work (08-18h)"
    );
}

#[test]
fn english_personal_quiet_hours_window_reads_personal() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_quiet_hours_window(xbabel_core::ContextKind::Personal),
        "Personal (08-22h)"
    );
}

#[test]
fn german_noise_suppression_choices_read_in_german() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        [
            hub.calls_noise_suppression_label(xbabel_core::NoiseSuppression::Low),
            hub.calls_noise_suppression_label(xbabel_core::NoiseSuppression::Off),
        ],
        ["Niedrig (WebRTC NS)", "Aus (Musikmodus)"]
    );
}
