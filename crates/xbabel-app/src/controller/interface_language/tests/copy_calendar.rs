use super::*;

#[test]
fn english_calendar_source_readonly_names_the_source() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_calendar_source_readonly("Feiertage"),
        "Calendar source 'Feiertage' is read-only and cannot be changed"
    );
}

#[test]
fn german_calendar_source_readonly_names_the_source() {
    let hub = german_hub();
    assert_eq!(
        hub.settings_calendar_source_readonly("Feiertage"),
        "Kalenderquelle 'Feiertage' ist schreibgeschützt und kann nicht geändert werden"
    );
}

#[test]
fn english_calendar_source_rsvp_readonly_names_the_source() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_calendar_source_rsvp_readonly("Feiertage"),
        "Calendar source 'Feiertage' is read-only and cannot answer invitations"
    );
}

#[test]
fn german_calendar_source_rsvp_readonly_names_the_source() {
    let hub = german_hub();
    assert_eq!(
        hub.settings_calendar_source_rsvp_readonly("Feiertage"),
        "Kalenderquelle 'Feiertage' ist schreibgeschützt und kann keine Einladung beantworten"
    );
}

#[test]
fn english_caldav_request_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_request_failed("PROPFIND", "https://cal.example/dav", "timeout"),
        "CalDAV request PROPFIND https://cal.example/dav failed: timeout"
    );
}

#[test]
fn english_caldav_redirect_limit_names_the_url() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_too_many_redirects("https://cal.example/dav"),
        "too many redirects for https://cal.example/dav"
    );
}

#[test]
fn english_caldav_home_set_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_home_set_http_status("404"),
        "CalDAV calendar-home-set HTTP 404"
    );
}

#[test]
fn english_caldav_home_set_missing_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_home_set_missing(),
        "CalDAV server did not return calendar-home-set"
    );
}

#[test]
fn english_caldav_list_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_list_http_status("403"),
        "CalDAV list HTTP 403"
    );
}

#[test]
fn english_caldav_report_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_report_http_status("207"),
        "CalDAV REPORT HTTP 207"
    );
}

#[test]
fn english_caldav_put_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_put_http_status("412"),
        "CalDAV PUT HTTP 412"
    );
}

#[test]
fn english_caldav_discovery_unauthorized_names_icloud() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_discovery_unauthorized("https://caldav.icloud.com/"),
        "CalDAV discovery HTTP 401 on https://caldav.icloud.com/ (for iCloud: use the primary Apple ID and a 19-character app-specific password xxxx-xxxx-xxxx-xxxx from account.apple.com)"
    );
}

#[test]
fn english_caldav_discovery_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_discovery_http_status("500"),
        "CalDAV discovery HTTP 500"
    );
}

#[test]
fn english_caldav_principal_missing_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_principal_missing(),
        "CalDAV server did not return current-user-principal"
    );
}

#[test]
fn english_caldav_credential_missing_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_credential_missing("acc-1"),
        "missing CalDAV credential in keyring for acc-1"
    );
}

#[test]
fn english_ics_feed_get_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ics_feed_get_failed("https://example.test/cal.ics", "timeout"),
        "ICS feed GET https://example.test/cal.ics failed: timeout"
    );
}

#[test]
fn english_ics_feed_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ics_feed_http_status("404"),
        "ICS feed HTTP 404"
    );
}

#[test]
fn english_outlook_calendar_view_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_calendar_view_url_invalid("empty host"),
        "Outlook calendarView URL is invalid: empty host"
    );
}

#[test]
fn english_outlook_calendar_view_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_calendar_view_http_failed("denied"),
        "Outlook calendarView HTTP failed: denied"
    );
}

#[test]
fn english_outlook_calendar_view_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_calendar_view_read_failed("eof"),
        "Could not read the Outlook calendarView response: eof"
    );
}

#[test]
fn english_outlook_calendar_view_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_calendar_view_http_status("403", "forbidden: scope"),
        "Outlook calendarView HTTP 403: forbidden: scope"
    );
}

#[test]
fn english_outlook_calendar_view_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_calendar_view_json_invalid("eof"),
        "Outlook calendarView JSON is invalid: eof"
    );
}

#[test]
fn english_outlook_event_write_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_event_write_http_failed("denied"),
        "Outlook event write HTTP failed: denied"
    );
}

#[test]
fn english_outlook_event_write_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_event_write_read_failed("eof"),
        "Could not read the Outlook event write: eof"
    );
}

#[test]
fn english_outlook_event_write_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_event_write_http_status("409", "conflict: etag"),
        "Outlook event write HTTP 409: conflict: etag"
    );
}

#[test]
fn english_outlook_event_write_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_event_write_json_invalid("eof"),
        "Outlook event write JSON is invalid: eof"
    );
}

#[test]
fn english_outlook_rsvp_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_rsvp_http_failed("denied"),
        "Outlook RSVP HTTP failed: denied"
    );
}

#[test]
fn english_outlook_rsvp_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_rsvp_http_status("412", "precondition: etag"),
        "Outlook RSVP HTTP 412: precondition: etag"
    );
}

#[test]
fn english_calendar_source_not_outlook_names_the_source() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_calendar_source_not_outlook("Feiertage"),
        "Calendar source 'Feiertage' cannot write to an Outlook or Teams calendar"
    );
}

#[test]
fn german_calendar_source_not_outlook_names_the_source() {
    let hub = german_hub();
    assert_eq!(
        hub.settings_calendar_source_not_outlook("Feiertage"),
        "Kalenderquelle 'Feiertage' kann nicht in einen Outlook- oder Teams-Kalender schreiben"
    );
}

#[test]
fn english_outlook_source_url_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_outlook_source_url_invalid("not a url"),
        "Outlook/Teams source URL 'not a url' is invalid"
    );
}

#[test]
fn english_teams_graph_token_missing_asks_for_a_session() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_graph_token_missing_connect("acc-1"),
        "No live Graph token is active for Teams account acc-1 (connect a Teams session)"
    );
}

#[test]
fn english_teams_graph_token_missing_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_teams_graph_token_missing("acc-1"),
        "No live Graph token is active for Teams account acc-1"
    );
}

#[test]
fn english_caldav_report_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_report_read_failed("eof"),
        "read REPORT response failed: eof"
    );
}

#[test]
fn english_caldav_report_xml_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_report_xml_invalid("eof"),
        "Could not read the calendar reply: eof"
    );
}

#[test]
fn german_caldav_report_xml_error_names_the_failure() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_caldav_report_xml_invalid("eof"),
        "Kalenderantwort lesen fehlgeschlagen: eof"
    );
}

#[test]
fn english_ics_feed_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ics_feed_read_failed("eof"),
        "read ICS feed body failed: eof"
    );
}

#[test]
fn english_caldav_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_url_invalid("https://cal.example", "empty host"),
        "invalid CalDAV URL https://cal.example: empty host"
    );
}

#[test]
fn english_caldav_base_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_base_url_invalid("not a url", "relative URL without a base"),
        "invalid base URL not a url: relative URL without a base"
    );
}

#[test]
fn english_caldav_href_resolve_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_href_resolve_failed("/cal", "https://cal.example", "not a base"),
        "resolve href /cal against https://cal.example failed: not a base"
    );
}

#[test]
fn english_caldav_home_set_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_home_set_read_failed("eof"),
        "read home-set response failed: eof"
    );
}

#[test]
fn english_caldav_list_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_list_read_failed("eof"),
        "read calendar list failed: eof"
    );
}

#[test]
fn english_caldav_xml_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_xml_invalid("eof"),
        "parse CalDAV XML failed: eof"
    );
}

#[test]
fn english_caldav_principal_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_caldav_principal_read_failed("eof"),
        "read principal response failed: eof"
    );
}

#[test]
fn english_graph_contacts_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_contacts_http_failed("denied"),
        "Graph contacts HTTP failed: denied"
    );
}

#[test]
fn english_graph_contacts_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_contacts_read_failed("denied"),
        "Graph contacts read failed: denied"
    );
}

#[test]
fn english_graph_contacts_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_contacts_http_status("401", "nope"),
        "Graph contacts HTTP 401: nope"
    );
}

#[test]
fn english_graph_contacts_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_contacts_json_invalid("denied"),
        "Graph contacts JSON invalid: denied"
    );
}

#[test]
fn english_graph_mail_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_mail_http_failed("denied"),
        "Graph mail HTTP failed: denied"
    );
}

#[test]
fn english_graph_mail_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_mail_read_failed("denied"),
        "Graph mail read failed: denied"
    );
}

#[test]
fn english_graph_mail_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_mail_http_status("401", "nope"),
        "Graph mail HTTP 401: nope"
    );
}

#[test]
fn english_graph_mail_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_mail_json_invalid("denied"),
        "Graph mail JSON invalid: denied"
    );
}

#[test]
fn english_graph_body_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_body_http_failed("denied"),
        "Graph body HTTP failed: denied"
    );
}

#[test]
fn english_graph_body_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_body_read_failed("denied"),
        "Graph body read failed: denied"
    );
}

#[test]
fn english_graph_body_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_graph_body_json_invalid("denied"),
        "Graph body JSON invalid: denied"
    );
}

#[test]
fn english_mail_graph_token_missing_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_mail_graph_token_missing(),
        "missing Graph access token"
    );
}

#[test]
fn english_teams_calendar_name_uses_calendar() {
    let hub = english_hub();
    assert_eq!(hub.settings_teams_calendar_name("Work"), "Work Calendar");
}

#[test]
fn english_ics_submit_says_add_ics_subscription() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_add_ics(), "Add ICS subscription");
}

#[test]
fn english_caldav_discover_button_says_connect_and_discover() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.settings_discover_calendars(),
        "Connect & discover calendars"
    );
}

#[test]
fn english_ics_preset_says_ics_subscription() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_ics_preset(), "ICS subscription");
}

#[test]
fn english_rail_counts_calendar_sources() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.rail_source_count(2, 1), "Sources: 2 (1 active)");
}

#[test]
fn english_rail_names_calendar_calendar() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let calendar = hub
        .area_rail()
        .into_iter()
        .find(|entry| entry.section == HubSection::Calendar)
        .expect("calendar rail");
    assert_eq!(calendar.hover_name, "Calendar");
}

#[test]
fn german_month_cell_counts_the_hidden_events_as_weitere() {
    assert_eq!(german_hub().calendar_month_more(3), "+3 weitere");
}

#[test]
fn english_month_cell_counts_the_hidden_events_as_more() {
    assert_eq!(english_hub().calendar_month_more(3), "+3 more");
}
