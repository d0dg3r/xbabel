use super::*;

#[test]
fn english_hub_shows_call_failure_codes_as_english_sentences() {
    use xbabel_core::call_messages as codes;

    let mut hub = english_hub();
    for (code, english) in [
        (codes::RING_INACTIVE, "Incoming call is no longer active"),
        (
            codes::ALREADY_ACTIVE,
            "A call is already active on this account",
        ),
        (codes::NO_INCOMING_TO_ANSWER, "No incoming call to answer"),
        (codes::NO_INCOMING_TO_DECLINE, "No incoming call to decline"),
        (
            codes::TRANSPORT_NOT_CONNECTED,
            "Calling transport not connected",
        ),
    ] {
        assert_eq!(hub.settings_shown_message(code), english);
    }
    // Failed-call path: the transport event carries the code, the shell shows the sentence.
    hub.apply_call_event(
        xbabel_core::AccountId("a".into()),
        xbabel_core::CallEvent::Failed(codes::RING_INACTIVE.into()),
    );
    let shown = hub.settings_shown_message(hub.chat_error().expect("failed call visible"));
    assert_eq!(shown, "Incoming call is no longer active");
}

#[test]
fn a_join_that_failed_at_the_door_says_why_in_the_hub_language() {
    use crate::controller::InterfaceLanguage;
    use xbabel_core::call_messages as codes;

    let mut hub = english_hub();
    for (code, german, english) in [
        (
            codes::DENIED_FROM_LOBBY,
            "Du wurdest nicht ins Meeting gelassen",
            "You were not let into the meeting",
        ),
        (
            codes::LOBBY_TIMED_OUT,
            "Niemand hat dich rechtzeitig aus der Lobby geholt",
            "Nobody let you in from the lobby in time",
        ),
        (
            codes::MEETING_FULL,
            "Das Meeting ist voll",
            "The meeting is full",
        ),
        (codes::LOBBY_FULL, "Die Lobby ist voll", "The lobby is full"),
    ] {
        hub.apply_call_event(
            xbabel_core::AccountId("a".into()),
            xbabel_core::CallEvent::Failed(code.into()),
        );
        let shown = hub.chat_error().expect("failed join visible").to_string();
        hub.set_interface_language(InterfaceLanguage::English)
            .unwrap();
        assert_eq!(hub.settings_shown_message(&shown), english);
        hub.set_interface_language(InterfaceLanguage::German)
            .unwrap();
        assert_eq!(hub.settings_shown_message(&shown), german);
    }
}

#[test]
fn english_invalid_start_timestamp_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_invalid_start_timestamp(),
        "Start timestamp is invalid"
    );
}

#[test]
fn english_invalid_end_timestamp_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_invalid_end_timestamp(),
        "End timestamp is invalid"
    );
}

#[test]
fn english_write_event_unimplemented_names_the_kind() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_write_event_unimplemented("IcsFeed"),
        "Saving this event is not available for IcsFeed yet"
    );
}

#[test]
fn german_write_event_unimplemented_names_the_kind() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_write_event_unimplemented("IcsFeed"),
        "Dieses Ereignis lässt sich für IcsFeed noch nicht speichern"
    );
}

#[test]
fn english_rsvp_unimplemented_names_the_kind() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_rsvp_unimplemented("IcsFeed"),
        "RSVP is not available for IcsFeed yet"
    );
}

#[test]
fn german_rsvp_unimplemented_names_the_kind() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_rsvp_unimplemented("IcsFeed"),
        "RSVP ist für IcsFeed noch nicht möglich"
    );
}

#[test]
fn english_http_client_build_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_http_client_build_failed("tls"),
        "build http client failed: tls"
    );
}

#[test]
fn english_keyring_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_keyring_read_failed("locked"),
        "keyring read failed: locked"
    );
}

#[test]
fn english_keyring_entry_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_keyring_entry_failed("locked"),
        "keyring entry failed: locked"
    );
}

#[test]
fn english_mail_http_client_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_mail_http_client_failed("denied"),
        "HTTP client failed: denied"
    );
}

#[test]
fn english_people_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_people_url_invalid("bad"),
        "people URL invalid: bad"
    );
}

#[test]
fn english_people_http_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_people_http_failed("timeout"),
        "People HTTP failed: timeout"
    );
}

#[test]
fn english_people_read_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_people_read_failed("denied"),
        "People read failed: denied"
    );
}

#[test]
fn english_people_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_people_http_status("401", "nope"),
        "People HTTP 401: nope"
    );
}

#[test]
fn english_people_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_people_json_invalid("denied"),
        "People JSON invalid: denied"
    );
}

#[test]
fn english_contacts_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_contacts_url_invalid("denied"),
        "contacts URL invalid: denied"
    );
}

#[test]
fn english_messages_url_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_messages_url_invalid("denied"),
        "messages URL invalid: denied"
    );
}

#[test]
fn english_tls_setup_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_tls_setup_failed("denied"),
        "TLS setup failed: denied"
    );
}

#[test]
fn english_keyring_write_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_keyring_write_failed("denied"),
        "keyring write failed: denied"
    );
}

#[test]
fn english_keyring_delete_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_keyring_delete_failed("denied"),
        "keyring delete failed: denied"
    );
}

#[test]
fn english_config_dir_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_config_dir_failed("denied"),
        "create config dir failed: denied"
    );
}

#[test]
fn english_config_serialize_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_config_serialize_failed("denied"),
        "serialize config failed: denied"
    );
}

#[test]
fn english_config_write_error_names_the_path() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_config_write_failed("/tmp/c.toml", "denied"),
        "write config /tmp/c.toml failed: denied"
    );
}

#[test]
fn english_delete_conversations_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_delete_conversations_failed("denied"),
        "delete conversations failed: denied"
    );
}

#[test]
fn english_delete_event_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_delete_event_failed("denied"),
        "delete event failed: denied"
    );
}

#[test]
fn english_delete_event_search_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_delete_event_search_failed("denied"),
        "delete event search failed: denied"
    );
}

#[test]
fn english_prepare_range_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_prepare_range_failed("denied"),
        "prepare range query failed: denied"
    );
}

#[test]
fn english_query_range_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_query_range_failed("denied"),
        "query range failed: denied"
    );
}

#[test]
fn english_row_decode_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_row_decode_failed("denied"),
        "row decode failed: denied"
    );
}

#[test]
fn english_serialize_accounts_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_serialize_accounts_failed("denied"),
        "serialize accounts failed: denied"
    );
}

#[test]
fn english_serialize_links_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_serialize_links_failed("denied"),
        "serialize links failed: denied"
    );
}

#[test]
fn english_serialize_source_ids_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_serialize_source_ids_failed("denied"),
        "serialize source_ids failed: denied"
    );
}

#[test]
fn english_serialize_rsvp_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_serialize_rsvp_failed("denied"),
        "serialize rsvp failed: denied"
    );
}

#[test]
fn english_upsert_event_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_upsert_event_failed("denied"),
        "upsert event failed: denied"
    );
}

#[test]
fn english_delete_stale_fts_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_delete_stale_fts_failed("denied"),
        "delete stale fts row failed: denied"
    );
}

#[test]
fn english_insert_fts_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_insert_fts_failed("denied"),
        "insert fts row failed: denied"
    );
}

#[test]
fn english_xdg_dirs_missing_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_xdg_dirs_missing(),
        "unable to resolve XDG project directories"
    );
}

#[test]
fn english_parse_config_error_names_the_path() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_parse_config_failed("/tmp/c.toml", "denied"),
        "parse config /tmp/c.toml failed: denied"
    );
}

#[test]
fn english_read_config_error_names_the_path() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_read_config_failed("/tmp/c.toml", "denied"),
        "read config /tmp/c.toml failed: denied"
    );
}

#[test]
fn english_db_dir_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_db_dir_failed("denied"),
        "create db dir failed: denied"
    );
}

#[test]
fn english_sqlite_open_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sqlite_open_failed("denied"),
        "open sqlite failed: denied"
    );
}

#[test]
fn english_sqlite_memory_open_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_sqlite_memory_open_failed("denied"),
        "open in-memory sqlite failed: denied"
    );
}

#[test]
fn english_schema_init_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_schema_init_failed("denied"),
        "init schema failed: denied"
    );
}

#[test]
fn english_pragma_table_info_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_pragma_table_info_failed("denied"),
        "pragma table_info failed: denied"
    );
}

#[test]
fn english_query_table_info_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_query_table_info_failed("denied"),
        "query table_info failed: denied"
    );
}

#[test]
fn english_collect_table_info_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_collect_table_info_failed("denied"),
        "collect table_info failed: denied"
    );
}

#[test]
fn english_migrate_column_error_names_the_column() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_migrate_column_failed("etag", "denied"),
        "migrate column etag failed: denied"
    );
}

#[test]
fn english_migrate_conversations_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_migrate_conversations_failed("denied"),
        "migrate conversations failed: denied"
    );
}

#[test]
fn english_channels_not_stored_names_the_limit() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_channels_not_stored(),
        "channels and meeting chats are not stored"
    );
}

#[test]
fn english_upsert_conversation_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_upsert_conversation_failed("denied"),
        "upsert conversation failed: denied"
    );
}

#[test]
fn english_prepare_conversation_list_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_prepare_conversation_list_failed("denied"),
        "prepare conversation list failed: denied"
    );
}

#[test]
fn english_query_conversations_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_query_conversations_failed("denied"),
        "query conversations failed: denied"
    );
}

#[test]
fn english_prepare_fts_search_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_prepare_fts_search_failed("denied"),
        "prepare fts search failed: denied"
    );
}

#[test]
fn english_fts_search_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_fts_search_failed("denied"),
        "fts search failed: denied"
    );
}

#[test]
fn english_create_draft_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_create_draft_proposal_failed("denied"),
        "create draft failed: denied"
    );
}

#[test]
fn german_create_draft_proposal_error_names_the_failure() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_create_draft_proposal_failed("denied"),
        "Entwurf erstellen fehlgeschlagen: denied"
    );
}

#[test]
fn english_prepare_draft_list_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_prepare_draft_proposal_list_failed("denied"),
        "prepare draft list failed: denied"
    );
}

#[test]
fn german_prepare_draft_proposal_list_error_names_the_failure() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_prepare_draft_proposal_list_failed("denied"),
        "Entwurfsliste vorbereiten fehlgeschlagen: denied"
    );
}

#[test]
fn english_query_drafts_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_query_draft_proposals_failed("denied"),
        "query drafts failed: denied"
    );
}

#[test]
fn german_query_draft_proposals_error_names_the_failure() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_query_draft_proposals_failed("denied"),
        "Entwürfe abfragen fehlgeschlagen: denied"
    );
}

#[test]
fn english_discard_draft_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_discard_draft_proposal_failed("denied"),
        "discard draft failed: denied"
    );
}

#[test]
fn german_discard_draft_proposal_error_names_the_failure() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_discard_draft_proposal_failed("denied"),
        "Entwurf verwerfen fehlgeschlagen: denied"
    );
}

#[test]
fn english_unknown_draft_kind_names_the_kind() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_unknown_draft_proposal_kind("Nope"),
        "unknown draft kind Nope"
    );
}

#[test]
fn german_unknown_draft_proposal_kind_names_the_kind() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_unknown_draft_proposal_kind("Nope"),
        "Unbekannte Entwurfsart Nope"
    );
}

#[test]
fn english_unknown_context_names_the_value() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_unknown_stored_context("Nope"),
        "unknown context Nope"
    );
}

#[test]
fn english_unknown_conversation_kind_names_the_kind() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_unknown_conversation_kind("Nope"),
        "unknown conversation kind Nope"
    );
}

#[test]
fn english_ollama_chat_body_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ollama_chat_body_failed("denied"),
        "ollama chat body: denied"
    );
}

#[test]
fn english_ollama_chat_json_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ollama_chat_json_failed("denied"),
        "ollama chat json: denied"
    );
}

#[test]
fn english_ollama_chat_http_status_keeps_the_body() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ollama_chat_http_status("401", "nope"),
        "ollama chat HTTP 401: nope"
    );
}

#[test]
fn english_ollama_chat_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_ollama_chat_failed("denied"),
        "ollama chat: denied"
    );
}

#[test]
fn english_process_start_error_names_the_program() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_process_start_failed("/tmp/stage", "denied"),
        "Could not start process '/tmp/stage': denied"
    );
}

#[test]
fn english_url_open_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_url_open_failed("denied"),
        "Could not open the URL: denied"
    );
}

#[test]
fn english_babelfish_disabled_names_the_gate() {
    let hub = english_hub();
    assert_eq!(hub.settings_babelfish_disabled(), "Babelfish is disabled");
}

#[test]
fn english_babelfish_thread_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_babelfish_thread_missing(),
        "No open Conversation"
    );
}

#[test]
fn german_babelfish_thread_missing_names_the_conversation() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_babelfish_thread_missing(),
        "Keine offene Conversation"
    );
}

#[test]
fn english_babelfish_event_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(hub.settings_babelfish_event_missing(), "No event selected");
}

#[test]
fn english_babelfish_event_account_missing_names_the_gap() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_babelfish_event_account_missing(),
        "Event has no account"
    );
}

#[test]
fn english_http_client_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_http_client_failed("denied"),
        "Could not initialize the HTTP client: denied"
    );
}

#[test]
fn english_chromium_profile_error_names_the_partition() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_chromium_profile_open("teams-org-1"),
        "Chromium profile 'teams-org-1' is already open"
    );
}

#[test]
fn english_event_readonly_error_names_the_block() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_event_readonly(),
        "Event is read-only and cannot be modified"
    );
}

#[test]
fn english_event_lookup_error_names_the_event() {
    let hub = english_hub();
    assert_eq!(hub.settings_event_missing("evt-1"), "event evt-1 not found");
}

#[test]
fn english_dial_target_error_names_the_gap() {
    let hub = english_hub();
    assert_eq!(hub.settings_dial_target_missing(), "Dial target is missing");
}

#[test]
fn english_call_provider_error_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_call_provider_missing(),
        "No call provider for this account"
    );
}

#[test]
fn english_place_call_error_names_the_chat_kind() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_call_only_teams_org_direct(),
        "Calling works only in a 1:1 or group chat of a Teams Org account"
    );
}

#[test]
fn english_chat_provider_error_names_the_account() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_chat_provider_missing(),
        "No chat provider for this account"
    );
}

#[test]
fn english_hub_backup_aes_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_aes_failed("bad"),
        "AES-256-GCM failed: bad"
    );
}

#[test]
fn english_tray_answer_error_names_the_missing_call() {
    let hub = english_hub();
    assert_eq!(hub.settings_no_call_to_answer(), "No call to answer");
    assert_eq!(
        hub.settings_conversation_missing(),
        "Conversation not found"
    );
    assert_eq!(
        hub.settings_session_not_on_teams_client(),
        "Session is not on the Teams client"
    );
}

#[test]
fn english_hotkey_surface_error_names_the_missing_surface() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hotkey_surface_missing(),
        "No hotkey surface is bound"
    );
}

#[test]
fn english_hub_backup_aes_key_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_aes_key_failed("bad"),
        "AES-256-GCM key failed: bad"
    );
}

#[test]
fn english_hub_backup_argon_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_argon_failed("bad"),
        "Argon2id failed: bad"
    );
}

#[test]
fn english_hub_backup_argon_params_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_argon_params_failed("bad"),
        "Argon2id parameters failed: bad"
    );
}

#[test]
fn english_hub_backup_read_error_names_the_backup() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_read_failed("morning.xbabel", "denied"),
        "Could not read backup 'morning.xbabel': denied"
    );
}

#[test]
fn english_hub_backup_copy_error_names_the_backup() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_copy_failed("morning.xbabel", "denied"),
        "Could not copy backup 'morning.xbabel': denied"
    );
}

#[test]
fn english_hub_backup_destination_error_names_the_create_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_destination_create_failed("denied"),
        "Could not create the destination directory: denied"
    );
}

#[test]
fn english_hub_backup_delete_error_names_the_backup() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_delete_failed("morning.xbabel", "denied"),
        "Could not delete backup 'morning.xbabel': denied"
    );
}

#[test]
fn english_hub_backup_payload_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_payload_failed("bad"),
        "Could not build the backup payload: bad"
    );
}

#[test]
fn english_hub_backup_serialize_error_names_the_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_serialize_failed("bad"),
        "Could not serialize the Hub configuration: bad"
    );
}

#[test]
fn english_hub_backup_write_error_names_the_backup() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_write_failed("morning", "denied"),
        "Could not write backup 'morning': denied"
    );
}

#[test]
fn english_hub_backup_directory_error_names_the_create_failure() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_directory_create_failed("denied"),
        "Could not create the backup directory: denied"
    );
}

#[test]
fn english_hub_backup_missing_error_names_the_backup() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_missing("morning"),
        "Backup 'morning' is missing"
    );
}

#[test]
fn english_hub_backup_exists_error_names_the_backup() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_exists("morning"),
        "Backup 'morning' already exists"
    );
}

#[test]
fn english_unknown_source_error_names_the_source() {
    let hub = english_hub();
    assert_eq!(hub.settings_unknown_source("src-1"), "unknown source src-1");
}

#[test]
fn english_source_removal_not_armed_error() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_source_removal_not_armed(),
        "no source removal is armed"
    );
}

#[test]
fn german_source_removal_not_armed_error() {
    let mut hub = english_hub();
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_source_removal_not_armed(),
        "Keine Quellen-Trennung vorbereitet"
    );
}

#[test]
fn english_hub_backup_profile_error_rejects_an_invalid_path() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_path_invalid(),
        "Teams profile path is invalid"
    );
}

#[test]
fn english_hub_backup_profile_error_names_a_damaged_profile() {
    let hub = english_hub();
    assert_eq!(
        hub.settings_hub_backup_profile_damaged(),
        "Teams profile in the backup is damaged"
    );
}
