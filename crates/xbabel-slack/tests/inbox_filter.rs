use xbabel_core::{AccountId, ContextKind, ConversationKind, ConversationSummary, PresenceStatus};
use xbabel_slack::{filter_inbox_conversations, map_slack_conversation_kind};

#[test]
fn map_slack_keeps_im_mpim_and_private_as_direct_or_group() {
    assert_eq!(
        map_slack_conversation_kind(true, false, false),
        Some(ConversationKind::Direct)
    );
    assert_eq!(
        map_slack_conversation_kind(false, true, false),
        Some(ConversationKind::Group)
    );
    assert_eq!(
        map_slack_conversation_kind(false, false, true),
        Some(ConversationKind::Group)
    );
}

#[test]
fn map_slack_drops_public_channels() {
    assert_eq!(map_slack_conversation_kind(false, false, false), None);
}

fn summary(id: &str, kind: ConversationKind, title: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId("slack-1".into()),
        context: ContextKind::Work,
        kind,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None::<PresenceStatus>,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

#[test]
fn filter_inbox_keeps_direct_and_group_drops_public_channel_kind() {
    let kept = filter_inbox_conversations(&[
        summary("D001", ConversationKind::Direct, "Ada"),
        summary("G001", ConversationKind::Group, "#secret-ops"),
        summary("C999", ConversationKind::Channel, "#general"),
    ]);
    let titles: Vec<_> = kept.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, vec!["Ada", "#secret-ops"]);
}
