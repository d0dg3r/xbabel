use xbabel_core::AccountId;
use xbabel_talk::talk_secret_key;

#[test]
fn talk_secret_key_scopes_app_password_to_account_pair() {
    let account_id = AccountId("talk-1".into());
    assert_eq!(
        talk_secret_key(&account_id, "src-talk-1"),
        "talk:talk-1:src-talk-1"
    );
}
