//! What a failed or incomplete connect says and stores, and what the connect form shows.

use super::*;
use xbabel_store::InMemorySecretStore;

fn hub(language: InterfaceLanguage) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_interface_language(language).expect("language");
    hub
}

fn english() -> HubController {
    hub(InterfaceLanguage::English)
}

fn failure(kind: OnboardingProviderKind, raw: &str) -> String {
    english().settings_connect_failure(kind, raw, &[])
}

#[test]
fn a_provider_error_body_never_reaches_the_screen() {
    let raw = "Google Calendar API HTTP 500: {\"error\":\"backend detail\"}";

    assert_eq!(
        failure(OnboardingProviderKind::GoogleWorkspace, raw),
        "Google sign-in failed. Check the OAuth client id and secret, then start it again."
    );
}

#[test]
fn a_german_hub_answers_a_failed_connect_in_german() {
    let sentence = hub(InterfaceLanguage::German).settings_connect_failure(
        OnboardingProviderKind::Ics,
        "connection reset by peer",
        &[],
    );

    assert_eq!(
        sentence,
        "Der ICS-Feed wurde nicht hinzugefügt. Bitte die Adresse prüfen und erneut versuchen."
    );
}

#[test]
fn a_rejected_sign_in_says_to_check_the_values() {
    assert_eq!(
        failure(
            OnboardingProviderKind::CustomCaldav,
            "CalDAV discovery HTTP 401 auf https://dav.example.org/"
        ),
        "The server rejected the sign-in. Check the values in the form and try again."
    );
}

#[test]
fn an_address_without_a_scheme_is_named_incomplete() {
    let sentence = failure(
        OnboardingProviderKind::Nextcloud,
        "CalDAV request PROPFIND example failed: relative URL without a base",
    );

    assert_eq!(sentence, english().settings_address_incomplete());
}

#[test]
fn a_plain_http_refusal_is_translated() {
    let sentence = failure(
        OnboardingProviderKind::Matrix,
        xbabel_core::web_credentials::PLAIN_HTTP_REFUSED,
    );

    assert_eq!(sentence, english().settings_https_required());
}

#[test]
fn an_invalid_matrix_id_is_answered_in_the_interface_language() {
    let sentence = failure(OnboardingProviderKind::Matrix, "Matrix MXID ungültig: ada");

    assert_eq!(sentence, english().settings_mxid_invalid());
}

#[test]
fn a_plugin_that_cannot_start_says_to_check_the_path() {
    let mut hub = english();
    hub.select_onboarding_provider(OnboardingProviderKind::IpcPlugin);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Url, "/nonexistent/plugin");

    let sentence = hub
        .connect_plugin_from_onboarding(ContextKind::Work)
        .expect_err("no such plugin");

    assert_eq!(
        sentence,
        "The plugin was not started. Check the command path."
    );
}

#[test]
fn an_empty_reauthentication_secret_keeps_its_own_sentence() {
    let mut hub = english();
    hub.add_slack_account(
        "Work Slack",
        "T0EXAMPLE",
        "Example",
        "U0EXAMPLE",
        "xoxp-example",
        ContextKind::Work,
    )
    .expect("add");
    let account_id = hub.config().accounts[0].id.clone();

    let err = hub
        .commit_settings_account_reauthentication(&account_id, "  ")
        .expect_err("empty");

    let shown = hub.settings_reauthentication_failure(&err.message);
    assert_eq!(shown, hub.settings_reauthentication_secret_missing());
}

#[test]
fn a_missing_google_refresh_secret_keeps_its_own_sentence() {
    let hub = english();

    let shown = hub.settings_reauthentication_failure(hub.settings_google_no_refresh());

    assert_eq!(shown, "Google did not return a refresh secret.");
}

#[test]
fn a_rotated_slack_token_from_the_browser_sign_in_is_not_stored() {
    let mut hub = english();

    let err = hub
        .add_slack_account(
            "Work Slack",
            "T0EXAMPLE",
            "Example",
            "U0EXAMPLE",
            "xoxe.xoxp-example",
            ContextKind::Work,
        )
        .expect_err("rotated token");

    assert_eq!(err.message, "Slack needs a classic user token.");
    assert!(hub.config().accounts.is_empty());
}

#[test]
fn a_google_sign_in_without_calendars_stores_no_account() {
    let mut hub = english();
    let secret = xbabel_calendar::google::GoogleOAuthSecret {
        client_id: "client.example".into(),
        client_secret: None,
        refresh_token: "refresh-example".into(),
        token_endpoint: None,
        granted_at_epoch_secs: None,
        scopes: Default::default(),
    };

    let result = hub.finish_google_connect(Ok((secret, Vec::new())), "Work", ContextKind::Work);

    assert_eq!(result, Err(hub.settings_caldav_empty().to_string()));
    assert!(hub.config().accounts.is_empty());
}

#[test]
fn an_empty_google_client_id_is_left_to_the_resolver() {
    let mut hub = english();
    hub.select_onboarding_provider(OnboardingProviderKind::GoogleWorkspace);

    assert_eq!(hub.settings_onboarding_submit_block(), None);
}

#[test]
fn only_the_apple_form_shows_apple_examples() {
    let mut hub = english();
    for kind in OnboardingProviderKind::ALL {
        if kind == OnboardingProviderKind::AppleIcloud {
            continue;
        }
        hub.select_onboarding_provider(kind);
        for field in hub.settings_onboarding_form().fields {
            let shown = field.placeholder.unwrap_or_default();
            let apple = ["iCloud", "icloud", "Apple", "apple", "xxxx"];
            assert!(
                !apple.iter().any(|word| shown.contains(word)),
                "{kind:?}: {shown}"
            );
        }
    }
}

#[test]
fn the_debug_print_of_the_connect_values_hides_the_secret() {
    let mut hub = english();
    hub.select_onboarding_provider(OnboardingProviderKind::CustomCaldav);
    hub.set_onboarding_connect_field(OnboardingConnectFieldId::Secret, "secret-words");

    let printed = format!("{:?}", hub.onboarding_connect_values);

    assert!(!printed.contains("secret-words"), "{printed}");
}

#[test]
fn a_google_client_id_the_resolver_cannot_find_is_named() {
    let raw = "Google OAuth Client-ID fehlt (im Feld eingeben oder XBABEL_GOOGLE_CLIENT_ID setzen)";

    assert_eq!(
        failure(OnboardingProviderKind::GoogleWorkspace, raw),
        "Google OAuth client id is missing (enter it in the field or set XBABEL_GOOGLE_CLIENT_ID)"
    );
}
