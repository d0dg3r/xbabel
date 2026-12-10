use super::*;

#[test]
fn personal_dead_signalling_shows_the_provider_error_without_dialing() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::CallStartMedia;
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct DeadPage;
    impl PersonalPageExchange for DeadPage {
        fn exchange(
            &mut self,
            _method: &str,
            _url: &str,
            _body: &serde_json::Value,
        ) -> Result<serde_json::Value, xbabel_core::ProviderError> {
            Err(xbabel_core::ProviderError::new("flightproxy unreachable"))
        }

        fn place_on_page(
            &mut self,
            _conversation_id: &str,
            _media: CallStartMedia,
        ) -> Result<(), xbabel_core::ProviderError> {
            Err(xbabel_core::ProviderError::new(
                "Personal page shows no call button for this Conversation",
            ))
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    hub.set_context_filter(ContextFilter::Personal);
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> =
        Rc::new(RefCell::new(Box::new(DeadPage)));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal,
        LivePersonalCallTransport::on_page(page),
    ));
    let rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");
    let err = hub
        .call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
        .expect_err("a dead route is not Dialing");
    assert!(
        err.message.contains("no call button"),
        "Hub must show the provider error, got {}",
        err.message
    );
    assert!(hub.call_banner().is_none());
    assert!(hub.active_stage().is_none());
}

#[test]
fn open_composer_identity_formats_account_and_provider_for_active_conversation() {
    let acct = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: acct.clone(),
            display_name: "joe@acme.example.com".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    assert_eq!(hub.open_composer_identity(), None);

    hub.cached_conversations.push(ConversationSummary {
        id: "19:mara".into(),
        account_id: acct,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Vance".into(),
        unread_count: 0,
        latest_line: "ok".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: Vec::new(),
    });

    let de = hub.open_composer_identity().expect("de identity");
    assert_eq!(de.prefix, "Antworten als");
    assert_eq!(de.account_provider, "joe@acme.example.com · Teams Org");
    assert_eq!(
        de.full_label,
        "Antworten als joe@acme.example.com · Teams Org"
    );

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let en = hub.open_composer_identity().expect("en identity");
    assert_eq!(en.prefix, "Reply as");
    assert_eq!(en.account_provider, "joe@acme.example.com · Teams Org");
    assert_eq!(en.full_label, "Reply as joe@acme.example.com · Teams Org");
}

#[test]
fn open_composer_identity_resolves_non_teams_slack_provider() {
    let slack_acct = AccountId("slack:1".into());
    let config = HubConfig {
        slack_accounts: vec![xbabel_core::SlackAccountConfig {
            id: "src-slack-1".into(),
            account_id: slack_acct.clone(),
            context: ContextKind::Work,
            name: "KMU-Hub".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "slack:C123".into(),
        account_id: slack_acct,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Vance".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: Some(PresenceStatus::InCall),
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "slack:C123".into(),
        lines: Vec::new(),
    });

    let identity = hub.open_composer_identity().expect("slack identity");
    assert_eq!(identity.account_provider, "slack:1 · Slack");
    assert_eq!(identity.full_label, "Antworten als slack:1 · Slack");

    let inspector = hub
        .open_context_inspector(1_764_871_440)
        .expect("inspector");
    assert_eq!(inspector.subtitle, "slack:1 · Slack");
}
