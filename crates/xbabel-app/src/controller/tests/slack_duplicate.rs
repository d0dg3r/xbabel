//! A second Slack **Account** with the same team id and user id is refused.

use super::*;

#[test]
fn adding_slack_account_with_same_team_and_user_is_refused_and_points_at_reauth() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_slack_account(
        "Homelab Slack",
        "T0DUPTEAM",
        "Dup Team",
        "U0DUPUSER",
        "xoxp-first-user-token",
        ContextKind::Work,
    )
    .expect("first");

    let err = hub
        .add_slack_account(
            "Homelab Slack again",
            "T0DUPTEAM",
            "Dup Team",
            "U0DUPUSER",
            "xoxp-second-user-token",
            ContextKind::Work,
        )
        .expect_err("same team and user must be refused");

    assert_eq!(hub.config().slack_accounts.len(), 1);
    assert_eq!(
        hub.settings_shown_message(&err.to_string()),
        "Dieser Slack-Account ist schon verbunden. Melde ihn unter «Erneut anmelden» neu an."
    );
}

#[test]
fn adding_slack_account_with_different_team_id_still_adds() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_slack_account(
        "Work Slack",
        "T0WORKTEAM",
        "Work Team",
        "U0SAMEUSER",
        "xoxp-work-user-token",
        ContextKind::Work,
    )
    .expect("first");
    hub.add_slack_account(
        "Other team",
        "T0OTHERTEAM",
        "Other Team",
        "U0SAMEUSER",
        "xoxp-other-team-token",
        ContextKind::Personal,
    )
    .expect("different team still adds");
    assert_eq!(hub.config().slack_accounts.len(), 2);
}

#[test]
fn adding_slack_account_with_different_user_id_still_adds() {
    use xbabel_store::InMemorySecretStore;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_slack_account(
        "Work Slack",
        "T0SAMETEAM",
        "Same Team",
        "U0FIRSTUSER",
        "xoxp-first-user-token",
        ContextKind::Work,
    )
    .expect("first");
    hub.add_slack_account(
        "Other user",
        "T0SAMETEAM",
        "Same Team",
        "U0OTHERUSER",
        "xoxp-other-user-token",
        ContextKind::Personal,
    )
    .expect("different user still adds");
    assert_eq!(hub.config().slack_accounts.len(), 2);
}
