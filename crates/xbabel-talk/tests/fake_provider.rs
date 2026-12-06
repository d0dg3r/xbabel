use xbabel_core::{
    AccountId, ChatProvider, ConversationKind, ConversationSummary, ProviderError, SessionHealth,
};
use xbabel_talk::FakeTalkChatProvider;

#[test]
fn fake_talk_provider_reports_connected_health() {
    let account_id = AccountId("talk-1".into());
    let provider = FakeTalkChatProvider::new(account_id.clone());
    assert_eq!(provider.account_id(), &account_id);
    assert_eq!(provider.session_health(), SessionHealth::Connected);
}

#[test]
fn fake_talk_mark_read_clears_unread_count() {
    let account_id = AccountId("talk-1".into());
    let mut provider = FakeTalkChatProvider::new(account_id.clone());
    provider.conversations = vec![ConversationSummary {
        id: "room".into(),
        account_id,
        context: xbabel_core::ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 4,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    provider.mark_read("room").expect("mark_read");
    assert_eq!(provider.conversations[0].unread_count, 0);
}

#[test]
fn fake_talk_load_more_stays_empty_when_there_is_no_older_page() {
    let account_id = AccountId("talk-1".into());
    let mut provider = FakeTalkChatProvider::new(account_id.clone());
    provider.conversations = vec![ConversationSummary {
        id: "room".into(),
        account_id,
        context: xbabel_core::ContextKind::Work,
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

#[test]
fn fake_talk_send_text_records_outbound_message() {
    let account_id = AccountId("talk-1".into());
    let mut provider = FakeTalkChatProvider::new(account_id);
    provider.send_text("room-token", "pong").expect("send");
    assert_eq!(provider.sent, vec![("room-token".into(), "pong".into())]);
}

#[test]
fn fake_talk_send_error_surfaces_from_send_text() {
    let account_id = AccountId("talk-1".into());
    let mut provider = FakeTalkChatProvider::new(account_id);
    provider.send_error = Some(ProviderError::new("talk send down"));
    let err = provider.send_text("room-token", "nope").expect_err("send");
    assert_eq!(err.message, "talk send down");
}

#[test]
fn fake_talk_history_error_surfaces_from_latest_messages() {
    let account_id = AccountId("talk-1".into());
    let mut provider = FakeTalkChatProvider::new(account_id);
    provider.history_error = Some(ProviderError::new("talk history down"));
    let err = provider.latest_messages("room").expect_err("history down");
    assert_eq!(err.message, "talk history down");
}
