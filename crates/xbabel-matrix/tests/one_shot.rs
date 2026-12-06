use xbabel_core::{AccountId, ChatProvider, ContextKind, ConversationKind, ConversationSummary};
use xbabel_matrix::FakeMatrixChatProvider;

#[test]
fn fake_matrix_load_more_stays_empty_when_there_is_no_older_page() {
    let account_id = AccountId("matrix-1".into());
    let mut provider = FakeMatrixChatProvider::new(account_id.clone());
    provider.conversations = vec![ConversationSummary {
        id: "!ada:example.org".into(),
        account_id,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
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
