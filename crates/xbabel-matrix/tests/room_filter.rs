use xbabel_core::{AccountId, ContextKind, ConversationKind, ConversationSummary, PresenceStatus};
use xbabel_matrix::filter_inbox_conversations;

fn summary(
    id: &str,
    kind: ConversationKind,
    title: &str,
    account: &str,
    context: ContextKind,
) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        context,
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
fn filter_inbox_keeps_dms_and_private_groups_drops_channels() {
    let account = "matrix-1";
    let kept = filter_inbox_conversations(&[
        summary(
            "!dm:example.test",
            ConversationKind::Direct,
            "Ada",
            account,
            ContextKind::Personal,
        ),
        summary(
            "!group:example.test",
            ConversationKind::Group,
            "Homelab Ops",
            account,
            ContextKind::Personal,
        ),
        summary(
            "!lobby:example.test",
            ConversationKind::Channel,
            "#general",
            account,
            ContextKind::Personal,
        ),
    ]);
    let titles: Vec<_> = kept.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, vec!["Ada", "Homelab Ops"]);
}
