use super::*;

impl HubController {
    /// Provider text the shell shows. Known sentences come from the catalog.
    pub fn settings_shown_message(&self, message: &str) -> String {
        if let Some(sentence) = self.call_failure_sentence(message) {
            return sentence.to_string();
        }
        if let Some(disabled) = xbabel_mail::google::GoogleApiDisabled::from_message(message) {
            return self.settings_google_api_disabled(&disabled);
        }
        if let Some(named) = message.strip_prefix("presence choice rejected:\n") {
            return self.settings_presence_choice_rejected(named);
        }
        if message == TEAMS_BROWSER_TARGET_MISSING_DE {
            return self.settings_teams_browser_target_missing().to_string();
        }
        if let Some(account) = message.strip_prefix("Keine laufende Teams-Session für ") {
            return self.settings_teams_running_session_missing(account);
        }
        if message == TEAMS_BINARY_MISSING_DE {
            return self.settings_teams_binary_missing().to_string();
        }
        if message == TEAMS_PAGE_NOT_READY_DE {
            return self.settings_teams_page_not_ready().to_string();
        }
        if message == TEAMS_PRESENCE_MISSING_DE {
            return self.settings_teams_presence_missing().to_string();
        }
        if message == TEAMS_CALL_FAILED_DE {
            return self.settings_teams_call_failed().to_string();
        }
        if message == TEAMS_CALL_STATUS_MISSING_DE {
            return self.settings_teams_call_status_missing().to_string();
        }
        if message == TEAMS_COMMAND_FAILED_DE {
            return self.settings_teams_command_failed().to_string();
        }
        if let Some(error) = message.strip_prefix("Loopback-Callback-Port binden fehlgeschlagen: ")
        {
            return self.settings_oauth_loopback_port_failed(error);
        }
        if let Some(error) = message.strip_prefix("Loopback-Socket nonblocking fehlgeschlagen: ") {
            return self.settings_oauth_loopback_socket_failed(error);
        }
        if let Some(error) = message.strip_prefix("Loopback-Port lesen fehlgeschlagen: ") {
            return self.settings_oauth_loopback_address_failed(error);
        }
        if let Some(error) = message.strip_prefix("OAuth-Callback-Accept fehlgeschlagen: ") {
            return self.settings_oauth_callback_accept_failed(error);
        }
        if message == OAUTH_CALLBACK_REQUEST_INVALID_DE {
            return self.settings_oauth_callback_request_invalid().to_string();
        }
        if let Some(error) = message.strip_prefix("OAuth-Callback-URL ungültig: ") {
            return self.settings_oauth_callback_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google OAuth abgebrochen oder fehlgeschlagen: ")
        {
            return self.settings_oauth_cancelled(error);
        }
        if message == OAUTH_STATE_MISMATCH_DE {
            return self.settings_oauth_state_mismatch().to_string();
        }
        if message == OAUTH_CALLBACK_MISSING_CODE_DE {
            return self.settings_oauth_callback_missing_code().to_string();
        }
        if message == GOOGLE_OAUTH_TIMEOUT_DE {
            return self.settings_google_oauth_timeout().to_string();
        }
        if message == INVALID_START_TIMESTAMP_DE {
            return self.settings_invalid_start_timestamp().to_string();
        }
        if message == INVALID_END_TIMESTAMP_DE {
            return self.settings_invalid_end_timestamp().to_string();
        }
        if let Some(error) = message.strip_prefix("HTTP-Client initialisieren fehlgeschlagen: ") {
            return self.settings_http_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Token-Exchange HTTP fehlgeschlagen: ") {
            return self.settings_google_token_exchange_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Token-Antwort lesen fehlgeschlagen: ") {
            return self.settings_google_token_response_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Token-Exchange HTTP ")
            && let Some((status, text)) = rest.split_once(": ")
        {
            return self.settings_google_token_exchange_http_status(status, text);
        }
        if let Some(error) = message.strip_prefix("Google Token-JSON ungültig: ") {
            return self.settings_google_token_json_invalid(error);
        }
        if let Some(error) =
            message.strip_prefix("Google Access-Token Refresh HTTP fehlgeschlagen: ")
        {
            return self.settings_google_access_token_refresh_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Refresh-Antwort lesen fehlgeschlagen: ") {
            return self.settings_google_refresh_response_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Token-Refresh HTTP ")
            && let Some((status, text)) = rest.split_once(": ")
        {
            return self.settings_google_token_refresh_http_status(status, text);
        }
        if let Some(error) = message.strip_prefix("Google Refresh-JSON ungültig: ") {
            return self.settings_google_refresh_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google CalendarList HTTP fehlgeschlagen: ") {
            return self.settings_google_calendar_list_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google CalendarList lesen fehlgeschlagen: ") {
            return self.settings_google_calendar_list_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google CalendarList HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_calendar_list_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Google CalendarList JSON ungültig: ") {
            return self.settings_google_calendar_list_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google Events-URL ungültig: ") {
            return self.settings_google_events_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google Events HTTP fehlgeschlagen: ") {
            return self.settings_google_events_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Events lesen fehlgeschlagen: ") {
            return self.settings_google_events_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Events HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_events_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Google Events JSON ungültig: ") {
            return self.settings_google_events_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google Event-Write HTTP fehlgeschlagen: ") {
            return self.settings_google_event_write_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Google Event-Write lesen fehlgeschlagen: ") {
            return self.settings_google_event_write_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google Event-Write HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_event_write_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Google Event-Write JSON ungültig: ") {
            return self.settings_google_event_write_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Google RSVP HTTP fehlgeschlagen: ") {
            return self.settings_google_rsvp_http_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Google RSVP HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_google_rsvp_http_status(status, body);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) = rest.strip_suffix("' is read-only and cannot be modified")
        {
            return self.settings_calendar_source_readonly(name);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) = rest.strip_suffix("' is read-only and does not support RSVP")
        {
            return self.settings_calendar_source_rsvp_readonly(name);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) =
                rest.strip_suffix("' unterstützt keine beschreibbare Google Calendar API")
        {
            return self.settings_calendar_source_not_google_api(name);
        }
        if let Some(rest) = message.strip_prefix("Ungültige Google Calendar Source-URL '")
            && let Some(url) = rest.strip_suffix("'")
        {
            return self.settings_google_calendar_source_url_invalid(url);
        }
        if let Some(account) =
            message.strip_prefix("missing Google OAuth credential in keyring for ")
        {
            return self.settings_google_oauth_credential_missing(account);
        }
        if let Some(error) = message.strip_prefix("Google OAuth-Secret ungültig: ") {
            return self.settings_google_oauth_secret_invalid(error);
        }
        if let Some(rest) = message.strip_prefix("CalDAV request ")
            && let Some((target, error)) = rest.split_once(" failed: ")
            && let Some((method, url)) = target.split_once(' ')
        {
            return self.settings_caldav_request_failed(method, url, error);
        }
        if let Some(url) = message.strip_prefix("too many redirects for ") {
            return self.settings_caldav_too_many_redirects(url);
        }
        if let Some(status) = message.strip_prefix("CalDAV calendar-home-set HTTP ") {
            return self.settings_caldav_home_set_http_status(status);
        }
        if message == CALDAV_HOME_SET_MISSING {
            return self.settings_caldav_home_set_missing().to_string();
        }
        if let Some(status) = message.strip_prefix("CalDAV list HTTP ") {
            return self.settings_caldav_list_http_status(status);
        }
        if let Some(status) = message.strip_prefix("CalDAV REPORT HTTP ") {
            return self.settings_caldav_report_http_status(status);
        }
        if let Some(status) = message.strip_prefix("CalDAV PUT HTTP ") {
            return self.settings_caldav_put_http_status(status);
        }
        if let Some(rest) = message.strip_prefix("CalDAV discovery HTTP 401 auf ")
            && let Some(resolved) = rest.strip_suffix(CALDAV_DISCOVERY_401_HINT_DE)
        {
            return self.settings_caldav_discovery_unauthorized(resolved);
        }
        if let Some(status) = message.strip_prefix("CalDAV discovery HTTP ") {
            return self.settings_caldav_discovery_http_status(status);
        }
        if message == CALDAV_PRINCIPAL_MISSING {
            return self.settings_caldav_principal_missing().to_string();
        }
        if let Some(account) = message.strip_prefix("missing CalDAV credential in keyring for ") {
            return self.settings_caldav_credential_missing(account);
        }
        if let Some(rest) = message.strip_prefix("ICS feed GET ")
            && let Some((url, error)) = rest.split_once(" failed: ")
        {
            return self.settings_ics_feed_get_failed(url, error);
        }
        if let Some(status) = message.strip_prefix("ICS feed HTTP ") {
            return self.settings_ics_feed_http_status(status);
        }
        if let Some(error) = message.strip_prefix("Outlook calendarView URL ungültig: ") {
            return self.settings_outlook_calendar_view_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Outlook calendarView HTTP fehlgeschlagen: ") {
            return self.settings_outlook_calendar_view_http_failed(error);
        }
        if let Some(error) =
            message.strip_prefix("Outlook calendarView Antwort lesen fehlgeschlagen: ")
        {
            return self.settings_outlook_calendar_view_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Outlook calendarView HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_outlook_calendar_view_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Outlook calendarView JSON ungültig: ") {
            return self.settings_outlook_calendar_view_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Outlook Event-Write HTTP fehlgeschlagen: ") {
            return self.settings_outlook_event_write_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Outlook Event-Write lesen fehlgeschlagen: ") {
            return self.settings_outlook_event_write_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Outlook Event-Write HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_outlook_event_write_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Outlook Event-Write JSON ungültig: ") {
            return self.settings_outlook_event_write_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Outlook RSVP HTTP fehlgeschlagen: ") {
            return self.settings_outlook_rsvp_http_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Outlook RSVP HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_outlook_rsvp_http_status(status, body);
        }
        if let Some(rest) = message.strip_prefix("CalendarSource '")
            && let Some(name) =
                rest.strip_suffix("' unterstützt keinen Outlook/Teams-Kalender-Write")
        {
            return self.settings_calendar_source_not_outlook(name);
        }
        if let Some(rest) = message.strip_prefix("Ungültige Outlook/Teams Source-URL '")
            && let Some(url) = rest.strip_suffix("'")
        {
            return self.settings_outlook_source_url_invalid(url);
        }
        if let Some(rest) = message.strip_prefix("Kein Laufzeit-Graph-Token für Teams-Konto ")
            && let Some(account) = rest.strip_suffix(TEAMS_GRAPH_TOKEN_CONNECT_SUFFIX_DE)
        {
            return self.settings_teams_graph_token_missing_connect(account);
        }
        if let Some(rest) = message.strip_prefix("Kein Laufzeit-Graph-Token für Teams-Konto ")
            && let Some(account) = rest.strip_suffix(" aktiv")
        {
            return self.settings_teams_graph_token_missing(account);
        }
        if let Some(kind) = message.strip_prefix("write_event_to_source not yet implemented for ") {
            return self.settings_write_event_unimplemented(kind);
        }
        if let Some(kind) = message.strip_prefix("rsvp_on_source not yet implemented for ") {
            return self.settings_rsvp_unimplemented(kind);
        }
        if let Some(error) = message.strip_prefix("build http client failed: ") {
            return self.settings_http_client_build_failed(error);
        }
        if let Some(error) = message.strip_prefix("read REPORT response failed: ") {
            return self.settings_caldav_report_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("parse REPORT XML failed: ") {
            return self.settings_caldav_report_xml_invalid(error);
        }
        if let Some(error) = message.strip_prefix("read ICS feed body failed: ") {
            return self.settings_ics_feed_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("invalid CalDAV URL ")
            && let Some((url, error)) = rest.split_once(": ")
        {
            return self.settings_caldav_url_invalid(url, error);
        }
        if let Some(rest) = message.strip_prefix("invalid base URL ")
            && let Some((url, error)) = rest.split_once(": ")
        {
            return self.settings_caldav_base_url_invalid(url, error);
        }
        if let Some(rest) = message.strip_prefix("resolve href ")
            && let Some((target, error)) = rest.split_once(" failed: ")
            && let Some((href, base)) = target.split_once(" against ")
        {
            return self.settings_caldav_href_resolve_failed(href, base, error);
        }
        if let Some(error) = message.strip_prefix("read home-set response failed: ") {
            return self.settings_caldav_home_set_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("read calendar list failed: ") {
            return self.settings_caldav_list_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("parse CalDAV XML failed: ") {
            return self.settings_caldav_xml_invalid(error);
        }
        if let Some(error) = message.strip_prefix("read principal response failed: ") {
            return self.settings_caldav_principal_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("people URL invalid: ") {
            return self.settings_people_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("HTTP client failed: ") {
            return self.settings_mail_http_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("People HTTP failed: ") {
            return self.settings_people_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("People read failed: ") {
            return self.settings_people_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("People HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_people_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("People JSON invalid: ") {
            return self.settings_people_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("gmail list URL invalid: ") {
            return self.settings_gmail_list_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Gmail list HTTP failed: ") {
            return self.settings_gmail_list_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail list read failed: ") {
            return self.settings_gmail_list_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Gmail list HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_gmail_list_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Gmail list JSON invalid: ") {
            return self.settings_gmail_list_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Gmail meta HTTP failed: ") {
            return self.settings_gmail_meta_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail meta read failed: ") {
            return self.settings_gmail_meta_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Gmail meta HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_gmail_meta_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Gmail meta JSON invalid: ") {
            return self.settings_gmail_meta_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Gmail body HTTP failed: ") {
            return self.settings_gmail_body_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail body read failed: ") {
            return self.settings_gmail_body_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("Gmail body JSON invalid: ") {
            return self.settings_gmail_body_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("contacts URL invalid: ") {
            return self.settings_contacts_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Graph contacts HTTP failed: ") {
            return self.settings_graph_contacts_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph contacts read failed: ") {
            return self.settings_graph_contacts_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Graph contacts HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_graph_contacts_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Graph contacts JSON invalid: ") {
            return self.settings_graph_contacts_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("messages URL invalid: ") {
            return self.settings_messages_url_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Graph mail HTTP failed: ") {
            return self.settings_graph_mail_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph mail read failed: ") {
            return self.settings_graph_mail_read_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Graph mail HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_graph_mail_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("Graph mail JSON invalid: ") {
            return self.settings_graph_mail_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("Graph body HTTP failed: ") {
            return self.settings_graph_body_http_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph body read failed: ") {
            return self.settings_graph_body_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("Graph body JSON invalid: ") {
            return self.settings_graph_body_json_invalid(error);
        }
        if let Some(error) = message.strip_prefix("TLS setup failed: ") {
            return self.settings_tls_setup_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP connect failed: ") {
            return self.settings_imap_connect_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP login failed: ") {
            return self.settings_imap_login_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP SELECT failed: ") {
            return self.settings_imap_select_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP SEARCH failed: ") {
            return self.settings_imap_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP FETCH failed: ") {
            return self.settings_imap_fetch_failed(error);
        }
        if let Some(error) = message.strip_prefix("IMAP body FETCH failed: ") {
            return self.settings_imap_body_fetch_failed(error);
        }
        if let Some(error) = message.strip_prefix("CardDAV HTTP client: ") {
            return self.settings_carddav_http_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("CardDAV REPORT failed: ") {
            return self.settings_carddav_report_failed(error);
        }
        if let Some(status) = message.strip_prefix("CardDAV REPORT HTTP ") {
            return self.settings_carddav_report_http_status(status);
        }
        if let Some(error) = message.strip_prefix("CardDAV REPORT body: ") {
            return self.settings_carddav_report_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("keyring write failed: ") {
            return self.settings_keyring_write_failed(error);
        }
        if let Some(error) = message.strip_prefix("keyring delete failed: ") {
            return self.settings_keyring_delete_failed(error);
        }
        if message == "missing Google access token" {
            return self.settings_mail_google_token_missing();
        }
        if message == xbabel_mail::sync::MISSING_GRAPH_TOKEN {
            return self.settings_mail_graph_token_missing();
        }
        if message == "missing CardDAV password in secret store" {
            return self.settings_carddav_password_missing();
        }
        if message == "missing IMAP password in secret store" {
            return self.settings_imap_password_missing();
        }
        if let Some(error) = message.strip_prefix("create config dir failed: ") {
            return self.settings_config_dir_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize config failed: ") {
            return self.settings_config_serialize_failed(error);
        }
        if let Some(rest) = message.strip_prefix("write config ")
            && let Some((path, error)) = rest.split_once(" failed: ")
        {
            return self.settings_config_write_failed(path, error);
        }
        if let Some(error) = message.strip_prefix("delete conversations failed: ") {
            return self.settings_delete_conversations_failed(error);
        }
        if let Some(error) = message.strip_prefix("delete event failed: ") {
            return self.settings_delete_event_failed(error);
        }
        if let Some(error) = message.strip_prefix("delete event search failed: ") {
            return self.settings_delete_event_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare range query failed: ") {
            return self.settings_prepare_range_failed(error);
        }
        if let Some(error) = message.strip_prefix("query range failed: ") {
            return self.settings_query_range_failed(error);
        }
        if let Some(error) = message.strip_prefix("row decode failed: ") {
            return self.settings_row_decode_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize accounts failed: ") {
            return self.settings_serialize_accounts_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize links failed: ") {
            return self.settings_serialize_links_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize source_ids failed: ") {
            return self.settings_serialize_source_ids_failed(error);
        }
        if let Some(error) = message.strip_prefix("serialize rsvp failed: ") {
            return self.settings_serialize_rsvp_failed(error);
        }
        if let Some(error) = message.strip_prefix("upsert event failed: ") {
            return self.settings_upsert_event_failed(error);
        }
        if let Some(error) = message.strip_prefix("delete stale fts row failed: ") {
            return self.settings_delete_stale_fts_failed(error);
        }
        if let Some(error) = message.strip_prefix("insert fts row failed: ") {
            return self.settings_insert_fts_failed(error);
        }
        if message == "unable to resolve XDG project directories" {
            return self.settings_xdg_dirs_missing();
        }
        if let Some(rest) = message.strip_prefix("parse config ")
            && let Some((path, error)) = rest.split_once(" failed: ")
        {
            return self.settings_parse_config_failed(path, error);
        }
        if let Some(rest) = message.strip_prefix("read config ")
            && let Some((path, error)) = rest.split_once(" failed: ")
        {
            return self.settings_read_config_failed(path, error);
        }
        if let Some(error) = message.strip_prefix("create db dir failed: ") {
            return self.settings_db_dir_failed(error);
        }
        if let Some(error) = message.strip_prefix("open sqlite failed: ") {
            return self.settings_sqlite_open_failed(error);
        }
        if let Some(error) = message.strip_prefix("open in-memory sqlite failed: ") {
            return self.settings_sqlite_memory_open_failed(error);
        }
        if let Some(error) = message.strip_prefix("init schema failed: ") {
            return self.settings_schema_init_failed(error);
        }
        if let Some(error) = message.strip_prefix("pragma table_info failed: ") {
            return self.settings_pragma_table_info_failed(error);
        }
        if let Some(error) = message.strip_prefix("query table_info failed: ") {
            return self.settings_query_table_info_failed(error);
        }
        if let Some(error) = message.strip_prefix("collect table_info failed: ") {
            return self.settings_collect_table_info_failed(error);
        }
        if let Some(rest) = message.strip_prefix("migrate column ")
            && let Some((col, error)) = rest.split_once(" failed: ")
        {
            return self.settings_migrate_column_failed(col, error);
        }
        if let Some(error) = message.strip_prefix("migrate conversations failed: ") {
            return self.settings_migrate_conversations_failed(error);
        }
        if message == "channels and meeting chats are not stored" {
            return self.settings_channels_not_stored();
        }
        if let Some(error) = message.strip_prefix("upsert conversation failed: ") {
            return self.settings_upsert_conversation_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare conversation list failed: ") {
            return self.settings_prepare_conversation_list_failed(error);
        }
        if let Some(error) = message.strip_prefix("query conversations failed: ") {
            return self.settings_query_conversations_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare fts search failed: ") {
            return self.settings_prepare_fts_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("fts search failed: ") {
            return self.settings_fts_search_failed(error);
        }
        if let Some(error) = message.strip_prefix("create draft failed: ") {
            return self.settings_create_draft_proposal_failed(error);
        }
        if let Some(error) = message.strip_prefix("prepare draft list failed: ") {
            return self.settings_prepare_draft_proposal_list_failed(error);
        }
        if let Some(error) = message.strip_prefix("query drafts failed: ") {
            return self.settings_query_draft_proposals_failed(error);
        }
        if let Some(error) = message.strip_prefix("discard draft failed: ") {
            return self.settings_discard_draft_proposal_failed(error);
        }
        if let Some(kind) = message.strip_prefix("unknown draft kind ") {
            return self.settings_unknown_draft_proposal_kind(kind);
        }
        if let Some(kind) = message.strip_prefix("unknown context ") {
            return self.settings_unknown_stored_context(kind);
        }
        if let Some(kind) = message.strip_prefix("unknown conversation kind ") {
            return self.settings_unknown_conversation_kind(kind);
        }
        if message == "Matrix Session offline" {
            return self.settings_matrix_session_offline();
        }
        if let Some(error) = message.strip_prefix("matrix MXID: ") {
            return self.settings_matrix_mxid_failed(error);
        }
        if message == "matrix client lock" {
            return self.settings_matrix_client_lock();
        }
        if let Some(error) = message.strip_prefix("matrix client: ") {
            return self.settings_matrix_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix homeserver URL: ") {
            return self.settings_matrix_homeserver_url_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix mark_read: ") {
            return self.settings_matrix_mark_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix messages: ") {
            return self.settings_matrix_messages_failed(error);
        }
        if message == "matrix ping failed" {
            return self.settings_matrix_ping_failed();
        }
        if let Some(error) = message.strip_prefix("matrix restore_session: ") {
            return self.settings_matrix_restore_session_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix room id: ") {
            return self.settings_matrix_room_id_failed(error);
        }
        if message == "matrix room not joined" {
            return self.settings_matrix_room_not_joined();
        }
        if let Some(error) = message.strip_prefix("matrix send: ") {
            return self.settings_matrix_send_failed(error);
        }
        if let Some(error) = message.strip_prefix("matrix whoami: ") {
            return self.settings_matrix_whoami_failed(error);
        }
        if message == "Slack Session offline" {
            return self.settings_slack_session_offline();
        }
        if let Some(rest) = message.strip_prefix("slack oauth HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_slack_oauth_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("slack oauth body: ") {
            return self.settings_slack_oauth_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("slack oauth client: ") {
            return self.settings_slack_oauth_client_failed(error);
        }
        if let Some(error) = message.strip_prefix("slack oauth exchange: ") {
            return self.settings_slack_oauth_exchange_failed(error);
        }
        if let Some(error) = message.strip_prefix("slack oauth json: ") {
            return self.settings_slack_oauth_json_failed(error);
        }
        if message == "slack oauth missing access_token" {
            return self.settings_slack_oauth_token_missing();
        }
        if message == "slack oauth missing authed_user" {
            return self.settings_slack_oauth_user_missing();
        }
        if message == "slack oauth missing team" {
            return self.settings_slack_oauth_team_missing();
        }
        if message == "oauth.v2.access failed" {
            return self.settings_slack_oauth_access_failed();
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, error)) = rest.split_once(" body: ")
        {
            return self.settings_slack_method_body_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, error)) = rest.split_once(" json: ")
        {
            return self.settings_slack_method_json_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, rest)) = rest.split_once(" HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_slack_method_http_status(target, status, body);
        }
        if let Some(rest) = message.strip_prefix("slack ")
            && let Some((target, error)) = rest.split_once(": ")
        {
            return self.settings_slack_method_failed(target, error);
        }
        if message == "conversations.list failed" {
            return self.settings_slack_list_failed();
        }
        if message == "conversations.history failed" {
            return self.settings_slack_history_failed();
        }
        if message == "chat.postMessage failed" {
            return self.settings_slack_post_failed();
        }
        if message == "conversations.mark failed" {
            return self.settings_slack_mark_failed();
        }
        if message == "Talk Session offline" {
            return self.settings_talk_session_offline();
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, error)) = rest.split_once(" body: ")
        {
            return self.settings_talk_get_body_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, error)) = rest.split_once(" json: ")
        {
            return self.settings_talk_get_json_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, rest)) = rest.split_once(" HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_talk_get_http_status(target, status, body);
        }
        if let Some(rest) = message.strip_prefix("talk GET ")
            && let Some((target, error)) = rest.split_once(": ")
        {
            return self.settings_talk_get_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(" encode: ")
        {
            return self.settings_talk_post_encode_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(" body: ")
        {
            return self.settings_talk_post_body_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(" json: ")
        {
            return self.settings_talk_post_json_failed(target, error);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, rest)) = rest.split_once(" HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_talk_post_http_status(target, status, body);
        }
        if let Some(rest) = message.strip_prefix("talk POST ")
            && let Some((target, error)) = rest.split_once(": ")
        {
            return self.settings_talk_post_failed(target, error);
        }
        if let Some(status) = message.strip_prefix("talk chat history OCS status ") {
            return self.settings_talk_history_status(status);
        }
        if let Some(status) = message.strip_prefix("talk mark-read OCS status ") {
            return self.settings_talk_mark_status(status);
        }
        if let Some(status) = message.strip_prefix("talk room list OCS status ") {
            return self.settings_talk_room_list_status(status);
        }
        if let Some(status) = message.strip_prefix("talk send OCS status ") {
            return self.settings_talk_send_status(status);
        }
        if let Some(error) = message.strip_prefix("plugin list decode: ") {
            return self.settings_plugin_list_decode_failed(error);
        }
        if let Some(error) = message.strip_prefix("plugin messages decode: ") {
            return self.settings_plugin_messages_decode_failed(error);
        }
        if let Some(error) = message.strip_prefix("plugin rpc decode: ") {
            return self.settings_plugin_rpc_decode_failed(error);
        }
        if message == "plugin rpc eof" {
            return self.settings_plugin_rpc_eof();
        }
        if let Some(error) = message.strip_prefix("plugin rpc flush: ") {
            return self.settings_plugin_rpc_flush_failed(error);
        }
        if let Some(rest) = message.strip_prefix("plugin rpc id mismatch: expected ")
            && let Some((expected, got)) = rest.split_once(", got ")
        {
            return self.settings_plugin_rpc_id_mismatch(expected, got);
        }
        if message == "plugin rpc missing id" {
            return self.settings_plugin_rpc_missing_id();
        }
        if message == "plugin rpc missing result" {
            return self.settings_plugin_rpc_missing_result();
        }
        if message == "plugin rpc error" {
            return self.settings_plugin_rpc_error();
        }
        if let Some(error) = message.strip_prefix("plugin rpc read: ") {
            return self.settings_plugin_rpc_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("plugin rpc write: ") {
            return self.settings_plugin_rpc_write_failed(error);
        }
        if let Some(rest) = message.strip_prefix("plugin spawn '")
            && let Some((name, error)) = rest.split_once("': ")
        {
            return self.settings_plugin_spawn_failed(name, error);
        }
        if message == "plugin spawn missing stdin" {
            return self.settings_plugin_spawn_stdin_missing();
        }
        if message == "plugin spawn missing stdout" {
            return self.settings_plugin_spawn_stdout_missing();
        }
        if let Some(error) = message.strip_prefix("ollama chat body: ") {
            return self.settings_ollama_chat_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("ollama chat json: ") {
            return self.settings_ollama_chat_json_failed(error);
        }
        if let Some(rest) = message.strip_prefix("ollama chat HTTP ")
            && let Some((status, body)) = rest.split_once(": ")
        {
            return self.settings_ollama_chat_http_status(status, body);
        }
        if let Some(error) = message.strip_prefix("ollama chat: ") {
            return self.settings_ollama_chat_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP /json/list JSON ungültig: ") {
            return self.settings_cdp_json_list_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP Fehler: ") {
            return self.settings_cdp_error_object(error);
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Antwort lesen fehlgeschlagen: ") {
            return self.settings_cdp_http_read_failed(error);
        }
        if message == "CDP HTTP-Antwort unvollständig (Header-Ende fehlt)" {
            return self.settings_cdp_http_headers_incomplete();
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Body lesen fehlgeschlagen: ") {
            return self.settings_cdp_http_body_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Request fehlgeschlagen: ") {
            return self.settings_cdp_http_request_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP HTTP-Verbindung fehlgeschlagen: ") {
            return self.settings_cdp_http_connect_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP JSON-Antwort ungültig: ") {
            return self.settings_cdp_json_failed(error);
        }
        if message == "CDP WebSocket vor Antwort geschlossen" {
            return self.settings_cdp_websocket_closed();
        }
        if let Some(error) = message.strip_prefix("CDP WebSocket-Verbindung fehlgeschlagen: ") {
            return self.settings_cdp_websocket_connect_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP-Antwort lesen fehlgeschlagen: ") {
            return self.settings_cdp_reply_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP-Befehl senden fehlgeschlagen: ") {
            return self.settings_cdp_command_failed(error);
        }
        if let Some(error) = message.strip_prefix("CDP-Port lesen fehlgeschlagen: ") {
            return self.settings_cdp_port_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("Freien CDP-Port binden fehlgeschlagen: ") {
            return self.settings_cdp_port_bind_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Prozess '")
            && let Some((name, error)) = rest.split_once("' starten fehlgeschlagen: ")
        {
            return self.settings_process_start_failed(name, error);
        }
        if let Some(error) = message.strip_prefix("URL öffnen fehlgeschlagen: ") {
            return self.settings_url_open_failed(error);
        }
        if message == "Keine aktive MeetingStage zum Stummschalten" {
            return self.settings_stage_mute_without_stage();
        }
        if let Some(rest) = message.strip_prefix("Stage-Profilverzeichnis '")
            && let Some((name, error)) = rest.split_once("' erstellen fehlgeschlagen: ")
        {
            return self.settings_stage_profile_dir_failed(name, error);
        }
        if message == "SIP/NativeCall wird noch nicht über die Embedded MeetingStage geöffnet" {
            return self.settings_stage_native_call_unsupported();
        }
        if message == "Kein Chromium/Chrome-Binary gefunden (/usr/bin/chromium, google-chrome)" {
            return self.settings_stage_chromium_binary_missing();
        }
        if message == "Laufende Session kann nicht als MeetingStage gezeigt werden" {
            return self.settings_stage_borrowed_session_unsupported();
        }
        if message == "SIP password fehlt" {
            return self.settings_sip_password_missing_runtime();
        }
        if message == "SIP registrar und username sind Pflicht" {
            return self.settings_sip_registrar_required_runtime();
        }
        if message == "SIP-Ziel fehlt" {
            return self.settings_sip_target_missing();
        }
        if message == "verschlüsselt — in Element öffnen" {
            return self.settings_matrix_encrypted_fallback();
        }
        if message == "Babelfish ist deaktiviert" {
            return self.settings_babelfish_disabled();
        }
        if message == "Keine offene Conversation" {
            return self.settings_babelfish_thread_missing();
        }
        if message == "Kein ausgewähltes Ereignis" {
            return self.settings_babelfish_event_missing();
        }
        if message == "Ereignis ohne Account" {
            return self.settings_babelfish_event_account_missing();
        }
        if message == "kein CDP page target gefunden" {
            return self.settings_cdp_page_target_missing();
        }
        if message == "CDP liefert noch kein page target" {
            return self.settings_cdp_page_target_pending();
        }
        if let Some(error) = message.strip_prefix("keyring read failed: ") {
            return self.settings_keyring_read_failed(error);
        }
        if let Some(error) = message.strip_prefix("keyring entry failed: ") {
            return self.settings_keyring_entry_failed(error);
        }
        if let Some(rest) = message.strip_prefix("Chromium-Profil '")
            && let Some(partition) = rest.strip_suffix("' ist bereits geöffnet")
        {
            return self.settings_chromium_profile_open(partition);
        }
        if let Some(rest) = message.strip_prefix("Teams-Profilverzeichnis '")
            && let Some((path, error)) = rest.split_once("' erstellen fehlgeschlagen: ")
        {
            return self.settings_teams_profile_dir_create_failed(path, error);
        }
        if looks_like_raw_json_or_http_body(message) {
            return self
                .settings_account_sync_failed_cache_available()
                .to_string();
        }
        message.to_string()
    }

    /// Name of the Graph **MailSource** «Mail verbinden» creates on a Teams Org **Account**.
    pub fn settings_outlook_mail_source_name(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Outlook-Mail",
            InterfaceLanguage::English => "Outlook mail",
        }
    }

    /// A Graph **MailSource** whose **Account** has no Teams Graph token.
    pub fn settings_teams_session_needed(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "Teams-Sitzung nötig",
            InterfaceLanguage::English => "Teams session needed",
        }
    }

    /// The control on an **Account** card that connects a source of `kind`.
    pub fn settings_source_connect_label(&self, kind: SourceConnectKind) -> &'static str {
        match (kind, self.interface_language) {
            (
                SourceConnectKind::OutlookMail | SourceConnectKind::Gmail,
                InterfaceLanguage::German,
            ) => "Mail verbinden",
            (
                SourceConnectKind::OutlookMail | SourceConnectKind::Gmail,
                InterfaceLanguage::English,
            ) => "Connect mail",
            (SourceConnectKind::GoogleContacts, _) => self.settings_connect_address_book_label(),
        }
    }
}
