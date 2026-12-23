//! The **Settings** connect forms drawn in a test window: what a click submits, what stays in
//! the inputs, and where the sentence about it is painted.

use crate::controller::{
    HubController, HubSection, OnboardingProviderKind, SettingsStudioPaneMode,
};
use crate::{LiveTeamsReceiver, XbabelHubView};
use gpui::{Modifiers, TestAppContext, VisualTestContext, px, size};
use gpui_kit::Entity;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use xbabel_core::{
    AccountId, ChromiumProfileLock, ContextKind, ProviderKind, RecordingProcessSpawner,
};
use xbabel_store::{HubConfig, InMemorySecretStore, SqliteHubStore, XdgPaths};
use xbabel_teams::session::TeamsSessionManager;

/// Nothing listens here: a connect that reaches the network fails at once.
const CLOSED: &str = "http://127.0.0.1:9";

fn hub() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.set_interface_language(crate::controller::InterfaceLanguage::English)
        .expect("language");
    hub.set_section(HubSection::Settings);
    hub
}

/// The Hub view on **Settings → Accounts** in a tall window, without any desktop service.
pub(crate) fn shell(
    app: &mut TestAppContext,
    mut hub: HubController,
) -> (Entity<XbabelHubView>, &mut VisualTestContext) {
    app.update(gpui_kit::init);
    let dir = std::env::temp_dir().join("xbabel-connect-form-tests");
    let paths = XdgPaths {
        config_file: dir.join("config.toml"),
        sqlite_db: dir.join("hub.sqlite"),
        profiles_dir: dir.join("profiles"),
    };
    hub.attach_teams_runtime(TeamsSessionManager::with_runtime(
        paths.profiles_dir.clone(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(RecordingProcessSpawner::default()),
        std::time::Duration::from_millis(10),
    ));
    let runtime = Arc::new(tokio::runtime::Runtime::new().expect("runtime"));
    let (_, live_rx): (_, LiveTeamsReceiver) = tokio::sync::mpsc::unbounded_channel();
    let (view, window) = app
        .add_window_view(|window, cx| XbabelHubView::new(hub, runtime, paths, live_rx, window, cx));
    window.simulate_resize(size(px(1600.), px(2400.)));
    window.run_until_parked();
    (view, window)
}

fn click(window: &mut VisualTestContext, selector: &'static str) {
    let bounds = window
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("«{selector}» is not drawn"));
    window.simulate_click(bounds.center(), Modifiers::default());
    window.run_until_parked();
}

fn drawn(window: &mut VisualTestContext, selector: &'static str) -> bool {
    window.debug_bounds(selector).is_some()
}

fn choose(
    view: &Entity<XbabelHubView>,
    window: &mut VisualTestContext,
    kind: OnboardingProviderKind,
) {
    view.update(window, |view, cx| {
        view.hub.select_onboarding_provider(kind);
        cx.notify();
    });
    window.run_until_parked();
}

/// Types into the painted inputs: name, address, username, secret, device id.
fn type_values(view: &Entity<XbabelHubView>, window: &mut VisualTestContext, values: [&str; 5]) {
    view.update_in(window, |view, window, cx| {
        let inputs = &view.onboarding_inputs;
        for (input, value) in [
            &inputs.name,
            &inputs.url,
            &inputs.username,
            &inputs.password,
            &inputs.device_id,
        ]
        .into_iter()
        .zip(values)
        {
            let value = value.to_string();
            input.update(cx, |input, cx| input.set_value(value, window, cx));
        }
    });
}

fn painted_values(view: &Entity<XbabelHubView>, window: &mut VisualTestContext) -> [String; 5] {
    view.update(window, |view, cx| {
        let inputs = &view.onboarding_inputs;
        [
            &inputs.name,
            &inputs.url,
            &inputs.username,
            &inputs.password,
            &inputs.device_id,
        ]
        .map(|input| input.read(cx).value().to_string())
    })
}

const EMPTY: [&str; 5] = ["", "", "", "", ""];

fn providers(view: &Entity<XbabelHubView>, window: &mut VisualTestContext) -> Vec<ProviderKind> {
    view.update(window, |view, _| {
        let accounts = &view.hub.config().accounts;
        accounts
            .iter()
            .map(|account| account.provider.clone())
            .collect()
    })
}

fn pane(view: &Entity<XbabelHubView>, window: &mut VisualTestContext) -> SettingsStudioPaneMode {
    view.update(window, |view, _| view.hub.settings_studio_pane_mode())
}

/// The id of the only **Account**, whose card is on the right.
fn shown_only_account(view: &Entity<XbabelHubView>, window: &mut VisualTestContext) -> AccountId {
    let id = view.update(window, |view, _| {
        assert_eq!(view.hub.config().accounts.len(), 1);
        view.hub.config().accounts[0].id.clone()
    });
    assert_eq!(
        pane(view, window),
        SettingsStudioPaneMode::AccountDetail(id.clone())
    );
    id
}

fn remove_account(
    view: &Entity<XbabelHubView>,
    window: &mut VisualTestContext,
    account_id: &AccountId,
) {
    view.update(window, |view, cx| {
        view.hub.arm_settings_account_removal(account_id);
        view.hub.commit_settings_account_removal().expect("removed");
        cx.notify();
    });
    window.run_until_parked();
}

#[test]
fn after_the_last_account_is_removed_the_visible_form_decides_what_submit_does() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    choose(&view, window, OnboardingProviderKind::AppleIcloud);
    type_values(
        &view,
        window,
        ["Cal", CLOSED, "ada@example.test", "secret-words", ""],
    );
    view.update(window, |view, cx| {
        view.hub
            .finish_caldav_connect(
                Ok(vec![xbabel_calendar::caldav::DiscoveredCalendar {
                    name: "Home".into(),
                    url: "https://caldav.example.com/home/".into(),
                    color_hex: "#60A5FA".into(),
                    writable: true,
                }]),
                "Cal",
                "ada@example.test",
                "secret-words",
                ContextKind::Work,
            )
            .expect("connected");
        cx.notify();
    });
    window.run_until_parked();
    let id = shown_only_account(&view, window);

    remove_account(&view, window, &id);

    assert_eq!(painted_values(&view, window), EMPTY);
    click(window, "onb-submit");
    assert_eq!(providers(&view, window), [ProviderKind::TeamsOrg]);
}

#[test]
fn choosing_another_tile_clears_every_painted_input() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    click(window, "preset-catalog-3");
    type_values(
        &view,
        window,
        ["Mx", CLOSED, "@ada:example.org", "tok", "DEV"],
    );

    click(window, "preset-catalog-4");

    assert_eq!(painted_values(&view, window), EMPTY);
}

#[test]
fn matrix_connect_returns_to_its_card_and_draws_the_sentence_there() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    choose(&view, window, OnboardingProviderKind::Matrix);
    type_values(&view, window, ["", CLOSED, "@ada:example.org", "tok", ""]);

    click(window, "onb-submit");

    shown_only_account(&view, window);
    assert_eq!(providers(&view, window), [ProviderKind::Matrix]);
    assert_eq!(painted_values(&view, window), EMPTY);
    assert!(drawn(
        window,
        "settings-notice Matrix Account «@ada:example.org» connected. The secret stays in the OS keyring (device XBABEL)."
    ));
}

#[test]
fn talk_connect_returns_to_its_card_and_draws_the_sentence_there() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    choose(&view, window, OnboardingProviderKind::NextcloudTalk);
    type_values(&view, window, ["Team Talk", CLOSED, "ada", "app-words", ""]);

    click(window, "onb-submit");

    shown_only_account(&view, window);
    assert_eq!(providers(&view, window), [ProviderKind::NextcloudTalk]);
    assert_eq!(painted_values(&view, window), EMPTY);
    assert!(drawn(
        window,
        "settings-notice Talk Account «Team Talk» connected. The app password stays in the OS keyring."
    ));
}

#[test]
fn plugin_connect_returns_to_its_card_and_draws_the_sentence_there() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    choose(&view, window, OnboardingProviderKind::IpcPlugin);
    type_values(&view, window, ["Echo", "/bin/true", "", "", ""]);

    click(window, "onb-submit");

    shown_only_account(&view, window);
    assert_eq!(painted_values(&view, window), EMPTY);
    assert!(drawn(window, "settings-notice Chat plugin «Echo» started."));
}

#[test]
fn a_notice_does_not_follow_to_another_account() {
    let mut app = TestAppContext::single();
    let mut hub = hub();
    hub.add_talk_account("Old", CLOSED, "bob", "app-words", ContextKind::Work)
        .expect("talk");
    let old = hub.config().accounts[0].id.clone();
    let (view, window) = shell(&mut app, hub);
    view.update(window, |view, cx| {
        view.hub.open_settings_provider_catalog();
        cx.notify();
    });
    choose(&view, window, OnboardingProviderKind::NextcloudTalk);
    type_values(&view, window, ["New", CLOSED, "ada", "app-words", ""]);
    click(window, "onb-submit");
    let sentence =
        "settings-notice Talk Account «New» connected. The app password stays in the OS keyring.";
    assert!(drawn(window, sentence));

    view.update(window, |view, cx| {
        view.hub.select_settings_account(old);
        cx.notify();
    });
    window.run_until_parked();

    assert!(!drawn(window, sentence));
}

#[test]
fn the_reauthentication_secret_is_masked_and_does_not_follow_to_another_account() {
    let mut app = TestAppContext::single();
    let mut hub = hub();
    for name in ["A", "B"] {
        hub.add_talk_account(name, CLOSED, name, "app-words", ContextKind::Work)
            .expect("talk");
    }
    let ids: Vec<AccountId> = hub.config().accounts.iter().map(|a| a.id.clone()).collect();
    hub.select_settings_account(ids[0].clone());
    let (view, window) = shell(&mut app, hub);
    view.update_in(window, |view, window, cx| {
        assert!(view.reauth_secret_input.read(cx).presentation().is_masked());
        view.reauth_secret_input
            .update(cx, |input, cx| input.set_value("secret-of-a", window, cx));
    });

    view.update(window, |view, cx| {
        view.hub.select_settings_account(ids[1].clone());
        cx.notify();
    });
    window.run_until_parked();

    view.update(window, |view, cx| {
        assert_eq!(view.reauth_secret_input.read(cx).value(), "");
    });
}

/// Answers every request with `status` and `body`, and counts them.
fn serve(
    counted: &'static str,
    status: &'static str,
    body: &'static str,
) -> (String, Arc<AtomicUsize>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("address"));
    let requests = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut request = [0u8; 8192];
            let read = stream.read(&mut request).unwrap_or(0);
            let line = String::from_utf8_lossy(&request[..read]);
            if line
                .lines()
                .next()
                .is_some_and(|line| line.contains(counted))
            {
                seen.fetch_add(1, Ordering::SeqCst);
            }
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    (url, requests)
}

const SLACK_IDENTITY: &str =
    r#"{"ok":true,"team":"Example","user":"ada","team_id":"T0EXAMPLE","user_id":"U0EXAMPLE"}"#;

/// Runs ticks until the Slack paste has been taken.
fn tick_until(
    view: &Entity<XbabelHubView>,
    window: &mut VisualTestContext,
    done: impl Fn(&HubController) -> bool,
) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        view.update(window, |view, cx| view.hub_tick(1, cx));
        window.run_until_parked();
        if view.update(window, |view, _| done(&view.hub)) {
            return;
        }
        assert!(std::time::Instant::now() < deadline, "paste did not finish");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn paste_slack(view: &Entity<XbabelHubView>, window: &mut VisualTestContext, api_base: &str) {
    view.update(window, |view, _| view.hub.set_slack_api_base(api_base));
    choose(view, window, OnboardingProviderKind::Slack);
    type_values(view, window, ["Work Slack", "", "", "xoxp-example", ""]);
    click(window, "onb-submit");
}

#[test]
fn a_slack_paste_says_it_checks_the_token_and_disables_the_button_until_done() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    let (api_base, requests) = serve("auth.test", "200 OK", SLACK_IDENTITY);

    paste_slack(&view, window, &api_base);

    assert!(drawn(window, "settings-notice Checking the token…"));
    assert!(drawn(window, "onb-submit-pending"));
    assert!(!drawn(window, "onb-submit"));
    view.update_in(window, |view, window, cx| {
        view.submit_onboarding(window, cx)
    });

    // Counted before any tick: a later sync asks Slack who it is on its own.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while requests.load(Ordering::SeqCst) == 0 {
        assert!(std::time::Instant::now() < deadline, "paste did not start");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(requests.load(Ordering::SeqCst), 1);

    tick_until(&view, window, |hub| !hub.config().accounts.is_empty());

    shown_only_account(&view, window);
    assert_eq!(painted_values(&view, window), EMPTY);
    assert!(drawn(
        window,
        "settings-notice Slack Account «Work Slack» connected. The secret stays in the OS keyring."
    ));
}

#[test]
fn a_failed_slack_paste_releases_the_button_and_hides_the_provider_text() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    let (api_base, _) = serve(
        "auth.test",
        "200 OK",
        r#"{"ok":false,"error":"invalid_auth"}"#,
    );

    paste_slack(&view, window, &api_base);
    tick_until(&view, window, |hub| !hub.connect_pending());

    assert!(drawn(window, "onb-submit"));
    assert!(drawn(
        window,
        "settings-notice The server rejected the sign-in. Check the values in the form and try again."
    ));
}

#[test]
fn a_late_slack_answer_leaves_the_form_the_user_moved_to() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    let (api_base, _) = serve("auth.test", "200 OK", SLACK_IDENTITY);
    paste_slack(&view, window, &api_base);

    choose(&view, window, OnboardingProviderKind::Matrix);
    type_values(&view, window, ["Mx", "", "", "", ""]);
    tick_until(&view, window, |hub| !hub.config().accounts.is_empty());

    assert_eq!(providers(&view, window), [ProviderKind::Slack]);
    assert_eq!(
        pane(&view, window),
        SettingsStudioPaneMode::AddProviderCatalog(OnboardingProviderKind::Matrix)
    );
    assert_eq!(painted_values(&view, window), ["Mx", "", "", "", ""]);
    view.update(window, |view, _| assert_eq!(view.onboarding_status, None));
}

/// PROPFIND requests one custom CalDAV connect makes after `submits` submits in a row.
fn discovery_requests(submits: usize) -> usize {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    let (url, requests) = serve("PROPFIND", "401 Unauthorized", "");
    choose(&view, window, OnboardingProviderKind::CustomCaldav);
    type_values(&view, window, ["Cal", &url, "ada", "secret-words", ""]);

    view.update_in(window, |view, window, cx| {
        for _ in 0..submits {
            view.submit_onboarding(window, cx);
        }
    });
    window.run_until_parked();

    assert!(drawn(window, "onb-submit"));
    requests.load(Ordering::SeqCst)
}

#[test]
fn a_second_submit_while_calendars_load_starts_no_second_discovery() {
    let once = discovery_requests(1);
    assert!(once > 0);
    assert_eq!(discovery_requests(2), once);
}

#[test]
fn a_late_calendar_failure_says_nothing_on_another_form() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());
    choose(&view, window, OnboardingProviderKind::CustomCaldav);
    type_values(&view, window, ["Cal", CLOSED, "ada", "secret-words", ""]);

    // The click paints «Connecting…», the user picks another tile, then the answer lands.
    view.update_in(window, |view, window, cx| {
        view.submit_onboarding(window, cx);
        cx.notify();
    });
    choose(&view, window, OnboardingProviderKind::Slack);

    view.update(window, |view, _| assert_eq!(view.onboarding_status, None));
}

/// The five input rows a form can paint.
const FIELD_ROWS: [(&str, &str); 5] = [
    ("Name", "onb-field-Name"),
    ("Url", "onb-field-Url"),
    ("Username", "onb-field-Username"),
    ("Secret", "onb-field-Secret"),
    ("DeviceId", "onb-field-DeviceId"),
];

#[test]
fn every_connect_form_paints_exactly_its_own_fields_and_colors_only_on_ics() {
    use OnboardingProviderKind as Kind;
    let all = ["Name", "Url", "Username", "Secret"];
    let cases: [(Kind, &[&str]); 14] = [
        (Kind::TeamsOrg, &["Name"]),
        (Kind::TeamsPersonal, &["Name"]),
        (Kind::GoogleWorkspace, &["Name", "Username", "Secret"]),
        (Kind::AppleIcloud, &all),
        (Kind::Nextcloud, &all),
        (Kind::CustomCaldav, &all),
        (Kind::Ics, &["Name", "Url"]),
        (Kind::Slack, &["Name", "Secret"]),
        (
            Kind::Matrix,
            &["Name", "Url", "Username", "Secret", "DeviceId"],
        ),
        (Kind::NextcloudTalk, &all),
        (Kind::SipVoip, &all),
        (Kind::Imap, &all),
        (Kind::CardDav, &all),
        (Kind::IpcPlugin, &["Name", "Url", "Username"]),
    ];
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());

    for (kind, expected) in cases {
        choose(&view, window, kind);

        let painted: Vec<&str> = FIELD_ROWS
            .into_iter()
            .filter(|(_, selector)| drawn(window, selector))
            .map(|(id, _)| id)
            .collect();
        assert_eq!(painted, expected, "{kind:?}");
        assert_eq!(drawn(window, "onb-color"), kind == Kind::Ics, "{kind:?}");
    }
}

#[test]
fn the_slack_form_paints_the_token_label() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub());

    choose(&view, window, OnboardingProviderKind::Slack);

    assert!(drawn(window, "onb-label Slack user OAuth token"));
}

#[test]
fn the_account_card_paints_the_reauthentication_label_of_its_provider() {
    let mut app = TestAppContext::single();
    let mut hub = hub();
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
    hub.select_settings_account(account_id);

    let (_view, window) = shell(&mut app, hub);

    assert!(drawn(window, "reauth-label Slack User OAuth Token"));
}
