use super::*;

#[test]
fn english_google_token_exchange_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_token_exchange_http_failed("denied"),
        "Google token exchange HTTP failed: denied"
    );
}

#[test]
fn english_google_token_response_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_token_response_read_failed("eof"),
        "Could not read the Google token response: eof"
    );
}

#[test]
fn english_google_token_exchange_status_keeps_the_response() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_token_exchange_http_status("400", "invalid_grant"),
        "Google token exchange HTTP 400: invalid_grant"
    );
}

#[test]
fn english_google_token_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_token_json_invalid("eof"),
        "Google token JSON is invalid: eof"
    );
}

#[test]
fn english_google_access_token_refresh_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_access_token_refresh_http_failed("denied"),
        "Google access token refresh HTTP failed: denied"
    );
}

#[test]
fn english_google_refresh_response_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_refresh_response_read_failed("eof"),
        "Could not read the Google refresh response: eof"
    );
}

#[test]
fn english_google_token_refresh_status_keeps_the_response() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_token_refresh_http_status("401", "invalid_token"),
        "Google token refresh HTTP 401: invalid_token"
    );
}

#[test]
fn english_google_refresh_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_refresh_json_invalid("eof"),
        "Google refresh JSON is invalid: eof"
    );
}

#[test]
fn english_google_calendar_list_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_calendar_list_http_failed("denied"),
        "Google CalendarList HTTP failed: denied"
    );
}

#[test]
fn english_google_calendar_list_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_calendar_list_read_failed("eof"),
        "Could not read the Google CalendarList: eof"
    );
}

#[test]
fn english_google_calendar_list_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_calendar_list_http_status("403", "forbidden: scope"),
        "Google CalendarList HTTP 403: forbidden: scope"
    );
}

#[test]
fn english_google_calendar_list_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_calendar_list_json_invalid("eof"),
        "Google CalendarList JSON is invalid: eof"
    );
}

#[test]
fn english_google_events_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_events_url_invalid("empty host"),
        "Google events URL is invalid: empty host"
    );
}

#[test]
fn english_google_events_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_events_http_failed("denied"),
        "Google events HTTP failed: denied"
    );
}

#[test]
fn english_google_events_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_events_read_failed("eof"),
        "Could not read the Google events: eof"
    );
}

#[test]
fn english_google_events_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_events_http_status("404", "missing: id"),
        "Google events HTTP 404: missing: id"
    );
}

#[test]
fn english_google_events_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_events_json_invalid("eof"),
        "Google events JSON is invalid: eof"
    );
}

#[test]
fn english_google_event_write_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_event_write_http_failed("denied"),
        "Google event write HTTP failed: denied"
    );
}

#[test]
fn english_google_event_write_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_event_write_read_failed("eof"),
        "Could not read the Google event write: eof"
    );
}

#[test]
fn english_google_event_write_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_event_write_http_status("409", "conflict: etag"),
        "Google event write HTTP 409: conflict: etag"
    );
}

#[test]
fn english_google_event_write_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_event_write_json_invalid("eof"),
        "Google event write JSON is invalid: eof"
    );
}

#[test]
fn english_google_rsvp_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_rsvp_http_failed("denied"),
        "Google RSVP HTTP failed: denied"
    );
}

#[test]
fn english_google_rsvp_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_rsvp_http_status("412", "precondition: etag"),
        "Google RSVP HTTP 412: precondition: etag"
    );
}

#[test]
fn english_google_oauth_connected_page_names_the_window() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_oauth_connected_page(),
        "Google Calendar is connected. This window can be closed."
    );
}

#[test]
fn english_slack_oauth_connected_page_does_not_name_google_calendar() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_connected_page(),
        "Slack is connected. This window can be closed."
    );
}

#[test]
fn german_slack_oauth_connected_page_names_slack() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_slack_oauth_connected_page(),
        "Slack verbunden. Dieses Fenster kann geschlossen werden."
    );
}

#[test]
fn english_google_oauth_failed_page_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_oauth_failed_page(),
        "Google OAuth failed."
    );
}

#[test]
fn english_slack_oauth_failed_page_names_slack() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_failed_page(),
        "Slack OAuth failed."
    );
}

#[test]
fn german_slack_oauth_failed_page_names_slack() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_slack_oauth_failed_page(),
        "Slack OAuth fehlgeschlagen."
    );
}

#[test]
fn english_oauth_callback_missing_code_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_callback_missing_code(),
        "OAuth callback contains no authorization code"
    );
}

#[test]
fn english_google_oauth_timeout_names_the_wait() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_oauth_timeout(),
        "Timed out waiting for the Google OAuth callback"
    );
}

#[test]
fn english_calendar_source_not_google_api_names_the_source() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_calendar_source_not_google_api("Feiertage"),
        "Calendar source 'Feiertage' is not a writable Google calendar"
    );
}

#[test]
fn german_calendar_source_not_google_api_names_the_source() {
    let hub = german_hub();
    assert_eq!(
        hub.settings_calendar_source_not_google_api("Feiertage"),
        "Kalenderquelle 'Feiertage' ist kein beschreibbarer Google-Kalender"
    );
}

#[test]
fn english_google_calendar_source_url_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_calendar_source_url_invalid("not a url"),
        "Google Calendar source URL 'not a url' is invalid"
    );
}

#[test]
fn english_google_oauth_credential_missing_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_oauth_credential_missing("acc-1"),
        "missing Google OAuth credential in keyring for acc-1"
    );
}

#[test]
fn english_google_oauth_secret_invalid_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_oauth_secret_invalid("eof"),
        "Google OAuth secret is invalid: eof"
    );
}

#[test]
fn english_gmail_list_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_list_url_invalid("denied"),
        "gmail list URL invalid: denied"
    );
}

#[test]
fn english_gmail_list_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_list_http_failed("denied"),
        "Gmail list HTTP failed: denied"
    );
}

#[test]
fn english_gmail_list_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_list_read_failed("denied"),
        "Gmail list read failed: denied"
    );
}

#[test]
fn english_gmail_list_http_status_keeps_the_status() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_list_http_status("401", "nope"),
        "Could not load Gmail (HTTP 401)"
    );
}

#[test]
fn german_gmail_list_http_status_keeps_the_status() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_gmail_list_http_status("401", "nope"),
        "Gmail laden fehlgeschlagen (HTTP 401)"
    );
}

#[test]
fn english_gmail_list_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_list_json_invalid("denied"),
        "Gmail list JSON invalid: denied"
    );
}

#[test]
fn english_gmail_meta_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_meta_http_failed("denied"),
        "Gmail meta HTTP failed: denied"
    );
}

#[test]
fn english_gmail_meta_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_meta_read_failed("denied"),
        "Gmail meta read failed: denied"
    );
}

#[test]
fn english_gmail_meta_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_meta_http_status("401", "nope"),
        "Gmail meta HTTP 401: nope"
    );
}

#[test]
fn english_gmail_meta_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_meta_json_invalid("denied"),
        "Gmail meta JSON invalid: denied"
    );
}

#[test]
fn english_gmail_body_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_body_http_failed("denied"),
        "Gmail body HTTP failed: denied"
    );
}

#[test]
fn english_gmail_body_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_body_read_failed("denied"),
        "Gmail body read failed: denied"
    );
}

#[test]
fn english_gmail_body_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_gmail_body_json_invalid("denied"),
        "Gmail body JSON invalid: denied"
    );
}

#[test]
fn english_mail_google_token_missing_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_mail_google_token_missing(),
        "missing Google access token"
    );
}

#[test]
fn english_slack_oauth_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_http_status("401", "nope"),
        "slack oauth HTTP 401: nope"
    );
}

#[test]
fn english_slack_oauth_body_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_body_failed("denied"),
        "slack oauth body: denied"
    );
}

#[test]
fn english_slack_oauth_client_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_client_failed("denied"),
        "slack oauth client: denied"
    );
}

#[test]
fn english_slack_oauth_exchange_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_exchange_failed("denied"),
        "slack oauth exchange: denied"
    );
}

#[test]
fn english_slack_oauth_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_json_failed("denied"),
        "slack oauth json: denied"
    );
}

#[test]
fn english_slack_oauth_token_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_token_missing(),
        "slack oauth missing access_token"
    );
}

#[test]
fn english_slack_oauth_user_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_user_missing(),
        "slack oauth missing authed_user"
    );
}

#[test]
fn english_slack_oauth_team_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_team_missing(),
        "slack oauth missing team"
    );
}

#[test]
fn english_slack_oauth_access_failed_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_oauth_access_failed(),
        "oauth.v2.access failed"
    );
}

#[test]
fn english_oauth_state_error_names_the_mismatch() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_state_mismatch(),
        "OAuth state parameter does not match (CSRF protection)"
    );
}

#[test]
fn english_oauth_cancelled_error_names_the_reason() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_cancelled("access_denied"),
        "Google OAuth was cancelled or failed: access_denied"
    );
}

#[test]
fn english_oauth_callback_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_callback_url_invalid("bad"),
        "OAuth callback URL is invalid: bad"
    );
}

#[test]
fn english_oauth_callback_request_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_callback_request_invalid(),
        "Invalid OAuth callback HTTP request"
    );
}

#[test]
fn english_oauth_callback_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_callback_accept_failed("denied"),
        "Could not accept the OAuth callback: denied"
    );
}

#[test]
fn english_google_secret_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_secret_serialize_failed("bad"),
        "serialize google secret failed: bad"
    );
}

#[test]
fn english_oauth_loopback_address_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_loopback_address_failed("denied"),
        "Could not read the loopback port: denied"
    );
}

#[test]
fn english_oauth_loopback_socket_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_loopback_socket_failed("denied"),
        "Could not set the loopback socket to nonblocking: denied"
    );
}

#[test]
fn english_oauth_loopback_port_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_oauth_loopback_port_failed("denied"),
        "Could not bind the loopback callback port: denied"
    );
}

#[test]
fn english_google_client_id_error_names_the_missing_field() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_google_client_id_missing(),
        "Google OAuth client id is missing (enter it in the field or set XBABEL_GOOGLE_CLIENT_ID)"
    );
}

#[test]
fn english_google_submit_says_start_google_oauth() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_start_google_oauth(), "Start Google sign-in");
}
