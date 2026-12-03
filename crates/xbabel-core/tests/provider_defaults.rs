//! New Chat/Call/Presence methods default to a clear Unsupported error.

use xbabel_core::{
    AccountId, CallProvider, CallState, ChatLine, ChatProvider, ConversationSummary,
    PresenceProvider, PresenceStatus, ProviderError, ProviderErrorKind, SessionHealth,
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
        (err.kind == ProviderErrorKind::Unsupported),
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
        (err.kind == ProviderErrorKind::Unsupported),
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
        (err.kind == ProviderErrorKind::Unsupported),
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
        (err.kind == ProviderErrorKind::Unsupported),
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
        (err.kind == ProviderErrorKind::Unsupported),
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
        (err.kind == ProviderErrorKind::Unsupported)
            && err.message.contains("search_directory_people"),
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
        (err.kind == ProviderErrorKind::Unsupported)
            && err.message.contains("open_directory_person"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_edit_message_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .edit_message("19:chat@unq.gbl.spaces", "1000", "fixed")
        .expect_err("default must reject edit_message");
    assert!(
        (err.kind == ProviderErrorKind::Unsupported) && err.message.contains("edit_message"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_soft_delete_message_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .soft_delete_message("19:chat@unq.gbl.spaces", "1000")
        .expect_err("default must reject soft_delete_message");
    assert!(
        (err.kind == ProviderErrorKind::Unsupported) && err.message.contains("soft_delete_message"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_undo_delete_message_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .undo_delete_message("19:chat@unq.gbl.spaces", "1000")
        .expect_err("default must reject undo_delete_message");
    assert!(
        (err.kind == ProviderErrorKind::Unsupported) && err.message.contains("undo_delete_message"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_set_typing_defaults_to_unsupported() {
    let mut chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .set_typing("19:chat@unq.gbl.spaces", true)
        .expect_err("default must reject set_typing");
    assert!(
        (err.kind == ProviderErrorKind::Unsupported) && err.message.contains("set_typing"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_typing_hints_defaults_to_unsupported() {
    let chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .typing_hints("19:chat@unq.gbl.spaces")
        .expect_err("default must reject typing_hints");
    assert!(
        (err.kind == ProviderErrorKind::Unsupported) && err.message.contains("typing_hints"),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn chat_read_receipts_defaults_to_unsupported() {
    let chat = StubChat {
        account_id: AccountId("stub".into()),
    };
    let err = chat
        .read_receipts("19:chat@unq.gbl.spaces")
        .expect_err("default must reject read_receipts");
    assert!(
        (err.kind == ProviderErrorKind::Unsupported) && err.message.contains("read_receipts"),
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
        (err.kind == ProviderErrorKind::Unsupported),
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
        (err.kind == ProviderErrorKind::Unsupported),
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
        (err.kind == ProviderErrorKind::Unsupported),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn call_dispatch_command_defaults_to_unsupported() {
    use xbabel_core::{
        CallCommand, CallEndKind, CallEvent, CallProgress, CallRenegotiationKind, CallStartMedia,
        CallTarget, IncomingCallOffer, Participant,
    };

    let mut call = StubCall {
        account_id: AccountId("stub-call".into()),
    };
    let command = CallCommand::Dial {
        target: CallTarget::People {
            conversation_id: "19:ada_me@unq.gbl.spaces".into(),
            callees: vec![Participant {
                id: "ada-oid".into(),
                display_name: "Ada Lovelace".into(),
                email: Some("ada@contoso.example".into()),
            }],
        },
        media: CallStartMedia::Video,
    };
    let err = call
        .dispatch_call_command(command)
        .expect_err("default must reject dispatch_call_command");
    assert!(
        (err.kind == ProviderErrorKind::Unsupported)
            && err.message.contains("dispatch_call_command"),
        "unexpected message: {}",
        err.message
    );
    assert!(call.drain_call_events().is_empty());
    assert!(!call.is_muted());
    assert!(!call.active_camera());

    // Verify framework-free event variants exist and carry expected payloads.
    let progress = CallEvent::Progress(CallProgress::Ringing);
    let offer = CallEvent::IncomingRing(IncomingCallOffer {
        ring_id: 42,
        caller: Participant {
            id: "ada-oid".into(),
            display_name: "Ada Lovelace".into(),
            email: None,
        },
        conversation_id: Some("19:ada_me@unq.gbl.spaces".into()),
        video: true,
        is_group: false,
        subject: None,
    });
    let renego = CallEvent::Renegotiating {
        kind: CallRenegotiationKind::Camera,
        active: true,
    };
    let ended = CallEvent::RingEnded {
        ring_id: 42,
        kind: CallEndKind::Cancelled,
        answered_by: None,
    };
    assert_ne!(progress, offer);
    assert_ne!(renego, ended);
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
        (err.kind == ProviderErrorKind::Unsupported),
        "unexpected message: {}",
        err.message
    );
}

#[test]
fn provider_error_kinds_are_typed_not_matched_by_sentence() {
    assert_eq!(
        ProviderError::unsupported("x").kind,
        ProviderErrorKind::Unsupported
    );
    assert_eq!(
        ProviderError::not_researched("y").kind,
        ProviderErrorKind::NotResearched
    );
    assert_eq!(ProviderError::new("boom").kind, ProviderErrorKind::Other);
    assert!(ProviderError::unsupported("x").is_gated());
    assert!(ProviderError::not_researched("y").is_gated());
    assert!(!ProviderError::new("nicht unterstützt: fake").is_gated());
}
