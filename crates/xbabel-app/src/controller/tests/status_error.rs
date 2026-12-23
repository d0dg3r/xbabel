//! Chats, Calls and the Call cockpit show one localized sentence per failure kind.
//! The raw **Provider** text stays in the log.

use super::*;
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

const RAW_SEARCH: &str = "no fresh token for https://graph.microsoft.com/User.Read";

fn teams_hub_with_directory_error(language: InterfaceLanguage) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(language).expect("language");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
            .with_directory_search_error(RAW_SEARCH),
    );
    let _ = hub.search_directory_in_context("Ada");
    hub
}

#[test]
fn directory_search_failure_shows_a_german_sentence_without_the_raw_text() {
    let hub = teams_hub_with_directory_error(InterfaceLanguage::German);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Die Personensuche von Teams antwortet gerade nicht. Chats und Anrufe funktionieren weiter."
        )
    );
}

#[test]
fn directory_search_failure_shows_an_english_sentence_without_the_raw_text() {
    let hub = teams_hub_with_directory_error(InterfaceLanguage::English);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams people search is not answering right now. Chats and calls still work.")
    );
}

const RAW_INBOX: &str = "browser protocol error: page script failed: SecurityError: Failed to read the 'localStorage' property from 'Window'\n    at <anonymous>:127:4";

struct ListFailsChat {
    account_id: AccountId,
}

impl ChatProvider for ListFailsChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Err(ProviderError::new(RAW_INBOX))
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn teams_hub_with_inbox_error(language: InterfaceLanguage) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(language).expect("language");
    hub.attach_chat_provider(Box::new(ListFailsChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.refresh_live_inbox();
    hub
}

#[test]
fn inbox_failure_shows_a_german_sentence_without_the_raw_text() {
    let hub = teams_hub_with_inbox_error(InterfaceLanguage::German);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Die Chats von Teams lassen sich gerade nicht laden. Bereits geladene Chats und Anrufe bleiben verfügbar."
        )
    );
}

#[test]
fn inbox_failure_shows_an_english_sentence_without_the_raw_text() {
    let hub = teams_hub_with_inbox_error(InterfaceLanguage::English);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams chats cannot load right now. Chats already loaded and calls stay available.")
    );
}

const RAW_TAB_GONE: &str = "no open Teams or Outlook tab in the browser";

fn teams_hub_whose_session_lost_its_tab(language: InterfaceLanguage) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(language).expect("language");
    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id: AccountId("teams-org".into()),
        message: RAW_TAB_GONE.to_string(),
    });
    hub
}

#[test]
fn a_teams_session_without_its_tab_shows_the_german_sign_in_sentence() {
    let hub = teams_hub_whose_session_lost_its_tab(InterfaceLanguage::German);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams braucht eine neue Anmeldung. Bereits geladene Chats bleiben sichtbar.")
    );
}

#[test]
fn a_teams_session_without_its_tab_shows_the_english_sign_in_sentence() {
    let hub = teams_hub_whose_session_lost_its_tab(InterfaceLanguage::English);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams needs you to sign in again. Chats already loaded stay visible.")
    );
}

#[test]
fn a_failed_teams_session_shows_the_inbox_sentence_without_the_browser_text() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id: AccountId("teams-org".into()),
        message: RAW_INBOX.to_string(),
    });

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams chats cannot load right now. Chats already loaded and calls stay available.")
    );
}

#[test]
fn a_directory_search_failure_shows_ahead_of_an_inbox_failure() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new())
            .with_directory_search_error(RAW_SEARCH),
    );
    hub.attach_chat_provider(Box::new(ListFailsChat {
        account_id: AccountId("teams-personal".into()),
    }));
    hub.refresh_live_inbox();
    let _ = hub.search_directory_in_context("Ada");
    assert!(hub.chat_error().is_some());

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams people search is not answering right now. Chats and calls still work.")
    );
}

#[test]
fn the_raw_status_error_is_logged_once_per_change_not_every_tick() {
    let mut hub = teams_hub_with_inbox_error(InterfaceLanguage::English);
    let _ = crate::controller::chats::take_written_error_log_lines();

    hub.refresh_stream(12);
    hub.refresh_search();
    hub.refresh_stream(12);

    assert_eq!(
        crate::controller::chats::take_written_error_log_lines(),
        vec![format!("xbabel-status-error {RAW_INBOX}")]
    );
}

#[test]
fn inbox_failure_on_channels_names_channels_in_german() {
    let mut hub = teams_hub_with_inbox_error(InterfaceLanguage::German);
    hub.set_section(HubSection::Channels);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Die Kanäle von Teams lassen sich gerade nicht laden. Bereits geladene Kanäle und Anrufe bleiben verfügbar."
        )
    );
}

#[test]
fn inbox_failure_on_channels_names_channels_in_english() {
    let mut hub = teams_hub_with_inbox_error(InterfaceLanguage::English);
    hub.set_section(HubSection::Channels);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Teams channels cannot load right now. Channels already loaded and calls stay available."
        )
    );
}

#[test]
fn sign_in_sentence_on_channels_names_channels_in_german() {
    let mut hub = teams_hub_whose_session_lost_its_tab(InterfaceLanguage::German);
    hub.set_section(HubSection::Channels);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams braucht eine neue Anmeldung. Bereits geladene Kanäle bleiben sichtbar.")
    );
}

#[test]
fn sign_in_sentence_on_channels_names_channels_in_english() {
    let mut hub = teams_hub_whose_session_lost_its_tab(InterfaceLanguage::English);
    hub.set_section(HubSection::Channels);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams needs you to sign in again. Channels already loaded stay visible.")
    );
}

#[test]
fn directory_search_failure_on_channels_names_channels_in_german() {
    let mut hub = teams_hub_with_directory_error(InterfaceLanguage::German);
    hub.set_section(HubSection::Channels);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Die Personensuche von Teams antwortet gerade nicht. Kanäle und Anrufe funktionieren weiter."
        )
    );
}

#[test]
fn directory_search_failure_on_channels_names_channels_in_english() {
    let mut hub = teams_hub_with_directory_error(InterfaceLanguage::English);
    hub.set_section(HubSection::Channels);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams people search is not answering right now. Channels and calls still work.")
    );
}

const RAW_LATER_PAGE: &str = "chatsvc HTTP 500 for https://teams.microsoft.com/api/chatsvc/emea/v1/users/ME/conversations?startTime=1";

fn teams_hub_whose_later_inbox_page_failed(language: InterfaceLanguage) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(language).expect("language");
    let mut chat = paged_chat(
        "teams-org",
        vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
    );
    chat.older_error = Some(RAW_LATER_PAGE.to_string());
    hub.attach_chat_provider(Box::new(chat));
    hub.refresh_live_inbox();
    hub.load_more_conversations();
    assert_eq!(hub.chat_error(), Some(RAW_LATER_PAGE));
    hub
}

#[test]
fn a_later_inbox_page_failure_shows_the_german_inbox_sentence_without_the_raw_text() {
    let hub = teams_hub_whose_later_inbox_page_failed(InterfaceLanguage::German);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some(
            "Die Chats von Teams lassen sich gerade nicht laden. Bereits geladene Chats und Anrufe bleiben verfügbar."
        )
    );
}

#[test]
fn a_later_inbox_page_failure_shows_the_english_inbox_sentence_without_the_raw_text() {
    let hub = teams_hub_whose_later_inbox_page_failed(InterfaceLanguage::English);

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Teams chats cannot load right now. Chats already loaded and calls stay available.")
    );
}

const RAW_ACTION: &str = "chatsvc HTTP 403 for https://teams.microsoft.com/api/chatsvc/emea/v1/users/ME/conversations/19:ada@unq.gbl.spaces/messages";
const RAW_CALL: &str = "calling agent: mixer refused the offer (code 487, subcode 540200)";
const ACTION_FAILED_DE: &str = "Das hat gerade nicht geklappt. Versuche es gleich noch einmal.";
const ACTION_FAILED_EN: &str = "That did not work just now. Try again in a moment.";

/// Lists one direct **Conversation**; every action on it fails with a raw **Provider** text.
struct ActionFailsChat {
    account_id: AccountId,
    failed: Vec<xbabel_core::FinishedChatAction>,
}

impl ChatProvider for ActionFailsChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![archive_summary(
            "teams-org",
            ContextKind::Work,
            "19:ada@unq.gbl.spaces",
            "Ada Lovelace",
            ConversationKind::Direct,
        )])
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new(RAW_ACTION))
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn begin_chat_action(
        &mut self,
        _: xbabel_core::ChatAction,
    ) -> Option<xbabel_core::ChatActionTicket> {
        let ticket = xbabel_core::ChatActionTicket(self.failed.len() as u64 + 1);
        self.failed.push(xbabel_core::FinishedChatAction {
            ticket,
            result: Err(ProviderError::new(RAW_ACTION)),
        });
        Some(ticket)
    }
    fn take_finished_chat_actions(&mut self) -> Vec<xbabel_core::FinishedChatAction> {
        std::mem::take(&mut self.failed)
    }
}

/// Every dial fails with a raw **Provider** text.
struct DialFails {
    account_id: AccountId,
}

impl CallProvider for DialFails {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        None
    }
    fn place_call(&mut self, _: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new(RAW_CALL))
    }
    fn place_call_with_media(
        &mut self,
        _: &str,
        _: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::new(RAW_CALL))
    }
    fn dispatch_call_command(&mut self, _: xbabel_core::CallCommand) -> Result<(), ProviderError> {
        Err(ProviderError::new(RAW_CALL))
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn set_muted(&mut self, _: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn teams_hub_with_one_listed_direct(language: InterfaceLanguage) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(language).expect("language");
    hub.attach_chat_provider(Box::new(ActionFailsChat {
        account_id: AccountId("teams-org".into()),
        failed: Vec::new(),
    }));
    hub.attach_call_provider(Box::new(DialFails {
        account_id: AccountId("teams-org".into()),
    }));
    hub.refresh_live_inbox();
    hub
}

fn teams_hub_whose_edit_failed(language: InterfaceLanguage) -> HubController {
    let mut hub = teams_hub_with_one_listed_direct(language);
    hub.edit_open_message("19:ada@unq.gbl.spaces", "m-1", "Hallo")
        .expect("edit starts");
    hub.poll_chat_actions();
    assert_eq!(hub.chat_error(), Some(RAW_ACTION));
    hub
}

fn teams_hub_whose_call_failed(language: InterfaceLanguage) -> HubController {
    let mut hub = teams_hub_with_one_listed_direct(language);
    let placed = hub.place_call("19:ada@unq.gbl.spaces");
    assert_eq!(placed.map_err(|err| err.message), Err(RAW_CALL.to_string()));
    hub
}

#[test]
fn an_action_error_shows_a_german_sentence_without_the_raw_text() {
    let hub = teams_hub_whose_edit_failed(InterfaceLanguage::German);

    assert_eq!(hub.shown_status_error().as_deref(), Some(ACTION_FAILED_DE));
}

#[test]
fn an_action_error_shows_an_english_sentence_without_the_raw_text() {
    let hub = teams_hub_whose_edit_failed(InterfaceLanguage::English);

    assert_eq!(hub.shown_status_error().as_deref(), Some(ACTION_FAILED_EN));
}

#[test]
fn a_call_error_shows_a_german_sentence_without_the_raw_text() {
    let hub = teams_hub_whose_call_failed(InterfaceLanguage::German);

    assert_eq!(hub.shown_status_error().as_deref(), Some(ACTION_FAILED_DE));
}

#[test]
fn a_call_error_shows_an_english_sentence_without_the_raw_text() {
    let hub = teams_hub_whose_call_failed(InterfaceLanguage::English);

    assert_eq!(hub.shown_status_error().as_deref(), Some(ACTION_FAILED_EN));
}

#[test]
fn provider_plain_names_are_shared_by_the_status_line_and_the_conversation_header() {
    use crate::controller::chats::provider_plain_name;
    let names: Vec<String> = [
        ProviderKind::TeamsOrg,
        ProviderKind::TeamsPersonal,
        ProviderKind::Slack,
        ProviderKind::Matrix,
        ProviderKind::NextcloudTalk,
        ProviderKind::Sip,
        ProviderKind::Jitsi,
        ProviderKind::GoogleMeet,
        ProviderKind::Zoom,
        ProviderKind::BigBlueButton,
        ProviderKind::ExternalPlugin("Rocket".into()),
    ]
    .iter()
    .map(provider_plain_name)
    .collect();

    assert_eq!(
        names,
        [
            "Teams",
            "Teams",
            "Slack",
            "Matrix",
            "Nextcloud Talk",
            "SIP",
            "Jitsi",
            "Google Meet",
            "Zoom",
            "BigBlueButton",
            "Rocket",
        ]
    );
}

#[test]
fn the_logged_status_error_keeps_the_host_and_drops_path_and_query() {
    let mut hub = teams_hub_with_directory_error(InterfaceLanguage::English);
    let _ = crate::controller::chats::take_written_error_log_lines();

    hub.refresh_stream(12);

    assert_eq!(
        crate::controller::chats::take_written_error_log_lines(),
        vec!["xbabel-status-error no fresh token for https://graph.microsoft.com/…".to_string()]
    );
}
