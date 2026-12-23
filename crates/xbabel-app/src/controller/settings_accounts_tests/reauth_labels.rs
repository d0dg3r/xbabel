//! The secret label and the failure sentence of «Erneut anmelden».

use super::*;

fn hub_in(language: &str) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub
}

/// Connects one **Account** of this **Provider** through its own connect form.
fn connected(hub: &mut HubController, kind: OnboardingProviderKind) -> AccountId {
    use OnboardingProviderKind as Kind;
    hub.select_onboarding_provider(kind);
    let url = match kind {
        Kind::Imap => "imap.example.test",
        Kind::SipVoip => "sip:pbx.example.test",
        _ => "https://server.example.test",
    };
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, url);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, "@ada:example.test");
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Secret, "secret-words");
    let context = ContextKind::Work;
    match kind {
        Kind::Imap => hub.connect_imap_from_onboarding(context),
        Kind::CardDav => hub.connect_carddav_from_onboarding(context),
        Kind::SipVoip => hub.connect_sip_from_onboarding(context),
        Kind::Matrix => hub.connect_matrix_from_onboarding(context),
        Kind::NextcloudTalk => hub.connect_talk_from_onboarding(context),
        Kind::Slack => hub
            .add_slack_account(
                "Example Slack",
                "T0EXAMPLE",
                "Example",
                "U0EXAMPLE",
                "xoxp-example",
                context,
            )
            .map_err(|err| err.to_string()),
        _ => {
            let calendar_url = match kind {
                Kind::AppleIcloud => "https://caldav.icloud.com/1/calendars/home/",
                Kind::Nextcloud => "https://cloud.example.test/remote.php/dav/calendars/ada/",
                _ => "https://caldav.example.test/ada/",
            };
            hub.finish_caldav_connect(
                Ok(vec![xbabel_calendar::caldav::DiscoveredCalendar {
                    name: "Home".into(),
                    url: calendar_url.into(),
                    color_hex: "#F5C542".into(),
                    writable: true,
                }]),
                "Home",
                "ada@example.test",
                "secret-words",
                context,
            )
        }
    }
    .expect("connected");
    hub.config().accounts.last().expect("account").id.clone()
}

fn secret_label(language: &str, kind: OnboardingProviderKind) -> Option<String> {
    let mut hub = hub_in(language);
    let account_id = connected(&mut hub, kind);
    hub.settings_account_reauthentication_form(&account_id)
        .expect("reauth form")
        .secret_label
}

#[test]
fn reauthentication_labels_the_secret_like_the_connect_form() {
    use OnboardingProviderKind as Kind;
    let cases = [
        (
            Kind::AppleIcloud,
            "App-specific password",
            "App-spezifisches Passwort",
        ),
        (Kind::Nextcloud, "App password", "App-Passwort"),
        (Kind::NextcloudTalk, "App password", "App-Passwort"),
        (Kind::CustomCaldav, "Password", "Passwort"),
        (Kind::Imap, "Password", "Passwort"),
        (Kind::CardDav, "Password", "Passwort"),
        (Kind::SipVoip, "SIP password", "SIP-Passwort"),
        (Kind::Matrix, "Matrix access token", "Matrix-Zugriffstoken"),
        (
            Kind::Slack,
            "Slack User OAuth Token",
            "Slack User OAuth Token",
        ),
    ];
    for (kind, english, german) in cases {
        assert_eq!(
            secret_label("en", kind).as_deref(),
            Some(english),
            "{kind:?}"
        );
        assert_eq!(
            secret_label("de", kind).as_deref(),
            Some(german),
            "{kind:?}"
        );
    }
}

#[test]
fn an_unknown_reauthentication_failure_is_one_sentence_without_the_raw_text() {
    for (language, sentence) in [
        (
            "en",
            "Signing in again failed. The stored secret is unchanged.",
        ),
        (
            "de",
            "Erneut anmelden ist fehlgeschlagen. Das gespeicherte Geheimnis bleibt unverändert.",
        ),
    ] {
        let hub = hub_in(language);
        assert_eq!(
            hub.settings_reauthentication_failure("invalid_auth {\"ok\":false}"),
            sentence
        );
    }
}

#[test]
fn a_refused_slack_token_keeps_its_own_failure_sentence() {
    let mut hub = hub_in("en");
    let account_id = connected(&mut hub, OnboardingProviderKind::Slack);
    let err = hub
        .commit_settings_account_reauthentication(&account_id, "xoxe.xoxp-example")
        .expect_err("rotated token");
    let shown = hub.settings_reauthentication_failure(&err.to_string());
    assert_eq!(shown, hub.settings_slack_token_type_refused());
    assert_eq!(hub.config().accounts[0].id, account_id);
}

#[test]
fn settings_shell_draws_the_fixed_identity_and_the_catalog_secret_label() {
    let block: String = include_str!("../../ui_settings/account_reauthentication.rs")
        .split_whitespace()
        .collect();
    assert!(block.contains(".child(form.identity)"));
    assert!(block.contains("form.secret_label"));
    assert!(block.contains("Input::new(&self.reauth_secret_input)"));
    let accounts: String = include_str!("../../ui_settings/accounts.rs")
        .split_whitespace()
        .collect();
    assert!(accounts.contains("self.account_reauthentication_block(&account_id)"));
    assert!(accounts.contains("self.hub.settings_reauthentication_failure("));
    let tick: String = include_str!("../../hub_tick.rs")
        .split_whitespace()
        .collect();
    assert!(tick.contains("self.hub.settings_reauthentication_failure("));
}
