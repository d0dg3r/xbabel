use super::*;

#[test]
fn english_imap_connect_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_connect_failed("denied"),
        "IMAP connect failed: denied"
    );
}

#[test]
fn english_imap_login_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_login_failed("denied"),
        "IMAP login failed: denied"
    );
}

#[test]
fn english_imap_select_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_select_failed("denied"),
        "IMAP SELECT failed: denied"
    );
}

#[test]
fn english_imap_search_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_search_failed("denied"),
        "IMAP SEARCH failed: denied"
    );
}

#[test]
fn english_imap_fetch_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_fetch_failed("denied"),
        "IMAP FETCH failed: denied"
    );
}

#[test]
fn english_imap_body_fetch_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_body_fetch_failed("denied"),
        "IMAP body FETCH failed: denied"
    );
}

#[test]
fn english_carddav_http_client_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_carddav_http_client_failed("denied"),
        "CardDAV HTTP client: denied"
    );
}

#[test]
fn english_carddav_report_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_carddav_report_failed("denied"),
        "CardDAV REPORT failed: denied"
    );
}

#[test]
fn english_carddav_report_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_carddav_report_http_status("401"),
        "CardDAV REPORT HTTP 401"
    );
}

#[test]
fn english_carddav_report_body_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_carddav_report_body_failed("denied"),
        "CardDAV REPORT body: denied"
    );
}

#[test]
fn english_carddav_password_missing_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_carddav_password_missing(),
        "missing CardDAV password in secret store"
    );
}

#[test]
fn english_imap_password_missing_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_password_missing(),
        "missing IMAP password in secret store"
    );
}

#[test]
fn english_matrix_session_offline_names_the_session() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_session_offline(),
        "Matrix Session offline"
    );
}

#[test]
fn english_matrix_mxid_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_mxid_failed("denied"),
        "matrix MXID: denied"
    );
}

#[test]
fn english_matrix_client_lock_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_matrix_client_lock(), "matrix client lock");
}

#[test]
fn english_matrix_client_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_client_failed("denied"),
        "matrix client: denied"
    );
}

#[test]
fn english_matrix_homeserver_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_homeserver_url_failed("denied"),
        "matrix homeserver URL: denied"
    );
}

#[test]
fn english_matrix_mark_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_mark_read_failed("denied"),
        "matrix mark_read: denied"
    );
}

#[test]
fn english_matrix_messages_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_messages_failed("denied"),
        "matrix messages: denied"
    );
}

#[test]
fn english_matrix_ping_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_matrix_ping_failed(), "matrix ping failed");
}

#[test]
fn english_matrix_restore_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_restore_session_failed("denied"),
        "matrix restore_session: denied"
    );
}

#[test]
fn english_matrix_room_id_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_room_id_failed("denied"),
        "matrix room id: denied"
    );
}

#[test]
fn english_matrix_room_not_joined_names_the_room() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_room_not_joined(),
        "matrix room not joined"
    );
}

#[test]
fn english_matrix_send_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_send_failed("denied"),
        "matrix send: denied"
    );
}

#[test]
fn english_matrix_whoami_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_whoami_failed("denied"),
        "matrix whoami: denied"
    );
}

#[test]
fn english_slack_session_offline_names_the_session() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_session_offline(),
        "Slack Session offline"
    );
}

#[test]
fn english_slack_method_body_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_method_body_failed("/room", "denied"),
        "slack /room body: denied"
    );
}

#[test]
fn english_slack_method_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_method_json_failed("/room", "denied"),
        "slack /room json: denied"
    );
}

#[test]
fn english_slack_method_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_method_http_status("/room", "401", "nope"),
        "slack /room HTTP 401: nope"
    );
}

#[test]
fn english_slack_method_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_method_failed("/room", "denied"),
        "slack /room: denied"
    );
}

#[test]
fn english_slack_list_failed_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_list_failed(),
        "conversations.list failed"
    );
}

#[test]
fn english_slack_history_failed_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_history_failed(),
        "conversations.history failed"
    );
}

#[test]
fn english_slack_post_failed_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_slack_post_failed(), "chat.postMessage failed");
}

#[test]
fn english_slack_mark_failed_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_mark_failed(),
        "conversations.mark failed"
    );
}

#[test]
fn english_talk_session_offline_names_the_session() {
    let hub = english_hub();
    assert_eq!(hub.settings_talk_session_offline(), "Talk Session offline");
}

#[test]
fn english_talk_get_body_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_get_body_failed("/room", "denied"),
        "talk GET /room body: denied"
    );
}

#[test]
fn english_talk_get_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_get_json_failed("/room", "denied"),
        "talk GET /room json: denied"
    );
}

#[test]
fn english_talk_get_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_get_http_status("/room", "401", "nope"),
        "talk GET /room HTTP 401: nope"
    );
}

#[test]
fn english_talk_get_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_get_failed("/room", "denied"),
        "talk GET /room: denied"
    );
}

#[test]
fn english_talk_post_encode_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_post_encode_failed("/room", "denied"),
        "talk POST /room encode: denied"
    );
}

#[test]
fn english_talk_post_body_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_post_body_failed("/room", "denied"),
        "talk POST /room body: denied"
    );
}

#[test]
fn english_talk_post_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_post_json_failed("/room", "denied"),
        "talk POST /room json: denied"
    );
}

#[test]
fn english_talk_post_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_post_http_status("/room", "401", "nope"),
        "talk POST /room HTTP 401: nope"
    );
}

#[test]
fn english_talk_post_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_post_failed("/room", "denied"),
        "talk POST /room: denied"
    );
}

#[test]
fn english_talk_history_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_history_status("401"),
        "talk chat history OCS status 401"
    );
}

#[test]
fn english_talk_mark_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_mark_status("401"),
        "talk mark-read OCS status 401"
    );
}

#[test]
fn english_talk_room_list_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_room_list_status("401"),
        "talk room list OCS status 401"
    );
}

#[test]
fn english_talk_send_status_keeps_the_code() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_send_status("401"),
        "talk send OCS status 401"
    );
}

#[test]
fn english_plugin_list_decode_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_list_decode_failed("denied"),
        "plugin list decode: denied"
    );
}

#[test]
fn english_plugin_messages_decode_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_messages_decode_failed("denied"),
        "plugin messages decode: denied"
    );
}

#[test]
fn english_plugin_rpc_decode_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_rpc_decode_failed("denied"),
        "plugin rpc decode: denied"
    );
}

#[test]
fn english_plugin_rpc_eof_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_plugin_rpc_eof(), "plugin rpc eof");
}

#[test]
fn english_plugin_rpc_flush_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_rpc_flush_failed("denied"),
        "plugin rpc flush: denied"
    );
}

#[test]
fn english_plugin_rpc_id_mismatch_names_the_ids() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_rpc_id_mismatch("7", "9"),
        "plugin rpc id mismatch: expected 7, got 9"
    );
}

#[test]
fn english_plugin_rpc_missing_id_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_rpc_missing_id(),
        "plugin rpc missing id"
    );
}

#[test]
fn english_plugin_rpc_missing_result_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_rpc_missing_result(),
        "plugin rpc missing result"
    );
}

#[test]
fn english_plugin_rpc_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(hub.settings_plugin_rpc_error(), "plugin rpc error");
}

#[test]
fn english_plugin_rpc_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_rpc_read_failed("denied"),
        "plugin rpc read: denied"
    );
}

#[test]
fn english_plugin_rpc_write_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_rpc_write_failed("denied"),
        "plugin rpc write: denied"
    );
}

#[test]
fn english_plugin_spawn_error_names_the_command() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_spawn_failed("/tmp/stage", "denied"),
        "plugin spawn '/tmp/stage': denied"
    );
}

#[test]
fn english_plugin_spawn_stdin_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_spawn_stdin_missing(),
        "plugin spawn missing stdin"
    );
}

#[test]
fn english_plugin_spawn_stdout_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_spawn_stdout_missing(),
        "plugin spawn missing stdout"
    );
}

#[test]
fn english_sip_password_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sip_password_missing_runtime(),
        "SIP password is missing"
    );
}

#[test]
fn english_sip_registrar_required_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sip_registrar_required_runtime(),
        "SIP registrar and username are required"
    );
}

#[test]
fn english_sip_target_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(hub.settings_sip_target_missing(), "SIP target is missing");
}

#[test]
fn english_matrix_encrypted_fallback_names_the_room() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_encrypted_fallback(),
        "encrypted — open in Element"
    );
}

#[test]
fn english_sip_endpoint_lookup_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sip_endpoint_missing(),
        "SIP endpoint not found"
    );
}

#[test]
fn english_sip_call_error_names_the_blocked_endpoint() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sip_call_unavailable(),
        "SIP call is not possible (endpoint offline or media busy)"
    );
}

#[test]
fn english_plugin_account_error_names_the_missing_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_account_not_found("src-plugin-1"),
        "Plugin account 'src-plugin-1' not found"
    );
}

#[test]
fn english_talk_account_error_names_the_missing_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_account_not_found("src-talk-1"),
        "Talk account 'src-talk-1' not found"
    );
}

#[test]
fn english_slack_account_error_names_the_missing_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_account_not_found("src-slack-1"),
        "Slack account 'src-slack-1' not found"
    );
}

#[test]
fn english_matrix_account_error_names_the_missing_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_matrix_account_not_found("src-matrix-1"),
        "Matrix account 'src-matrix-1' not found"
    );
}

#[test]
fn english_sip_password_error_names_the_secret_store() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sip_password_missing(),
        "SIP password is missing from the SecretStore"
    );
}

#[test]
fn english_sip_endpoint_error_names_the_missing_endpoint() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sip_endpoint_not_found("sip-ep-1"),
        "SIP endpoint 'sip-ep-1' not found"
    );
}

#[test]
fn english_sip_account_line_keeps_the_product_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_sip_account_line("ada"), "SIP · ada");
}

#[test]
fn english_plugin_account_line_keeps_the_product_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_plugin_account_line("ada"), "Plugin · ada");
}

#[test]
fn english_talk_account_line_keeps_the_product_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_talk_account_line("ada"), "Talk · ada");
}

#[test]
fn english_slack_account_line_keeps_the_product_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_slack_account_line("ada"), "Slack · ada");
}

#[test]
fn english_matrix_account_line_keeps_the_product_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_matrix_account_line("ada"), "Matrix · ada");
}

#[test]
fn english_carddav_account_line_keeps_the_product_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_carddav_account_line("ada"), "CardDAV · ada");
}

#[test]
fn english_imap_account_line_keeps_the_product_name() {
    let hub = english_hub();
    assert_eq!(hub.settings_imap_account_line("ada"), "IMAP · ada");
}

#[test]
fn english_carddav_credentials_error_names_the_required_fields() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_carddav_credentials_required(),
        "CardDAV URL, username, and password are required"
    );
}

#[test]
fn english_plugin_command_error_says_it_is_required() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_plugin_command_required(),
        "Plugin command is required"
    );
}

#[test]
fn english_talk_credentials_error_names_the_required_fields() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_talk_credentials_required(),
        "Talk base URL, username, and app password are required"
    );
}

#[test]
fn english_slack_credentials_error_names_the_required_fields() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_slack_credentials_required(),
        "Slack team_id, user_id, and token are required"
    );
}

#[test]
fn english_imap_credentials_error_names_the_required_fields() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_imap_credentials_required(),
        "IMAP host, username, and password are required"
    );
}

#[test]
fn english_sip_credentials_error_names_the_required_fields() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sip_credentials_required(),
        "SIP registrar, username, and password are required"
    );
}

#[test]
fn english_chat_plugin_preset_says_chat_plugin() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_chat_plugin_preset(), "Chat plugin");
}
