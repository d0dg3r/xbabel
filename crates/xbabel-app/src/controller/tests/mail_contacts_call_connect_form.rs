//! IMAP, CardDAV, and SIP connect forms on the **Hub**.

use super::*;

const FORMS: [OnboardingProviderKind; 3] = [
    OnboardingProviderKind::Imap,
    OnboardingProviderKind::CardDav,
    OnboardingProviderKind::SipVoip,
];

fn hub_on(language: &str, kind: OnboardingProviderKind) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub.select_onboarding_provider(kind);
    hub
}

fn labels(hub: &HubController) -> Vec<String> {
    hub.settings_onboarding_form()
        .fields
        .into_iter()
        .map(|field| field.label)
        .collect()
}

fn fill(hub: &mut HubController, url: &str, username: &str, secret: &str) {
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, url);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Username, username);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Secret, secret);
}

fn connect(hub: &mut HubController, kind: OnboardingProviderKind) -> Result<String, String> {
    match kind {
        OnboardingProviderKind::Imap => hub.connect_imap_from_onboarding(ContextKind::Work),
        OnboardingProviderKind::CardDav => hub.connect_carddav_from_onboarding(ContextKind::Work),
        _ => hub.connect_sip_from_onboarding(ContextKind::Work),
    }
}

#[test]
fn imap_form_lists_hub_name_host_username_and_password() {
    let hub = hub_on("en", OnboardingProviderKind::Imap);
    assert_eq!(
        labels(&hub),
        [
            "Name",
            "IMAP host (optional :port)",
            "IMAP username",
            "IMAP password or app password"
        ]
    );
}

#[test]
fn carddav_form_lists_hub_name_address_username_and_password() {
    let hub = hub_on("en", OnboardingProviderKind::CardDav);
    assert_eq!(
        labels(&hub),
        [
            "Name",
            "CardDAV address",
            "CardDAV username",
            "CardDAV password or app password"
        ]
    );
}

#[test]
fn sip_form_lists_optional_hub_name_registrar_username_and_password() {
    let hub = hub_on("en", OnboardingProviderKind::SipVoip);
    assert_eq!(
        labels(&hub),
        [
            "Display name (optional)",
            "SIP registrar",
            "SIP username",
            "SIP password"
        ]
    );
}

#[test]
fn mail_contacts_and_call_forms_use_connect_and_no_color() {
    for kind in FORMS {
        let form = hub_on("en", kind).settings_onboarding_form();
        assert_eq!(form.primary_commit_label, "Connect", "{kind:?}");
        assert!(!form.show_connect_color, "{kind:?}");
        let form = hub_on("de", kind).settings_onboarding_form();
        assert_eq!(form.primary_commit_label, "Verbinden", "{kind:?}");
    }
}

#[test]
fn missing_mail_contacts_and_call_values_name_their_field() {
    let cases = [
        (
            OnboardingProviderKind::Imap,
            ("", "ada", "x"),
            "IMAP host is missing.",
            "Der IMAP-Host fehlt.",
        ),
        (
            OnboardingProviderKind::Imap,
            ("imap.example.test", "", "x"),
            "IMAP username is missing.",
            "Der IMAP-Benutzername fehlt.",
        ),
        (
            OnboardingProviderKind::Imap,
            ("imap.example.test", "ada", ""),
            "IMAP password is missing.",
            "Das IMAP-Passwort fehlt.",
        ),
        (
            OnboardingProviderKind::CardDav,
            ("", "ada", "x"),
            "CardDAV address is missing.",
            "Die CardDAV-Adresse fehlt.",
        ),
        (
            OnboardingProviderKind::CardDav,
            ("https://dav.example.test/", "", "x"),
            "CardDAV username is missing.",
            "Der CardDAV-Benutzername fehlt.",
        ),
        (
            OnboardingProviderKind::CardDav,
            ("https://dav.example.test/", "ada", ""),
            "CardDAV password is missing.",
            "Das CardDAV-Passwort fehlt.",
        ),
        (
            OnboardingProviderKind::SipVoip,
            ("", "ada", "x"),
            "SIP registrar is missing.",
            "Der SIP-Registrar fehlt.",
        ),
        (
            OnboardingProviderKind::SipVoip,
            ("sip:pbx.example.test", "", "x"),
            "SIP username is missing.",
            "Der SIP-Benutzername fehlt.",
        ),
        (
            OnboardingProviderKind::SipVoip,
            ("sip:pbx.example.test", "ada", ""),
            "SIP password is missing.",
            "Das SIP-Passwort fehlt.",
        ),
    ];
    for (kind, (url, username, secret), english, german) in cases {
        for (language, sentence) in [("en", english), ("de", german)] {
            let mut hub = hub_on(language, kind);
            fill(&mut hub, url, username, secret);
            assert_eq!(connect(&mut hub, kind), Err(sentence.to_string()));
            assert!(hub.config().accounts.is_empty(), "{kind:?}");
        }
    }
}

#[test]
fn successful_mail_contacts_or_call_connect_shows_that_account_card() {
    let cases = [
        (OnboardingProviderKind::Imap, "imap.example.test:1993"),
        (
            OnboardingProviderKind::CardDav,
            "https://dav.example.test/ada/",
        ),
        (OnboardingProviderKind::SipVoip, "sip:pbx.example.test"),
    ];
    for (kind, url) in cases {
        let mut hub = hub_on("en", kind);
        hub.add_ics_source(
            "Earlier",
            "https://example.test/earlier.ics",
            ContextKind::Work,
            "#60A5FA",
        )
        .expect("earlier source");
        fill(&mut hub, url, "ada", "secret-words");

        let shown = connect(&mut hub, kind).expect("connected");

        assert!(shown.contains("connected"), "{shown}");
        let account_id = hub.config().accounts.last().expect("account").id.clone();
        assert_eq!(
            hub.settings_studio_pane_mode(),
            SettingsStudioPaneMode::AccountDetail(account_id),
            "{kind:?}"
        );
    }
}

#[test]
fn imap_connect_splits_host_and_port() {
    let mut hub = hub_on("en", OnboardingProviderKind::Imap);
    fill(&mut hub, "imap.example.test:1993", "ada", "secret-words");
    connect(&mut hub, OnboardingProviderKind::Imap).expect("connected");
    let source = hub.config().mail_sources[0].clone();
    assert_eq!(source.url, "imap.example.test");
    assert_eq!(source.imap_port, Some(1993));
}

#[test]
fn settings_shell_connects_mail_contacts_and_calls_through_the_hub() {
    let onboarding: String = include_str!("../../ui_settings/onboarding.rs")
        .split_whitespace()
        .collect();
    let cards: String = include_str!("../../ui_settings/studio_cards.rs")
        .split_whitespace()
        .collect();
    assert!(cards.contains("forfieldinonboarding_form.fields.iter()"));
    assert!(cards.contains(".when(onboarding_form.show_connect_color,|row|"));
    for call in [
        "self.hub.connect_imap_from_onboarding(context)",
        "self.hub.connect_carddav_from_onboarding(context)",
        "self.hub.connect_sip_from_onboarding(context)",
    ] {
        assert!(onboarding.contains(call), "{call}");
    }
}
