//! Slack tokens print without the token (local-attack-surface 04, audit B10).

use xbabel_slack::SlackOauthTokens;

#[test]
fn slack_oauth_tokens_print_without_the_access_token() {
    let tokens = SlackOauthTokens {
        access_token: "xoxp-secret".into(),
        team_id: "T1".into(),
        team_name: "Team".into(),
        user_id: "U1".into(),
    };
    let shown = format!("{tokens:?}");
    assert!(!shown.contains("xoxp-secret"), "{shown}");
    assert!(shown.contains("T1"), "{shown}");
}
