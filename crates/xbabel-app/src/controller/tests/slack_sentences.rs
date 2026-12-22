//! Slack list failures show catalog sentences on the Chats/Gruppen status line.

use super::*;
use xbabel_core::ProviderError;
use xbabel_slack::FakeSlackChatProvider;

fn slack_hub_with_list_error(raw: &str) -> HubController {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut failing = FakeSlackChatProvider::new(slack_account);
    failing.list_error = Some(ProviderError::new(raw));
    hub.attach_chat_provider(Box::new(failing));
    hub.refresh_live_inbox();
    hub
}

#[test]
fn slack_not_allowed_token_type_shows_the_german_token_type_sentence() {
    let hub = slack_hub_with_list_error("not_allowed_token_type");
    let shown = hub.shown_status_error().expect("status");
    assert_eq!(shown, "Slack braucht ein klassisches Benutzer-Token.");
    assert!(!shown.contains("not_allowed_token_type"));
}

#[test]
fn slack_missing_scope_shows_the_german_missing_scope_sentence() {
    let hub = slack_hub_with_list_error("missing_scope");
    let shown = hub.shown_status_error().expect("status");
    assert_eq!(
        shown,
        "Slack fehlen Berechtigungen. Ergänze die Benutzerrechte und melde dich neu an."
    );
    assert!(!shown.contains("missing_scope"));
}

#[test]
fn slack_list_failure_shows_the_german_list_sentence() {
    let hub = slack_hub_with_list_error("conversations.list failed");
    let shown = hub.shown_status_error().expect("status");
    assert_eq!(shown, "Die Slack-Chats lassen sich gerade nicht laden.");
    assert!(!shown.contains("conversations.list failed"));
}

#[test]
fn slack_users_conversations_failure_shows_the_german_list_sentence() {
    let hub = slack_hub_with_list_error("users.conversations failed");
    let shown = hub.shown_status_error().expect("status");
    assert_eq!(shown, "Die Slack-Chats lassen sich gerade nicht laden.");
    assert!(!shown.contains("users.conversations failed"));
}

#[test]
fn slack_not_allowed_token_type_shows_the_english_token_type_sentence() {
    let mut hub = slack_hub_with_list_error("not_allowed_token_type");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    let shown = hub.shown_status_error().expect("status");
    assert_eq!(shown, "Slack needs a classic user token.");
    assert!(!shown.contains("not_allowed_token_type"));
}

struct MatrixListFailsChat {
    account_id: AccountId,
}

impl ChatProvider for MatrixListFailsChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Err(ProviderError::new("matrix ping failed"))
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<xbabel_core::ChatLine>, ProviderError> {
        Ok(Vec::new())
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn matrix_list_failure_keeps_the_matrix_sentence_when_slack_did_not_fail() {
    let (mut hub, matrix_account) = boot_matrix_hub();
    let slack_id = hub
        .add_slack_account(
            "Slack",
            "T01234567",
            "example-team",
            "U0ABCDEF",
            "xoxp-token",
            ContextKind::Work,
        )
        .expect("slack");
    let slack_account = hub
        .config()
        .slack_accounts
        .iter()
        .find(|account| account.id == slack_id)
        .unwrap()
        .account_id
        .clone();
    hub.attach_chat_provider(Box::new(FakeSlackChatProvider::new(slack_account)));
    hub.attach_chat_provider(Box::new(MatrixListFailsChat {
        account_id: matrix_account,
    }));
    hub.refresh_live_inbox();

    let shown = hub.shown_status_error().expect("status");
    assert_eq!(
        shown,
        "Die Chats von Matrix lassen sich gerade nicht laden. Bereits geladene Chats und Anrufe bleiben verfügbar."
    );
    assert_ne!(shown, "Die Slack-Chats lassen sich gerade nicht laden.");
}
