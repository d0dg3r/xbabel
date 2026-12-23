//! Calendar connect forms on the **Hub**: Apple iCloud, Google, Nextcloud, CalDAV, ICS.

use super::*;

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

fn button(hub: &HubController) -> String {
    hub.settings_onboarding_form().primary_commit_label
}

#[test]
fn apple_form_names_address_apple_id_and_app_specific_password() {
    let hub = hub_on("en", OnboardingProviderKind::AppleIcloud);
    assert_eq!(
        labels(&hub),
        [
            "Name",
            "CalDAV address",
            "Apple ID",
            "App-specific password"
        ]
    );
    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url),
        "https://caldav.icloud.com"
    );
    assert_eq!(button(&hub), "Load calendars");
    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.contains("account.apple.com"), "{hint}");

    let german = hub_on("de", OnboardingProviderKind::AppleIcloud);
    assert_eq!(
        labels(&german),
        [
            "Name",
            "CalDAV-Adresse",
            "Apple-ID",
            "App-spezifisches Passwort"
        ]
    );
    assert_eq!(button(&german), "Kalender laden");
}

#[test]
fn nextcloud_form_names_address_username_and_app_password() {
    let hub = hub_on("en", OnboardingProviderKind::Nextcloud);
    assert_eq!(
        labels(&hub),
        ["Name", "Nextcloud address", "Username", "App password"]
    );
    assert_eq!(button(&hub), "Load calendars");
    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url),
        ""
    );
    assert_eq!(
        labels(&hub_on("de", OnboardingProviderKind::Nextcloud)),
        ["Name", "Nextcloud-Adresse", "Benutzername", "App-Passwort"]
    );
}

#[test]
fn caldav_form_names_address_username_and_password() {
    let hub = hub_on("en", OnboardingProviderKind::CustomCaldav);
    assert_eq!(
        labels(&hub),
        ["Name", "CalDAV address", "Username", "Password"]
    );
    assert_eq!(button(&hub), "Load calendars");
    assert_eq!(
        hub.settings_onboarding_connect_field_value(OnboardingConnectFieldId::Url),
        ""
    );
    assert_eq!(
        labels(&hub_on("de", OnboardingProviderKind::CustomCaldav)),
        ["Name", "CalDAV-Adresse", "Benutzername", "Passwort"]
    );
}

#[test]
fn google_form_asks_client_id_and_optional_secret() {
    let hub = hub_on("en", OnboardingProviderKind::GoogleWorkspace);
    assert_eq!(
        labels(&hub),
        [
            "Name",
            "Google OAuth client ID",
            "Google client secret (optional)"
        ]
    );
    assert_eq!(button(&hub), "Start Google sign-in");
    let hint = hub.settings_onboarding_form().security_hint;
    assert!(hint.contains("OAuth client ID"), "{hint}");
    let german = hub_on("de", OnboardingProviderKind::GoogleWorkspace);
    assert_eq!(button(&german), "Google-Anmeldung starten");
    let hint = german.settings_onboarding_form().security_hint;
    assert!(hint.contains("OAuth-Client-ID"), "{hint}");
}

#[test]
fn ics_form_asks_address_and_color_but_no_secret() {
    let hub = hub_on("en", OnboardingProviderKind::Ics);
    assert_eq!(labels(&hub), ["Name", "ICS address"]);
    assert!(hub.settings_onboarding_form().show_connect_color);
    assert_eq!(button(&hub), "Add ICS");
    let german = hub_on("de", OnboardingProviderKind::Ics);
    assert_eq!(labels(&german), ["Name", "ICS-Adresse"]);
    assert_eq!(button(&german), "ICS hinzufügen");
}

#[test]
fn only_ics_reports_a_connect_color() {
    for kind in OnboardingProviderKind::ALL {
        let hub = hub_on("en", kind);
        assert_eq!(
            hub.settings_onboarding_form().show_connect_color,
            kind == OnboardingProviderKind::Ics,
            "{kind:?}"
        );
    }
}

fn shows_card_of(hub: &HubController, account_id: &AccountId) -> bool {
    hub.settings_studio_pane_mode() == SettingsStudioPaneMode::AccountDetail(account_id.clone())
}

fn fill(hub: &mut HubController, values: &[(OnboardingConnectFieldId, &str)]) {
    for (id, value) in values {
        hub.set_onboarding_connect_field(*id, *value);
    }
}

fn discovered_calendar() -> DiscoveredCalendar {
    DiscoveredCalendar {
        url: "https://caldav.example.test/cal/team/".into(),
        name: "Team".into(),
        color_hex: "#10B981".into(),
        writable: true,
    }
}

/// Form, the values typed into it, and the sentence that names the missing one.
type MissingValueCase = (
    OnboardingProviderKind,
    &'static [(OnboardingConnectFieldId, &'static str)],
    &'static str,
);

#[test]
fn missing_calendar_values_name_their_field() {
    use OnboardingConnectFieldId::{Secret, Url, Username};
    let cases: [MissingValueCase; 9] = [
        (
            OnboardingProviderKind::AppleIcloud,
            &[(Secret, "x")],
            "Apple ID is missing.",
        ),
        (
            OnboardingProviderKind::AppleIcloud,
            &[(Username, "ada@example.test")],
            "App-specific password is missing.",
        ),
        (
            OnboardingProviderKind::GoogleWorkspace,
            &[(Secret, "x")],
            "Google OAuth client id is missing (enter it in the field or set XBABEL_GOOGLE_CLIENT_ID)",
        ),
        (
            OnboardingProviderKind::Nextcloud,
            &[(Username, "ada"), (Secret, "x")],
            "Nextcloud address is missing.",
        ),
        (
            OnboardingProviderKind::Nextcloud,
            &[(Url, "https://cloud.example.test"), (Username, "ada")],
            "App password is missing.",
        ),
        (
            OnboardingProviderKind::CustomCaldav,
            &[(Url, "https://caldav.example.test"), (Secret, "x")],
            "CalDAV username is missing.",
        ),
        (
            OnboardingProviderKind::CustomCaldav,
            &[(Username, "ada"), (Secret, "x")],
            "CalDAV address is missing.",
        ),
        (
            OnboardingProviderKind::CustomCaldav,
            &[(Url, "https://caldav.example.test"), (Username, "ada")],
            "CalDAV password is missing.",
        ),
        (OnboardingProviderKind::Ics, &[], "ICS address is missing."),
    ];
    for (kind, values, sentence) in cases {
        let mut hub = hub_on("en", kind);
        fill(&mut hub, values);
        assert_eq!(
            hub.settings_onboarding_missing_field().as_deref(),
            Some(sentence),
            "{kind:?}"
        );
    }
    let german = hub_on("de", OnboardingProviderKind::Ics);
    assert_eq!(
        german.settings_onboarding_missing_field().as_deref(),
        Some("Die ICS-Adresse fehlt.")
    );
}

#[test]
fn ics_connect_stores_the_chosen_color_and_shows_that_account_card() {
    let mut hub = hub_on("en", OnboardingProviderKind::Ics);
    hub.add_ics_source(
        "Earlier",
        "https://example.test/earlier.ics",
        ContextKind::Work,
        "#60A5FA",
    )
    .expect("earlier source");
    fill(
        &mut hub,
        &[(
            OnboardingConnectFieldId::Url,
            "https://example.test/holidays.ics",
        )],
    );

    let shown = hub
        .connect_ics_from_onboarding(ContextKind::Personal, "#F59E0B")
        .expect("ICS connect");

    assert_eq!(shown, "ICS subscription «ICS calendar» added.");
    let source = hub
        .config()
        .calendar_sources
        .last()
        .expect("source")
        .clone();
    assert_eq!(source.color_hex, "#F59E0B");
    assert!(shows_card_of(&hub, &source.account_id));
}

#[test]
fn ics_connect_without_an_address_adds_nothing() {
    let mut hub = hub_on("en", OnboardingProviderKind::Ics);
    let sentence = hub
        .connect_ics_from_onboarding(ContextKind::Personal, "#F59E0B")
        .expect_err("missing address");
    assert_eq!(sentence, "ICS address is missing.");
    assert!(hub.config().accounts.is_empty());
}

#[test]
fn caldav_discovery_success_shows_that_account_card() {
    for kind in [
        OnboardingProviderKind::AppleIcloud,
        OnboardingProviderKind::Nextcloud,
        OnboardingProviderKind::CustomCaldav,
    ] {
        let mut hub = hub_on("en", kind);
        let shown = hub
            .finish_caldav_connect(
                Ok(vec![discovered_calendar()]),
                "Team",
                "ada@example.test",
                "secret-words",
                ContextKind::Work,
            )
            .expect("connected");
        assert!(shown.contains("«Team»"), "{shown}");
        let account_id = hub.config().accounts[0].id.clone();
        assert!(shows_card_of(&hub, &account_id), "{kind:?}");
    }
}

#[test]
fn caldav_discovery_failure_or_no_calendar_stays_on_the_form() {
    for discovered in [Err("connection refused".to_string()), Ok(Vec::new())] {
        let mut hub = hub_on("en", OnboardingProviderKind::CustomCaldav);
        let pane = hub.settings_studio_pane_mode();
        hub.finish_caldav_connect(discovered, "Team", "ada", "secret-words", ContextKind::Work)
            .expect_err("not connected");
        assert!(hub.config().accounts.is_empty());
        assert_eq!(hub.settings_studio_pane_mode(), pane);
    }
}

#[test]
fn cancelled_google_sign_in_creates_no_account() {
    let mut hub = hub_on("en", OnboardingProviderKind::GoogleWorkspace);
    let pane = hub.settings_studio_pane_mode();
    let sentence = hub
        .finish_google_connect(
            Err("access_denied".into()),
            "Google Calendar",
            ContextKind::Work,
        )
        .expect_err("cancelled");
    assert!(!sentence.starts_with("Error:"), "{sentence}");
    assert!(hub.config().accounts.is_empty());
    assert_eq!(hub.settings_studio_pane_mode(), pane);
}

#[test]
fn finished_google_sign_in_shows_that_account_card() {
    let mut hub = hub_on("en", OnboardingProviderKind::GoogleWorkspace);
    let secret = GoogleOAuthSecret {
        client_id: "example-client".into(),
        client_secret: None,
        refresh_token: "example-refresh".into(),
        token_endpoint: None,
        granted_at_epoch_secs: Some(1),
        scopes: Vec::new(),
    };
    let calendar = GoogleCalendarInfo {
        id: "team@example.test".into(),
        summary: "Team".into(),
        primary: false,
        background_color: None,
        writable: true,
    };
    hub.finish_google_connect(
        Ok((secret, vec![calendar])),
        "Google Calendar",
        ContextKind::Work,
    )
    .expect("connected");
    let account_id = hub.config().accounts[0].id.clone();
    assert!(shows_card_of(&hub, &account_id));
}

const ONBOARDING: &str = include_str!("../../ui_settings/onboarding.rs");
const STUDIO_CARDS: &str = include_str!("../../ui_settings/studio_cards.rs");

fn shell_calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn settings_shell_paints_catalog_fields_and_color_only_when_the_form_asks() {
    assert!(shell_calls(
        STUDIO_CARDS,
        "for field in onboarding_form.fields.iter()"
    ));
    assert!(shell_calls(
        STUDIO_CARDS,
        ".when(onboarding_form.show_connect_color, |row|"
    ));
}

#[test]
fn settings_shell_connects_calendars_through_the_hub() {
    for call in [
        "self.hub.settings_onboarding_submit_block()",
        "self.hub.connect_ics_from_onboarding(self.onboarding_context, self.onboarding_color)",
        "hub.finish_caldav_connect(",
        "hub.finish_google_connect(",
        "view.finish_calendar_connect(attempt, apply, cx)",
    ] {
        assert!(shell_calls(ONBOARDING, call), "{call}");
    }
}
