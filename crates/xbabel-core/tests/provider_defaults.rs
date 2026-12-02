//! New Chat/Call/Presence methods default to a clear Unsupported error.

use xbabel_core::{
    AccountId, CallProvider, CallState, ChatLine, ChatProvider, ConversationSummary,
    PresenceProvider, PresenceStatus, ProviderError, SessionHealth,
};

struct StubChat {
    account_id: AccountId,
}

impl ChatProvider for StubChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(Vec::new())
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn chat_list_channels_defaults_to_unsupported() {
    let chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .list_channels()
        .expect_err("default must reject list_channels");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_add_reaction_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .add_reaction("19:chat@unq.gbl.spaces", "1000", "👍")
        .expect_err("default must reject add_reaction");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_remove_reaction_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .remove_reaction("19:chat@unq.gbl.spaces", "1000", "👍")
        .expect_err("default must reject remove_reaction");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_invoke_card_action_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .invoke_card_action(
            "19:chat@unq.gbl.spaces",
            "1000",
            "messageback",
            r#"{"type":"submit"}"#,
        )
        .expect_err("default must reject invoke_card_action");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_send_gif_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .send_gif(
            "19:chat@unq.gbl.spaces",
            "https://media0.giphy.com/media/a/giphy.gif",
            "Wave",
        )
        .expect_err("default must reject send_gif");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_search_directory_people_defaults_to_unsupported() {
    let chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .search_directory_people("Ada")
        .expect_err("default must reject search_directory_people");
    assert!(
        err.message.contains("nicht unterstützt") && err.message.contains("search_directory_people"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_open_directory_person_defaults_to_unsupported() {
    use xbabel_core::DirectoryPerson;

    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let person = DirectoryPerson {
        id: "ada".into(),
        account_id: AccountId("stub".into()),
        display_name: "Ada".into(),
        email: Some("ada@example.com".into()),
    };
    let err = chat
        .open_directory_person(&person)
        .expect_err("default must reject open_directory_person");
    assert!(
        err.message.contains("nicht unterstützt") && err.message.contains("open_directory_person"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_create_scheduled_message_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .create_scheduled_message("19:chat@unq.gbl.spaces", "later", 1_791_784_800)
        .expect_err("default must reject create_scheduled_message");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_cancel_scheduled_message_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .cancel_scheduled_message("draft-1")
        .expect_err("default must reject cancel_scheduled_message");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

struct StubCall {
    account_id: AccountId,
}

impl CallProvider for StubCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        None
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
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

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn call_join_meeting_defaults_to_unsupported() {
    let mut call = StubCall {
        account_id: AccountId("stub-call".into()),
    };
    let err = call
        .join_meeting("https://teams.microsoft.com/l/meetup-join/x")
        .expect_err("default must reject join_meeting");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}

struct StubPresence {
    account_id: AccountId,
}

impl PresenceProvider for StubPresence {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
        Ok(PresenceStatus::Available)
    }
}

#[test]
fn presence_for_participant_defaults_to_unsupported() {
    let presence = StubPresence {
        account_id: AccountId("stub-presence".into()),
    };
    let err = presence
        .presence_for_participant("participant-1")
        .expect_err("default must reject presence_for_participant");
    assert!(
        err.message.contains("nicht unterstützt"),
        "unexpected message: {}",
        err.message
    );
}
