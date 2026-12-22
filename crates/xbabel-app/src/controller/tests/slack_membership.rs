use super::*;

fn slack_direct(account_id: &AccountId, context: ContextKind, title: &str) -> ConversationSummary {
    ConversationSummary {
        id: "D001".into(),
        account_id: account_id.clone(),
        context,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn slack_group(account_id: &AccountId, context: ContextKind, title: &str) -> ConversationSummary {
    ConversationSummary {
        id: "G001".into(),
        account_id: account_id.clone(),
        context,
        kind: ConversationKind::Group,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

#[test]
fn slack_direct_is_on_chat_list_rows_after_refresh() {
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![slack_direct(&slack_account, ContextKind::Work, "Ada")];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();

    let titles: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Ada".to_string()]);
}

#[test]
fn slack_group_is_on_group_list_rows_after_refresh() {
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![slack_group(&slack_account, ContextKind::Work, "ops")];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();

    let titles: Vec<_> = hub
        .group_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["ops".to_string()]);
}

#[test]
fn public_slack_channel_is_on_neither_chats_nor_groups() {
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![
        slack_direct(&slack_account, ContextKind::Work, "Ada"),
        ConversationSummary {
            id: "C9".into(),
            account_id: slack_account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Channel,
            title: "general".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        },
    ];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();

    let chat_titles: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    let group_titles: Vec<_> = hub
        .group_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(!chat_titles.iter().any(|title| title == "general"));
    assert!(!group_titles.iter().any(|title| title == "general"));
}

#[test]
fn slack_account_channels_stay_empty_after_refresh() {
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![slack_direct(&slack_account, ContextKind::Work, "Ada")];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();

    assert!(hub.channel_list_rows().is_empty());
}

#[test]
fn context_work_hides_a_personal_slack_conversation() {
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Personal);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![slack_direct(
        &slack_account,
        ContextKind::Personal,
        "Home Ada",
    )];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();
    hub.set_context_filter(ContextFilter::Work);

    assert!(
        hub.chat_list_rows()
            .iter()
            .all(|row| row.title != "Home Ada")
    );
}

#[test]
fn context_all_shows_a_personal_slack_conversation() {
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Personal);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![slack_direct(
        &slack_account,
        ContextKind::Personal,
        "Home Ada",
    )];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();
    hub.set_context_filter(ContextFilter::All);

    let titles: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Home Ada".to_string()]);
}

#[test]
fn area_rail_keeps_today_calendar_chats_groups_channels_personen_calls_drafts_settings() {
    let (hub, _) = boot_slack_hub(ContextKind::Work);
    let sections: Vec<HubSection> = hub.area_rail().iter().map(|entry| entry.section).collect();
    assert_eq!(
        sections,
        vec![
            HubSection::Today,
            HubSection::Calendar,
            HubSection::Chats,
            HubSection::Groups,
            HubSection::Channels,
            HubSection::Personen,
            HubSection::Calls,
            HubSection::Drafts,
            HubSection::Settings,
        ]
    );
}

#[test]
fn slack_list_error_keeps_cached_slack_rows() {
    use xbabel_core::ProviderError;
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![slack_direct(&slack_account, ContextKind::Work, "Keep Me")];
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();

    let mut failing = FakeSlackChatProvider::new(slack_account);
    failing.list_error = Some(ProviderError::new("slack list down"));
    hub.attach_chat_provider(Box::new(failing));
    hub.refresh_live_inbox();

    let titles: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Keep Me".to_string()]);
}

#[test]
fn slack_list_error_does_not_wipe_teams_rows() {
    use xbabel_core::{ProviderError, SessionHealth};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![slack_direct(&slack_account, ContextKind::Work, "Slack Ada")];
    hub.attach_chat_provider(Box::new(slack));

    let teams = AccountId("teams:personal:2".into());
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: teams.clone(),
        health: SessionHealth::Connected,
        conversations: Ok(vec![chat_summary(
            "home",
            "teams:personal:2",
            ContextKind::Work,
            ConversationKind::Direct,
            "Home",
            0,
            "yo",
        )]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();

    let mut failing = FakeSlackChatProvider::new(slack_account);
    failing.list_error = Some(ProviderError::new("slack list down"));
    hub.attach_chat_provider(Box::new(failing));
    hub.refresh_live_inbox();

    let titles: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert!(titles.iter().any(|title| title == "Home"));
}
