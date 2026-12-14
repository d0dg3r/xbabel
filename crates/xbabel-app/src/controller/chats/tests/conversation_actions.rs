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
fn reaction_emoji_maps_teams_keys_to_unicode() {
    assert_eq!(format_reaction_emoji("heart"), "❤️");
    assert_eq!(format_reaction_emoji("like"), "👍");
    assert_eq!(format_reaction_emoji("laugh"), "😂");
}
