//! The **Settings** page shell files draw the controls and view data the Hub hands them.
//! Source scans: whitespace is dropped first, so rustfmt line breaks do not matter.

use super::*;

const PAGES: &str = include_str!("../../ui_settings/pages.rs");
const SWITCH: &str = include_str!("../../ui_calendar/switch.rs");
const BACKUP: &str = include_str!("../../ui_settings/backup.rs");
const STUDIO: &str = include_str!("../../ui_settings/studio.rs");
const STUDIO_CARDS: &str = include_str!("../../ui_settings/studio_cards.rs");
const ONBOARDING: &str = include_str!("../../ui_settings/onboarding.rs");
const CONNECT_INPUTS: &str = include_str!("../../ui_settings/connect_inputs.rs");
const ACCOUNTS: &str = include_str!("../../ui_settings/accounts.rs");
const LEFT_COLUMN: &str = include_str!("../../ui_calendar/left_column.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn on_off_rows_on_the_settings_pages_draw_the_shared_switch() {
    assert!(calls(PAGES, "self.obsidian_switch((id, 0usize), enabled,"));
}

#[test]
fn transcription_per_account_rows_draw_the_shared_switch() {
    assert!(calls(
        PAGES,
        "self.obsidian_switch((\"transcription-account\", index), allowed,"
    ));
}

#[test]
fn babelfish_opt_in_draws_the_shared_switch() {
    assert!(calls(
        STUDIO_CARDS,
        "self.obsidian_switch(\"babelfish-toggle\", babelfish_enabled,"
    ));
}

#[test]
fn connected_chat_accounts_draw_the_shared_switch() {
    assert!(calls(
        STUDIO,
        "self.obsidian_switch((\"chat-toggle\", idx), enabled,"
    ));
}

#[test]
fn shared_switch_draws_its_focus_ring_under_keyboard_focus() {
    assert!(calls(
        SWITCH,
        "surface::switch_paint(state, surface::ControlInteraction::Focus)"
    ));
    assert!(calls(SWITCH, ".focus_visible(move |s|"));
}

#[test]
fn device_check_and_refresh_devices_draw_as_buttons() {
    assert!(calls(
        PAGES,
        "self.settings_action_button(\"hub-device-check\", button_label,"
    ));
    assert!(calls(
        PAGES,
        "self.settings_action_button(\"hub-call-devices-refresh\", refresh,"
    ));
}

#[test]
fn settings_detail_column_fills_up_to_the_card_measure() {
    assert!(calls(
        STUDIO,
        "let card_measure = surface::settings_card_measure();"
    ));
    assert!(calls(
        STUDIO,
        ".max_w(surface::shell_geometry_px(card_measure.max_measure_px))"
    ));
}

#[test]
fn settings_page_cards_fill_the_measured_column() {
    assert!(calls(
        PAGES,
        "fn settings_page_card(&self) -> Div { v_flex() .w_full()"
    ));
    let compact: String = PAGES.split_whitespace().collect();
    assert_eq!(compact.matches("self.settings_page_card()").count(), 5);
}

#[test]
fn babelfish_target_draws_the_interface_language_choice() {
    assert!(calls(
        STUDIO_CARDS,
        "self.hub.babelfish_translate_target_choices()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        "this.hub.set_babelfish_translate_target(language)"
    ));
}

#[test]
fn backup_page_labels_use_the_shared_label_step() {
    assert!(calls(
        STUDIO,
        "self.hub_backup_page(identified, &filled_gold, cx)"
    ));
    for field in [
        "HubBackupName",
        "HubBackupPassphrase",
        "HubBackupPassphraseAgain",
        "HubBackupPath",
    ] {
        assert!(
            calls(
                BACKUP,
                &format!("self.hub_backup_field_label(identified, SettingsField::{field}")
            ),
            "{field}"
        );
    }
    assert!(calls(
        BACKUP,
        ".text_size(px(f32::from(self.step_size(surface::ShellStep::Meta))))"
    ));
}

#[test]
fn storage_line_draws_from_the_hub_on_the_backup_page() {
    assert!(calls(
        BACKUP,
        "self.hub.settings_storage_line(&self.paths.config_file, &self.paths.sqlite_db)"
    ));
}

#[test]
fn work_quiet_hours_row_draws_the_shared_switch_with_the_hub_window() {
    assert!(calls(
        STUDIO_CARDS,
        "self.obsidian_switch(\"qh-work-toggle\", work_qh.enabled, work_window,"
    ));
    assert!(calls(
        STUDIO_CARDS,
        "self.hub.settings_quiet_hours_window(ContextKind::Work)"
    ));
}

#[test]
fn personal_quiet_hours_row_draws_the_shared_switch_with_the_hub_window() {
    assert!(calls(
        STUDIO_CARDS,
        "self.obsidian_switch(\"qh-pers-toggle\", pers_qh.enabled, personal_window,"
    ));
    assert!(calls(
        STUDIO_CARDS,
        "self.hub.settings_quiet_hours_window(ContextKind::Personal)"
    ));
}

#[test]
fn all_calendars_rows_draw_the_shared_switch() {
    assert!(calls(
        STUDIO,
        "self.obsidian_switch((\"src-toggle\", idx), src.enabled, src.name.clone(),"
    ));
}

#[test]
fn account_card_calendar_rows_draw_the_shared_switch() {
    assert!(calls(
        ACCOUNTS,
        "self.obsidian_switch((\"detail-src-toggle\", idx), source.enabled, source.name.clone(),"
    ));
}

#[test]
fn account_card_draws_each_capability_as_a_chip() {
    assert!(calls(
        ACCOUNTS,
        ".children(detail.capability_tags.iter().map(|tag| self.account_capability_chip(tag)"
    ));
}

#[test]
fn account_card_server_url_stays_on_one_truncated_line() {
    assert!(calls(
        ACCOUNTS,
        ".id(\"settings-account-identity\") .w_full() .min_w_0() .truncate()"
    ));
}

#[test]
fn account_list_row_identity_stays_on_one_truncated_line() {
    assert!(calls(
        ACCOUNTS,
        ".min_w_0() .truncate() .font_family(meta.family) .font_weight(FontWeight(f32::from(meta.weight))) .text_size(px(f32::from(meta.size_px))) .text_color(Self::settings_rgba(meta.color)) .child(account.identity.clone())"
    ));
}

#[test]
fn all_calendars_card_draws_its_hub_heading() {
    assert!(calls(
        STUDIO,
        ".child(self.hub.settings_field_label(SettingsField::AccountRemove)"
    ));
}

#[test]
fn account_card_and_calendar_left_column_draw_the_same_calendar_sources_heading() {
    assert!(calls(
        ACCOUNTS,
        ".settings_calendar_sources_heading(detail.calendar_sources.len()"
    ));
    assert!(calls(
        LEFT_COLUMN,
        ".settings_calendar_sources_heading(stage.sources.len()"
    ));
}

#[test]
fn account_detail_draws_the_hub_subtitle() {
    assert!(calls(ACCOUNTS, ".child(detail.subtitle())"));
}

#[test]
fn teams_sessions_row_draws_the_hub_label() {
    assert!(calls(
        STUDIO,
        ".child(self.hub.settings_teams_session_label(&spec.account_id, &mode_txt))"
    ));
}

#[test]
fn account_card_draws_the_hub_error_sentence() {
    assert!(calls(
        ACCOUNTS,
        "if let Some(banner) = detail.error_banner.clone()"
    ));
    assert!(calls(
        ACCOUNTS,
        ".child(div().flex_1().min_w_0().child(banner"
    ));
}

#[test]
fn teams_sessions_row_draws_the_hub_stop_verb() {
    assert!(calls(
        STUDIO,
        "(\"teams-stop\", idx), self.hub.settings_stop_action(),"
    ));
}

#[test]
fn teams_sessions_row_draws_the_hub_status_sentence() {
    assert!(calls(
        STUDIO,
        "let mode_txt = self.hub.teams_session_state(&spec.account_id);"
    ));
}

#[test]
fn settings_heading_and_navigation_draw_the_hub_area_names() {
    assert!(calls(STUDIO, "for entry in self.hub.settings_areas() {"));
    assert!(calls(
        STUDIO,
        ".find(|entry| entry.area == selected) .map(|entry| entry.name)"
    ));
    assert!(calls(
        STUDIO,
        ".child(self.settings_page_header(selected_name))"
    ));
}

#[test]
fn teams_sessions_row_wraps_its_actions_below_the_label() {
    assert!(calls(
        STUDIO,
        "v_flex() .gap_2() .p_2() .rounded_md() .bg(Self::settings_rgba(surface::settings_card())) .child( v_flex() .gap_1()"
    ));
    assert!(calls(
        STUDIO,
        ".child( h_flex() .flex_wrap() .gap_2() .items_center() .child(self.settings_action_button( (\"teams-vis\", idx),"
    ));
}

#[test]
fn settings_connect_form_paints_the_catalog_field_list() {
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(calls(STUDIO_CARDS, ".child(field.label.clone())"));
}

#[test]
fn settings_connect_catalog_paints_the_five_groups_and_selected_group_tiles() {
    assert!(calls(
        STUDIO_CARDS,
        "self.hub.settings_onboarding_catalog_groups()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        "self.hub.settings_onboarding_catalog_tiles()"
    ));
    assert!(calls(STUDIO_CARDS, "this.hub.select_onboarding_group("));
}

#[test]
fn settings_account_list_stays_grouped_by_work_and_personal() {
    assert!(calls(ACCOUNTS, "self.hub.settings_account_groups()"));
    assert!(calls(
        ACCOUNTS,
        "self.hub.settings_account_group_heading(group.context)"
    ));
}

#[test]
fn other_settings_areas_keep_todays_studio_pages() {
    assert!(calls(
        STUDIO,
        "self.hub.settings_page_shape(SettingsArea::Devices)"
    ));
    assert!(calls(
        STUDIO,
        "self.hub.settings_page_shape(SettingsArea::Notifications)"
    ));
    assert!(calls(
        STUDIO,
        "self.hub.settings_page_shape(SettingsArea::Startup)"
    ));
    assert!(calls(
        STUDIO,
        "self.hub.settings_page_shape(SettingsArea::Sync)"
    ));
    assert!(calls(
        STUDIO,
        "self.hub.settings_page_shape(SettingsArea::NewsFeeds)"
    ));
    assert!(calls(
        STUDIO,
        "self.render_settings_hub_cards(&filled_gold, cx)"
    ));
    assert!(calls(
        STUDIO,
        "self.render_settings_babelfish_card(&filled_gold, cx)"
    ));
    assert!(calls(STUDIO, "self.news_feeds_page(identified, cx)"));
    assert!(calls(STUDIO, "self.transcription_page(identified, cx)"));
    assert!(calls(
        STUDIO,
        "self.hub_backup_page(identified, &filled_gold, cx)"
    ));
}

#[test]
fn choosing_another_provider_tile_clears_the_painted_connect_inputs() {
    assert!(calls(
        STUDIO_CARDS,
        "this.hub.select_onboarding_provider(kind)"
    ));
    assert!(calls(
        CONNECT_INPUTS,
        "self.hub.settings_onboarding_connect_field_value(id)"
    ));
}

#[test]
fn settings_connect_submit_treats_placeholder_values_as_empty() {
    assert!(calls(
        ONBOARDING,
        "self.hub.settings_onboarding_submitted_field_value( OnboardingConnectFieldId::Url,"
    ));
}

#[test]
fn slack_settings_shell_paints_no_url_input() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);
    assert!(
        !hub.settings_onboarding_form()
            .fields
            .iter()
            .any(|field| field.id == OnboardingConnectFieldId::Url)
    );
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        "OnboardingConnectFieldId::Url => Input::new(&self.onboarding_inputs.url)"
    ));
    let compact: String = STUDIO_CARDS.split_whitespace().collect();
    assert!(!compact.contains("settings_slack_oauth_url_label"));
}

#[test]
fn leftover_apple_icloud_address_is_absent_after_switching_to_slack() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::AppleIcloud);
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);

    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url),
        ""
    );
    assert!(
        !hub.settings_onboarding_form()
            .fields
            .iter()
            .any(|field| field.id == OnboardingConnectFieldId::Url)
    );
    assert!(calls(
        STUDIO_CARDS,
        "this.hub.select_onboarding_provider(kind)"
    ));
}

#[test]
fn successful_slack_paste_returns_to_that_account_card() {
    assert!(calls(
        include_str!("../../hub_tick.rs"),
        "self.hub.take_slack_user_token_paste()"
    ));
    assert!(calls(
        include_str!("../../hub_tick.rs"),
        "self.show_connected_slack_account(&slack_id, &label)"
    ));
    assert!(calls(
        ONBOARDING,
        "self.hub.select_settings_account(account_id)"
    ));
}

#[test]
fn slack_settings_shell_requires_optional_label_and_secret() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);
    let form = hub.settings_onboarding_form();
    assert!(
        form.fields
            .iter()
            .any(|field| field.id == OnboardingConnectFieldId::Name)
    );
    assert!(
        form.fields
            .iter()
            .any(|field| field.id == OnboardingConnectFieldId::Secret)
    );
    assert!(
        !form
            .fields
            .iter()
            .any(|field| field.id == OnboardingConnectFieldId::Username)
    );
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
}

#[test]
fn slack_settings_shell_connect_control_reads_connect() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);
    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Verbinden"
    );
    hub.resolve_interface_language("en");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);
    assert_eq!(
        hub.settings_onboarding_form().primary_commit_label,
        "Connect"
    );
    assert!(calls(
        STUDIO_CARDS,
        "let commit_label = onboarding_form.primary_commit_label.clone()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        "self.settings_action_button( \"onb-submit\", commit_label.clone(),"
    ));
}

#[test]
fn slack_settings_shell_hint_names_required_user_scopes() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Slack);
    for language in [
        xbabel_core::InterfaceLanguage::German,
        xbabel_core::InterfaceLanguage::English,
    ] {
        hub.set_interface_language(language).expect("language");
        let hint = hub.settings_onboarding_form().security_hint;
        for scope in xbabel_slack::SLACK_USER_SCOPES.split(',') {
            assert!(hint.contains(scope), "hint missing {scope}: {hint}");
        }
    }
    assert!(calls(
        STUDIO_CARDS,
        "let hint = onboarding_form.security_hint.clone()"
    ));
    assert!(calls(STUDIO_CARDS, ".child(hint)"));
}

#[test]
fn slack_settings_shell_paints_browser_sign_in_only_when_hub_offers_it() {
    assert!(calls(
        STUDIO_CARDS,
        "self.hub.settings_onboarding_slack_browser_sign_in_offered()"
    ));
    assert!(calls(ONBOARDING, "self.hub.begin_slack_browser_sign_in("));
}

#[test]
fn slack_onboarding_shell_does_not_start_oauth_from_a_typed_url() {
    assert!(!calls(
        ONBOARDING,
        "self.hub.slack_settings_url_starts_oauth(&raw_url)"
    ));
    assert!(calls(ONBOARDING, "self.hub.begin_slack_user_token_paste("));
}

#[test]
fn slack_onboarding_paste_probes_auth_test_in_the_background() {
    assert!(calls(ONBOARDING, "self.hub.begin_slack_user_token_paste("));
    assert!(calls(
        include_str!("../../hub_tick.rs"),
        "self.hub.take_slack_user_token_paste()"
    ));
}

#[test]
fn slack_settings_shell_shows_the_token_type_sentence_when_connect_fails() {
    assert!(calls(
        ONBOARDING,
        "self.hub.settings_slack_token_type_refused()"
    ));
    assert!(calls(
        include_str!("../../hub_tick.rs"),
        "self.show_slack_failure(&err.to_string(), &[])"
    ));
    assert!(calls(
        ACCOUNTS,
        "self.hub.settings_reauthentication_failure(&err.to_string())"
    ));
}

#[test]
fn slack_settings_connect_failure_display_shows_the_english_token_type_sentence() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    assert_eq!(
        hub.settings_connect_failure(
            OnboardingProviderKind::Slack,
            "Slack Session needs a classic user token",
            &[]
        ),
        "Slack needs a classic user token."
    );
}

#[test]
fn slack_settings_reauth_failure_display_shows_the_english_token_type_sentence() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    assert_eq!(
        hub.settings_shown_message("Slack Session needs a classic user token"),
        "Slack needs a classic user token."
    );
}

#[test]
fn teams_session_notices_on_the_accounts_page_come_from_the_hub_catalog() {
    assert!(calls(
        STUDIO,
        "Some(TeamsLaunchMode::Visible) => { this.hub.settings_teams_window_shown() }"
    ));
    assert!(calls(
        STUDIO,
        "_ => this.hub.settings_teams_window_failed(),"
    ));
    assert!(calls(
        STUDIO,
        "Some(onboarding_notice(this.hub.settings_teams_session_stopped(), false));"
    ));
}

#[test]
fn matrix_settings_shell_paints_five_fields_and_no_color_dots() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::Matrix);
    let form = hub.settings_onboarding_form();
    let ids: Vec<_> = form.fields.iter().map(|field| field.id).collect();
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
    assert!(!form.show_connect_color);
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        "OnboardingConnectFieldId::DeviceId => Input::new(&self.onboarding_inputs.device_id)"
    ));
    assert!(calls(
        STUDIO_CARDS,
        ".when(onboarding_form.show_connect_color, |row|"
    ));
}

#[test]
fn successful_matrix_connect_returns_to_that_account_card() {
    assert!(calls(
        ONBOARDING,
        "self.hub.connect_matrix_from_onboarding(self.onboarding_context)"
    ));
    assert!(calls(
        ONBOARDING,
        "self.hub.select_settings_account(account_id)"
    ));
}

#[test]
fn talk_settings_shell_paints_talk_fields_and_no_color_dots() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::NextcloudTalk);
    let form = hub.settings_onboarding_form();
    let ids: Vec<_> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(
        ids,
        vec![
            OnboardingConnectFieldId::Name,
            OnboardingConnectFieldId::Url,
            OnboardingConnectFieldId::Username,
            OnboardingConnectFieldId::Secret,
        ]
    );
    assert!(!form.show_connect_color);
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        ".when(onboarding_form.show_connect_color, |row|"
    ));
}

#[test]
fn teams_org_settings_shell_paints_only_the_hub_name_and_no_color_dots() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsOrg);
    let form = hub.settings_onboarding_form();
    let ids: Vec<_> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(ids, vec![OnboardingConnectFieldId::Name]);
    assert!(!form.show_connect_color);
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        ".when(onboarding_form.show_connect_color, |row|"
    ));
}

#[test]
fn teams_personal_settings_shell_paints_only_the_hub_name_and_no_color_dots() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::TeamsPersonal);
    let form = hub.settings_onboarding_form();
    let ids: Vec<_> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(ids, vec![OnboardingConnectFieldId::Name]);
    assert!(!form.show_connect_color);
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        ".when(onboarding_form.show_connect_color, |row|"
    ));
}

#[test]
fn plugin_settings_shell_paints_plugin_fields_and_no_color_dots() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);
    let form = hub.settings_onboarding_form();
    let ids: Vec<_> = form.fields.iter().map(|field| field.id).collect();
    assert_eq!(
        ids,
        vec![
            OnboardingConnectFieldId::Name,
            OnboardingConnectFieldId::Url,
            OnboardingConnectFieldId::Username,
        ]
    );
    assert!(!form.show_connect_color);
    assert!(calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(calls(
        STUDIO_CARDS,
        ".when(onboarding_form.show_connect_color, |row|"
    ));
}

#[test]
fn successful_talk_connect_returns_to_that_account_card() {
    assert!(calls(
        ONBOARDING,
        "self.hub.connect_talk_from_onboarding(self.onboarding_context)"
    ));
    assert!(calls(
        ONBOARDING,
        "self.hub.select_settings_account(account_id)"
    ));
}

#[test]
fn successful_plugin_connect_returns_to_that_account_card() {
    assert!(calls(
        ONBOARDING,
        "self.hub.connect_plugin_from_onboarding(self.onboarding_context)"
    ));
    assert!(calls(
        ONBOARDING,
        "self.hub.select_settings_account(account_id)"
    ));
}

#[test]
fn successful_teams_connect_still_opens_teams_sign_in() {
    assert!(calls(
        ONBOARDING,
        "self.launch_teams_session(&spec, TeamsLaunchMode::Visible)"
    ));
}

#[test]
fn successful_teams_connect_returns_to_that_account_card() {
    assert!(calls(
        ONBOARDING,
        "self.hub.select_settings_account(spec.account_id.clone())"
    ));
}

#[test]
fn teams_tile_select_applies_the_catalog_connect_context() {
    assert!(calls(
        CONNECT_INPUTS,
        "if let Some(context) = form.connect_context { self.onboarding_context = context; }"
    ));
}

#[test]
fn empty_hub_boots_teams_org_connect_in_work() {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(
        hub.settings_onboarding_form().kind,
        OnboardingProviderKind::TeamsOrg
    );
    assert!(calls(
        include_str!("../../main.rs"),
        "onboarding_context: ContextKind::Work"
    ));
}

#[test]
fn settings_startup_page_paints_the_launch_section_control_from_main_rs() {
    const MAIN: &str = include_str!("../../main.rs");
    const CENTER: &str = include_str!("../../ui_calendar/center.rs");

    assert!(calls(MAIN, ".child(self.render_center(cx))"));
    assert!(calls(
        CENTER,
        "HubSection::Settings => self.render_settings(cx).into_any_element()"
    ));
    assert!(calls(STUDIO, "el.child(self.startup_page(identified, cx))"));
    assert!(calls(PAGES, "pub(super) fn startup_page("));
    assert!(calls(PAGES, "\"startup-section\""));
    assert!(calls(PAGES, "this.hub.set_hub_launch_section(section)"));
}
