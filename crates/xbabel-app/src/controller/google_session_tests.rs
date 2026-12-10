use super::*;
use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
use xbabel_store::SqliteHubStore;

/// The error the real Google refresh returns when Google refuses the grant.
const REFUSED_GRANT: &str = r#"Google Token-Refresh HTTP 400: {"error":"invalid_grant","error_description":"Token has been expired or revoked."}"#;

/// A Hub with one Google **Account** (`joe@work.example`) and its **CalendarSource** «Arbeit».
fn hub_with_google_account() -> (HubController, CalendarSourceConfig) {
    hub_with_google_grant_granted_at(None)
}

/// Like [`hub_with_google_account`], with the grant time stored in the grant.
fn hub_with_google_grant_granted_at(
    granted_at_epoch_secs: Option<i64>,
) -> (HubController, CalendarSourceConfig) {
    hub_with_google_grant(Some("joe@work.example"), granted_at_epoch_secs)
}

/// A Hub with one Google **Account** named «Google Work», with or without an email.
fn hub_with_google_grant(
    email: Option<&str>,
    granted_at_epoch_secs: Option<i64>,
) -> (HubController, CalendarSourceConfig) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let added = hub
        .add_google_calendar_sources(
            "Google Work".into(),
            email.map(str::to_string),
            ContextKind::Work,
            &GoogleOAuthSecret {
                client_id: "gcal-client-id".into(),
                client_secret: Some("google-client-secret-value".into()),
                refresh_token: "1//original-refresh".into(),
                token_endpoint: None,
                granted_at_epoch_secs,
                scopes: Vec::new(),
            },
            "https://www.googleapis.com/calendar/v3",
            vec![GoogleCalendarInfo {
                id: "primary".into(),
                summary: "Arbeit".into(),
                primary: true,
                writable: true,
                background_color: Some("#4285F4".into()),
            }],
        )
        .expect("google");
    (hub, added[0].clone())
}

fn sync_error(source: &CalendarSourceConfig, message: &str) -> SourceSyncError {
    SourceSyncError {
        source_id: source.id.clone(),
        source_name: source.name.clone(),
        message: message.into(),
    }
}

#[test]
fn refused_google_grant_reads_as_an_expired_sign_in() {
    let (mut hub, source) = hub_with_google_account();
    let error = sync_error(&source, REFUSED_GRANT);
    hub.apply_fetched_sync(Vec::new(), 0, vec![error.clone()], 1_765_000_000)
        .expect("apply");
    assert_eq!(
        hub.sync_error_shown_line(&error),
        "Die Google-Anmeldung von joe@work.example ist abgelaufen. In den Einstellungen meldet «Erneut anmelden» das Konto wieder an."
    );
}

#[test]
fn refused_google_grant_reads_as_an_expired_sign_in_for_an_english_hub() {
    let (mut hub, source) = hub_with_google_account();
    hub.resolve_interface_language("en");
    let error = sync_error(&source, REFUSED_GRANT);
    hub.apply_fetched_sync(Vec::new(), 0, vec![error.clone()], 1_765_000_000)
        .expect("apply");
    assert_eq!(
        hub.sync_error_shown_line(&error),
        "The Google sign-in of joe@work.example has expired. «Sign in again» in Settings signs the Account back in."
    );
}

#[test]
fn expired_google_session_marks_the_account_needs_sign_in() {
    let (mut hub, source) = hub_with_google_account();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("apply");
    hub.select_settings_account(source.account_id.clone());
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        (detail.status, detail.status_text.as_str()),
        (SettingsAccountStatus::Warning, "Anmeldung nötig")
    );
}

#[test]
fn expired_google_session_marks_the_account_needs_sign_in_for_an_english_hub() {
    let (mut hub, source) = hub_with_google_account();
    hub.resolve_interface_language("en");
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("apply");
    hub.select_settings_account(source.account_id.clone());
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        (detail.status, detail.status_text.as_str()),
        (SettingsAccountStatus::Warning, "Needs sign-in")
    );
}

#[test]
fn expired_google_session_banner_shows_the_expired_line() {
    let (mut hub, source) = hub_with_google_account();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("apply");
    hub.select_settings_account(source.account_id.clone());
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        detail.error_banner.as_deref(),
        Some(
            "Die Google-Anmeldung von joe@work.example ist abgelaufen. In den Einstellungen meldet «Erneut anmelden» das Konto wieder an."
        )
    );
}

/// A Google refresh failure that is not a refused grant.
const REFRESH_SERVER_ERROR: &str = r#"Google Token-Refresh HTTP 500: {"error":"internal_failure"}"#;

#[test]
fn other_google_refresh_failure_keeps_its_shown_message() {
    let (mut hub, source) = hub_with_google_account();
    let error = sync_error(&source, REFRESH_SERVER_ERROR);
    hub.apply_fetched_sync(Vec::new(), 0, vec![error.clone()], 1_765_000_000)
        .expect("apply");
    assert_eq!(
        hub.sync_error_shown_line(&error),
        r#"Google Token-Refresh HTTP 500: {"error":"internal_failure"}"#
    );
}

#[test]
fn other_google_refresh_failure_keeps_the_sync_error_status() {
    let (mut hub, source) = hub_with_google_account();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFRESH_SERVER_ERROR)],
        1_765_000_000,
    )
    .expect("apply");
    hub.select_settings_account(source.account_id.clone());
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        (detail.status, detail.status_text.as_str()),
        (SettingsAccountStatus::Error, "Sync-Fehler")
    );
}

#[test]
fn expired_google_session_keeps_the_cached_events_listed() {
    let (mut hub, source) = hub_with_google_account();
    let standup = UnifiedEvent {
        id: "ev-google-standup".into(),
        title: "Standup".into(),
        start_epoch_secs: 1_765_000_000,
        end_epoch_secs: 1_765_001_800,
        source_accounts: vec![source.account_id.clone()],
        source_ids: vec![source.id.clone()],
        ..UnifiedEvent::default()
    };
    hub.apply_fetched_sync(vec![standup], 1, Vec::new(), 1_764_990_000)
        .expect("first sync");
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("refused sync");
    let listed: Vec<&str> = hub
        .visible_events()
        .into_iter()
        .map(|event| event.id.as_str())
        .collect();
    assert_eq!(listed, vec!["ev-google-standup"]);
}

#[test]
fn sync_without_the_refusal_clears_the_needs_sign_in_status() {
    let (mut hub, source) = hub_with_google_account();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("refused sync");
    hub.apply_fetched_sync(Vec::new(), 1, Vec::new(), 1_765_000_300)
        .expect("clean sync");
    hub.select_settings_account(source.account_id.clone());
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        (detail.status, detail.status_text.as_str()),
        (SettingsAccountStatus::Ok, "Bereit")
    );
}

#[test]
fn sync_without_the_refusal_clears_the_expired_line() {
    let (mut hub, source) = hub_with_google_account();
    let refused = sync_error(&source, REFUSED_GRANT);
    hub.apply_fetched_sync(Vec::new(), 0, vec![refused.clone()], 1_765_000_000)
        .expect("refused sync");
    hub.apply_fetched_sync(Vec::new(), 1, Vec::new(), 1_765_000_300)
        .expect("clean sync");
    assert_eq!(
        hub.sync_error_shown_line(&refused),
        hub.settings_shown_message(REFUSED_GRANT)
    );
}

/// Sync time of the refusal in the grant-age tests.
const REFUSED_AT: i64 = 1_765_000_000;
/// Seven days in seconds: Google ends a grant of an OAuth client in «Testing» after it.
const SEVEN_DAYS: i64 = 7 * 24 * 60 * 60;

/// The shown line of a refusal at [`REFUSED_AT`] for a grant granted at `granted_at`.
fn refused_line(granted_at: i64, language: &str) -> String {
    let (mut hub, source) = hub_with_google_grant_granted_at(Some(granted_at));
    hub.resolve_interface_language(language);
    let error = sync_error(&source, REFUSED_GRANT);
    hub.apply_fetched_sync(Vec::new(), 0, vec![error.clone()], REFUSED_AT)
        .expect("apply");
    hub.sync_error_shown_line(&error)
}

#[test]
fn refused_grant_seven_days_old_names_the_testing_status() {
    assert_eq!(
        refused_line(REFUSED_AT - SEVEN_DAYS, "de"),
        "Die Google-Anmeldung von joe@work.example ist abgelaufen. Google beendet Anmeldungen eines OAuth-Clients im Veröffentlichungsstatus «Testing» nach 7 Tagen. Wer die App in der Google Cloud Console veröffentlicht (Google Auth Platform → Audience → Publish app), stoppt das. Danach meldet «Erneut anmelden» in den Einstellungen das Konto einmal wieder an."
    );
}

#[test]
fn refused_grant_seven_days_old_names_the_testing_status_for_an_english_hub() {
    assert_eq!(
        refused_line(REFUSED_AT - SEVEN_DAYS, "en"),
        "The Google sign-in of joe@work.example has expired. Google ends the sign-ins of an OAuth client in the publishing status «Testing» after 7 days. Publishing the app in the Google Cloud Console (Google Auth Platform → Audience → Publish app) stops this. Then «Sign in again» in Settings signs the Account back in once."
    );
}

#[test]
fn refused_grant_under_seven_days_old_reads_as_revoked_access() {
    assert_eq!(
        refused_line(REFUSED_AT - SEVEN_DAYS + 3_600, "de"),
        "Google hat den Zugriff von joe@work.example widerrufen. In den Einstellungen meldet «Erneut anmelden» das Konto wieder an."
    );
}

#[test]
fn refused_grant_under_seven_days_old_reads_as_revoked_access_for_an_english_hub() {
    assert_eq!(
        refused_line(REFUSED_AT - SEVEN_DAYS + 3_600, "en"),
        "Google revoked the access of joe@work.example. «Sign in again» in Settings signs the Account back in."
    );
}

#[test]
fn refused_grant_keeps_the_age_of_its_first_refusal() {
    let granted_at = REFUSED_AT - 2 * 24 * 60 * 60;
    let (mut hub, source) = hub_with_google_grant_granted_at(Some(granted_at));
    let error = sync_error(&source, REFUSED_GRANT);
    hub.apply_fetched_sync(Vec::new(), 0, vec![error.clone()], REFUSED_AT)
        .expect("first refusal");
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![error.clone()],
        granted_at + 8 * 24 * 60 * 60,
    )
    .expect("later refusal");
    assert_eq!(
        hub.sync_error_shown_line(&error),
        "Google hat den Zugriff von joe@work.example widerrufen. In den Einstellungen meldet «Erneut anmelden» das Konto wieder an."
    );
}

/// A Google **Account** signed in again at `REFUSED_AT + 600` while a sync that started at
/// `REFUSED_AT + 300` still held the old grant; that sync then reports the old refusal.
fn hub_with_a_refusal_from_a_sync_started_before_the_sign_in_again() -> (HubController, AccountId) {
    let (mut hub, source) = hub_with_google_account();
    let error = sync_error(&source, REFUSED_GRANT);
    hub.apply_fetched_sync(Vec::new(), 0, vec![error.clone()], REFUSED_AT)
        .expect("first refusal");
    hub.commit_settings_account_google_reauthentication(
        &source.account_id,
        "1//signed-in-again",
        &[],
        REFUSED_AT + 600,
    )
    .expect("sign in again");
    hub.apply_fetched_sync(Vec::new(), 0, vec![error], REFUSED_AT + 300)
        .expect("sync started before the sign-in again");
    (hub, source.account_id)
}

#[test]
fn refusal_from_a_sync_started_before_the_sign_in_again_keeps_the_account_ready() {
    let (mut hub, account_id) = hub_with_a_refusal_from_a_sync_started_before_the_sign_in_again();
    hub.select_settings_account(account_id);
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        (detail.status, detail.status_text.as_str()),
        (SettingsAccountStatus::Ok, "Bereit")
    );
}

#[test]
fn expired_line_names_a_google_account_without_an_email_by_its_name() {
    let (mut hub, source) = hub_with_google_grant(None, None);
    let error = sync_error(&source, REFUSED_GRANT);
    hub.apply_fetched_sync(Vec::new(), 0, vec![error.clone()], 1_765_000_000)
        .expect("apply");
    assert_eq!(
        hub.sync_error_shown_line(&error),
        "Die Google-Anmeldung von Google Work ist abgelaufen. In den Einstellungen meldet «Erneut anmelden» das Konto wieder an."
    );
}

#[test]
fn expired_google_account_has_a_sign_in_offer_with_its_name() {
    let (mut hub, source) = hub_with_google_account();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("apply");
    assert_eq!(
        hub.google_sign_in_offers(),
        vec![GoogleSignInOffer {
            account_id: source.account_id.clone(),
            account_name: "Google Work".into(),
        }]
    );
}

#[test]
fn google_sign_in_offers_follow_the_configuration_order() {
    let (mut hub, work) = hub_with_google_account();
    let home = hub
        .add_google_calendar_sources(
            "Google Home".into(),
            Some("joe@home.example".into()),
            ContextKind::Personal,
            &GoogleOAuthSecret {
                client_id: "gcal-client-id".into(),
                client_secret: None,
                refresh_token: "1//home-refresh".into(),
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
        .expect("google home")[0]
        .clone();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![
            sync_error(&home, REFUSED_GRANT),
            sync_error(&work, REFUSED_GRANT),
        ],
        1_765_000_000,
    )
    .expect("apply");
    let names: Vec<String> = hub
        .google_sign_in_offers()
        .into_iter()
        .map(|offer| offer.account_name)
        .collect();
    assert_eq!(names, ["Google Work", "Google Home"]);
}

#[test]
fn google_account_with_another_sync_error_has_no_sign_in_offer() {
    let (mut hub, source) = hub_with_google_account();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, "Google Calendar HTTP 503")],
        1_765_000_000,
    )
    .expect("apply");
    assert!(hub.google_sign_in_offers().is_empty());
}

#[test]
fn google_account_signed_in_again_has_no_sign_in_offer() {
    let (mut hub, source) = hub_with_google_account();
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("apply");
    hub.commit_settings_account_google_reauthentication(
        &source.account_id,
        "1//renewed-refresh",
        &[],
        1_765_000_100,
    )
    .expect("sign in again");
    assert!(hub.google_sign_in_offers().is_empty());
}

#[test]
fn expired_google_account_card_offers_the_sign_in() {
    let (mut hub, source) = hub_with_google_account();
    assert!(!hub.offers_google_sign_in(&source.account_id));
    hub.apply_fetched_sync(
        Vec::new(),
        0,
        vec![sync_error(&source, REFUSED_GRANT)],
        1_765_000_000,
    )
    .expect("apply");
    assert!(hub.offers_google_sign_in(&source.account_id));
}
