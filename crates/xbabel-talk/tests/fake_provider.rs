use xbabel_core::{AccountId, ChatProvider, SessionHealth};
use xbabel_talk::FakeTalkChatProvider;

#[test]
fn fake_talk_provider_reports_connected_health() {
    let account_id = AccountId("talk-1".into());
    let provider = FakeTalkChatProvider::new(account_id.clone());
    assert_eq!(provider.account_id(), &account_id);
    assert_eq!(provider.session_health(), SessionHealth::Connected);
}