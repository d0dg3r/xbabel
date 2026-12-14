//! The **Hub** says what it does (claims-match-code 01–04).

use super::*;
use xbabel_core::{ContextKind, SipEndpointConfig, SipTransport};
use xbabel_store::{HubConfig, SqliteHubStore};

fn hub(config: HubConfig) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot(config, Box::new(store)).expect("boot")
}

fn with_sip() -> HubConfig {
    HubConfig {
        sip_endpoints: vec![SipEndpointConfig {
            id: "sip-1".into(),
            account_id: AccountId("sip-1".into()),
            context: ContextKind::Work,
            name: "Büro".into(),
            enabled: true,
            registrar: "sip.example.ch".into(),
            username: "4144".into(),
            transport: SipTransport::Udp,
            stun_url: None,
        }],
        ..HubConfig::default()
    }
}

#[test]
fn sip_says_it_is_a_preview_while_an_endpoint_is_set_up() {
    assert_eq!(hub(HubConfig::default()).sip_preview_note(), None);

    let mut sip = hub(with_sip());
    assert_eq!(
        sip.sip_preview_note(),
        Some("SIP ist eine Vorschau: ohne Netz und ohne Ton")
    );
    sip.interface_language = InterfaceLanguage::English;
    assert_eq!(
        sip.sip_preview_note(),
        Some("SIP is a preview: no network and no audio")
    );

    let card = include_str!("../ui_calendar/calls.rs");
    assert!(card.contains("sip_preview_note()"));
}

#[test]
fn start_at_login_writes_and_removes_the_autostart_entry() {
    let root = tempfile::tempdir().expect("tempdir");
    let dir = root.path().join("autostart");
    let exec = std::path::PathBuf::from("/opt/xbabel/xbabel");
    let mut hub = hub(HubConfig::default());
    hub.set_autostart_target(dir.clone(), exec.clone());

    hub.set_hub_start_at_login(true).expect("on");
    let entry = dir.join(xbabel_core::autostart::AUTOSTART_FILE);
    assert_eq!(
        std::fs::read_to_string(&entry).expect("entry written"),
        xbabel_core::autostart::autostart_entry(&exec)
    );

    hub.set_hub_start_at_login(false).expect("off");
    assert!(!entry.exists());
    assert!(!hub.hub_start_at_login());

    let shell = include_str!("../main.rs");
    assert!(shell.contains("hub.use_desktop_autostart();"));
}

#[test]
fn a_missing_chat_provider_is_named_in_the_interface_language() {
    let mut hub = hub(HubConfig::default());
    hub.interface_language = InterfaceLanguage::English;

    let err = hub
        .search_directory_people(&AccountId("nobody".into()), "ada")
        .expect_err("no provider");
    assert_eq!(err.message, "No chat provider for this account");
}

#[test]
fn an_unsupported_provider_action_is_shown_in_the_interface_language() {
    let mut hub = hub(HubConfig::default());
    let message = ProviderError::unsupported("send_gif").message;
    assert_eq!(message, "unsupported: send_gif");
    assert_eq!(
        hub.settings_shown_message(&message),
        "nicht unterstützt: send_gif"
    );
    hub.interface_language = InterfaceLanguage::English;
    assert_eq!(
        hub.settings_shown_message(&message),
        "not supported: send_gif"
    );
}

#[test]
fn the_personal_gate_says_the_session_is_not_ready() {
    let mut hub = hub(HubConfig::default());
    assert_eq!(
        hub.personal_call_not_ready("Ada"),
        "Teams Personal kann Ada noch nicht anrufen: die Teams-Personal-Session ist noch nicht bereit"
    );
    hub.interface_language = InterfaceLanguage::English;
    assert_eq!(
        hub.personal_call_not_ready("Ada"),
        "Teams Personal cannot call Ada yet: its Session is not ready"
    );
}
