use xbabel_core::{
    AccountId, ChatProvider, ContextKind, ConversationKind, ConversationSummary, SessionHealth,
};
use xbabel_slack::FakeSlackChatProvider;

#[test]
fn fake_slack_provider_reports_connected_health() {
    let account_id = AccountId("slack-1".into());
    let provider = FakeSlackChatProvider::new(account_id.clone());
    assert_eq!(provider.account_id(), &account_id);
    assert_eq!(provider.session_health(), SessionHealth::Connected);
}

#[test]
fn fake_slack_mark_read_clears_unread_count() {
    let account_id = AccountId("slack-1".into());
    let mut provider = FakeSlackChatProvider::new(account_id.clone());
    provider.conversations = vec![ConversationSummary {
        id: "C123".into(),
        account_id,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 3,
        latest_line: "ping".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    provider.mark_read("C123").expect("mark_read");
    assert_eq!(provider.conversations[0].unread_count, 0);
}

#[test]
fn fake_slack_lists_seeded_conversations() {
    let account_id = AccountId("slack-1".into());
    let mut provider = FakeSlackChatProvider::new(account_id.clone());
    provider.conversations = vec![ConversationSummary {
        id: "D456".into(),
        account_id,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Bea".into(),
        unread_count: 1,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    let listed = provider.list_conversations().expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "D456");
}

#[test]
fn fake_slack_returns_seeded_latest_messages() {
    use xbabel_core::ChatLine;

    let account_id = AccountId("slack-1".into());
    let mut provider = FakeSlackChatProvider::new(account_id);
    provider.messages.insert(
        "C123".into(),
        vec![ChatLine {
            id: "1".into(),
            body: "hello".into(),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: false,
        }],
    );
    let lines = provider.latest_messages("C123").expect("messages");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].body, "hello");
}

#[test]
fn fake_slack_load_more_stays_empty_when_there_is_no_older_page() {
    let account_id = AccountId("slack-1".into());
    let mut provider = FakeSlackChatProvider::new(account_id.clone());
    provider.conversations = vec![ConversationSummary {
        id: "D456".into(),
        account_id,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Bea".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];

    let more = provider
        .load_more_conversations()
        .expect("one-shot load-more");

    assert!(more.is_empty());
}

#[test]
fn fake_slack_conversation_list_stays_the_one_held_conversation() {
    let account_id = AccountId("slack-1".into());
    let mut provider = FakeSlackChatProvider::new(account_id.clone());
    provider.conversations = vec![ConversationSummary {
        id: "D456".into(),
        account_id,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Bea".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];

    let listed = provider
        .conversation_list()
        .expect("one-shot conversation list");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "D456");
    assert_eq!(listed[0].title, "Bea");
}

#[test]
fn fake_slack_send_text_records_outbound_message() {
    let account_id = AccountId("slack-1".into());
    let mut provider = FakeSlackChatProvider::new(account_id);
    provider.send_text("C123", "pong").expect("send");
    assert_eq!(provider.sent, vec![("C123".into(), "pong".into())]);
}
