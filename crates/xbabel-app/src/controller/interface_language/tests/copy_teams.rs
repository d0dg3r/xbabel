use super::*;

#[test]
fn english_cdp_error_object_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_cdp_error_object("denied"), "CDP error: denied");
}

#[test]
fn english_stage_mute_without_a_stage_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_stage_mute_without_stage(),
        "No open meeting window to mute"
    );
}

#[test]
fn german_stage_mute_without_a_stage_names_the_gap() {
    let hub = german_hub();
    assert_eq!(
        hub.settings_stage_mute_without_stage(),
        "Kein offenes Meeting-Fenster zum Stummschalten"
    );
}

#[test]
fn english_stage_profile_dir_error_names_the_path() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_stage_profile_dir_failed("/tmp/stage", "denied"),
        "Could not create stage profile directory '/tmp/stage': denied"
    );
}

#[test]
fn english_stage_native_call_names_the_limit() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_stage_native_call_unsupported(),
        "SIP calls do not open in the meeting window yet"
    );
}

#[test]
fn german_stage_native_call_names_the_limit() {
    let hub = german_hub();
    assert_eq!(
        hub.settings_stage_native_call_unsupported(),
        "SIP-Anrufe öffnen sich noch nicht im Meeting-Fenster"
    );
}

#[test]
fn english_stage_chromium_binary_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_stage_chromium_binary_missing(),
        "No Chromium/Chrome binary found (/usr/bin/chromium, google-chrome)"
    );
}

#[test]
fn english_stage_borrowed_session_names_the_limit() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_stage_borrowed_session_unsupported(),
        "The running session cannot be shown in the meeting window"
    );
}

#[test]
fn german_stage_borrowed_session_names_the_limit() {
    let hub = german_hub();
    assert_eq!(
        hub.settings_stage_borrowed_session_unsupported(),
        "Die laufende Session kann nicht im Meeting-Fenster gezeigt werden"
    );
}

#[test]
fn english_cdp_page_target_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_cdp_page_target_missing(),
        "no CDP page target found"
    );
}

#[test]
fn english_cdp_page_target_pending_names_the_wait() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_cdp_page_target_pending(),
        "CDP has no page target yet"
    );
}

#[test]
fn english_teams_command_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_teams_command_failed(), "Teams command failed");
}

#[test]
fn english_teams_call_status_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_call_status_missing(),
        "Teams call status is missing"
    );
}

#[test]
fn english_teams_call_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_teams_call_failed(), "Teams call failed");
}

#[test]
fn english_teams_presence_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_presence_missing(),
        "Teams presence is missing"
    );
}

#[test]
fn english_teams_page_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_page_not_ready(),
        "Teams page is not ready"
    );
}

#[test]
fn english_teams_profile_directory_error_names_the_path() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_profile_dir_create_failed("/tmp/org", "denied"),
        "Could not create Teams profile directory '/tmp/org': denied"
    );
}

#[test]
fn english_teams_binary_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_binary_missing(),
        "No Chromium/Chrome binary found for the Teams session"
    );
}

#[test]
fn english_teams_browser_target_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_browser_target_missing(),
        "No active Teams browser target found"
    );
}

#[test]
fn english_shown_message_turns_the_german_teams_target_sentence_into_the_catalog() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_shown_message("Kein aktives Teams-Browser-Target gefunden"),
        "No active Teams browser target found"
    );
}

#[test]
fn english_visible_failure_hides_the_german_missing_teams_session_sentence() {
    let hub = english_hub();
    assert_eq!(
        hub.visible_failure("Keine laufende Teams-Session für acc-1"),
        "Error: No running Teams Session for acc-1"
    );
}

#[test]
fn english_teams_session_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(hub.settings_teams_session_missing(), "No Teams session");
}

#[test]
fn english_teams_account_lookup_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_account_missing(),
        "Teams account not found"
    );
}

#[test]
fn english_teams_profile_entry_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_entry_failed("denied"),
        "Could not read the Teams profile: denied"
    );
}

#[test]
fn english_teams_profile_read_error_names_the_profile() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_read_failed("org/Local State", "denied"),
        "Could not read Teams profile 'org/Local State': denied"
    );
}

#[test]
fn english_teams_profile_write_error_names_the_profile() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_write_failed("org/Local State", "denied"),
        "Could not write Teams profile 'org/Local State': denied"
    );
}

#[test]
fn english_teams_profile_create_error_names_the_profile() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_create_failed("org", "denied"),
        "Could not create Teams profile 'org': denied"
    );
}

#[test]
fn english_teams_profile_replace_error_names_the_profile() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_replace_failed("org", "denied"),
        "Could not replace Teams profile 'org': denied"
    );
}

#[test]
fn english_teams_profile_remove_error_names_the_profile() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_remove_failed("org", "denied"),
        "Could not remove Teams profile 'org': denied"
    );
}

#[test]
fn english_teams_personal_preset_says_teams_personal() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.teams_account_preset(TeamsAccountKind::Personal),
        "Teams Personal"
    );
}

#[test]
fn english_stage_notice_says_notice() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.visible_notice("Teams failed to start"),
        "Notice: Teams failed to start"
    );
}

#[test]
fn english_devtools_pipe_errors_are_translated() {
    let hub = english_hub();
    for (german, english) in [
        (
            "DevTools-Pipe geschlossen",
            "The browser's DevTools pipe is closed",
        ),
        (
            "DevTools-Pipe nicht verbunden",
            "The browser's DevTools pipe is not connected",
        ),
        (
            "CDP-Ziel ist keine DevTools-Pipe",
            "The CDP target is not on a DevTools pipe",
        ),
        (
            "CDP Target.attachToTarget ohne sessionId",
            "CDP Target.attachToTarget returned no session",
        ),
        (
            "CDP Page.navigate: keine Antwort",
            "CDP Page.navigate: no answer",
        ),
    ] {
        assert_eq!(hub.settings_shown_message(german), english);
    }
}
