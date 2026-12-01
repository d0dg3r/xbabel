use xbabel_core::AccountId;
use xbabel_slack::slack_secret_key;

#[test]
fn slack_secret_key_scopes_token_to_account_pair() {
    let account_id = AccountId("slack-1".into());
    assert_eq!(
        slack_secret_key(&account_id, "src-slack-1"),
        "slack:slack-1:src-slack-1"
    );
}
