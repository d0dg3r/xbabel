use super::*;

#[test]
fn incoming_live_typing_event_updates_open_typing_hints() {
    use xbabel_core::TypingHint;

    let (mut hub, org) = hub_with_org_call_and_chats();
    let hint = TypingHint {
        conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
        participant_id: "ada-guid".into(),
        display_name: "Ada".into(),
    };

    hub.apply_live_teams_event(LiveTeamsEvent::OrgTyping {
        account_id: org.clone(),
        hint: hint.clone(),
        active: true,
    });
    assert_eq!(
        hub.open_typing_hints("19:ada_me@unq.gbl.spaces")
            .expect("typing hints"),
        vec![hint.clone()]
    );

    hub.apply_live_teams_event(LiveTeamsEvent::OrgTyping {
        account_id: org,
        hint,
        active: false,
    });
    assert!(
        hub.open_typing_hints("19:ada_me@unq.gbl.spaces")
            .expect("typing hints")
            .is_empty()
    );
}

#[test]
fn clearing_personal_typing_leaves_the_chat_list_clear() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me-personal_mia-personal@unq.gbl.spaces";
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::connected(
        personal.clone(),
        vec![ConversationSummary {
            id: conversation_id.into(),
            account_id: personal,
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Mia Keller".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.refresh_live_inbox();

    let cleared = hub.set_open_typing(conversation_id, false);

    assert!(cleared.is_err());
    assert!(hub.chat_error().is_none());
}

#[test]
fn reaction_emoji_maps_teams_keys_to_unicode() {
    assert_eq!(format_reaction_emoji("heart"), "❤️");
    assert_eq!(format_reaction_emoji("like"), "👍");
    assert_eq!(format_reaction_emoji("laugh"), "😂");
}
