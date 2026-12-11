use super::*;

#[test]
fn add_sip_account_stores_password_in_secret_store_and_can_register() {
    use xbabel_core::{ProviderKind, SessionHealth, SipTransport};
    use xbabel_sip::sip_secret_key;
    use xbabel_store::{InMemorySecretStore, load_config};

    let dir = tempfile::tempdir().expect("dir");
    let cfg_path = dir.path().join("config.toml");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(cfg_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");

    let endpoint_id = hub
        .add_sip_account(
            "Büro Nebenstelle",
            "sip:pbx.example.test",
            "1001",
            "sip-password-secret",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("add sip");

    let saved = std::fs::read_to_string(&cfg_path).expect("read config");
    assert!(!saved.contains("sip-password-secret"));
    let reloaded = load_config(&cfg_path).expect("reload");
    assert_eq!(reloaded.sip_endpoints.len(), 1);
    assert_eq!(reloaded.sip_endpoints[0].id, endpoint_id);
    assert_eq!(reloaded.sip_endpoints[0].registrar, "sip:pbx.example.test");
    assert_eq!(reloaded.sip_endpoints[0].username, "1001");
    assert_eq!(reloaded.sip_endpoints[0].transport, SipTransport::Udp);
    assert!(reloaded.sip_endpoints[0].enabled);
    assert_eq!(
        reloaded
            .accounts
            .iter()
            .find(|a| a.provider == ProviderKind::Sip)
            .map(|a| a.display_name.as_str()),
        Some("Büro Nebenstelle")
    );

    let account_id = reloaded.sip_endpoints[0].account_id.clone();
    let key = sip_secret_key(&account_id, &endpoint_id);
    assert_eq!(
        hub.secrets().get_secret(&key).expect("get").as_deref(),
        Some("sip-password-secret")
    );

    let health = hub.register_sip_endpoint(&endpoint_id).expect("register");
    assert_eq!(health, SessionHealth::Connected);
    assert_eq!(
        hub.sip_registration_health(&endpoint_id),
        Some(SessionHealth::Connected)
    );

    hub.set_sip_endpoint_enabled(&endpoint_id, false)
        .expect("disable");
    assert_eq!(
        hub.sip_registration_health(&endpoint_id),
        Some(SessionHealth::Offline)
    );
}

#[test]
fn placing_a_sip_call_connects_and_marks_media_busy() {
    let (mut hub, endpoint_id, _) = boot_sip_hub();
    assert!(hub.can_place_sip_call(&endpoint_id));
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    assert_eq!(
        hub.call_banner().map(|b| b.state),
        Some(CallState::Connected)
    );
    assert!(hub.media_busy());
    assert!(!hub.can_place_sip_call(&endpoint_id));
}

#[test]
fn mute_and_hangup_clear_sip_media_busy() {
    let (mut hub, endpoint_id, account_id) = boot_sip_hub();
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    hub.mute_call(&account_id, true).expect("mute");
    hub.hangup_call(&account_id).expect("hangup");
    assert!(!hub.media_busy());
    assert!(hub.can_place_sip_call(&endpoint_id));
}

#[test]
fn work_quiet_hours_suppress_sip_ringer_sound_outside_window() {
    let (mut hub, _, account_id) = boot_sip_hub();
    // Default work quiet hours: enabled, active 08–18.
    let night = hub.receive_incoming_call(&account_id, 22);
    assert!(night.badge);
    assert!(!night.sound);
    assert!(!night.desktop);
    hub.reject_call(&account_id).expect("reject");
    let day = hub.receive_incoming_call(&account_id, 10);
    assert!(day.sound);
    assert!(day.desktop);
}

#[test]
fn hiding_leaves_the_call_up() {
    use xbabel_core::{TrayPointer, tray_pointer_decision};

    let (mut hub, endpoint_id, _) = boot_sip_hub();
    hub.place_sip_call(&endpoint_id, "sip:1002@pbx.example.test")
        .expect("place");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    hub.apply_window_visibility(tray_pointer_decision(TrayPointer::Close));
    assert!(!hub.hub_window_visible());
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
}

#[test]
fn tray_tracks_idle_ringing_and_in_call_and_dispatches_actions() {
    use xbabel_core::{RecordingTray, TrayAction, TrayState};

    let tray = RecordingTray::default();
    let (mut hub, _, account_id) = boot_sip_hub();
    hub.attach_tray(Box::new(tray.clone()));
    hub.sync_tray();
    assert_eq!(tray.state(), TrayState::Idle);

    hub.receive_incoming_call(&account_id, 10);
    hub.sync_tray();
    assert_eq!(tray.state(), TrayState::Ringing);

    hub.answer_call(&account_id).expect("answer");
    hub.sync_tray();
    assert_eq!(tray.state(), TrayState::InCall);

    hub.dispatch_tray_action(TrayAction::Hangup)
        .expect("hangup");
    hub.sync_tray();
    assert_eq!(tray.state(), TrayState::Idle);
    assert!(tray.actions().contains(&TrayAction::Hangup));
}

/// Quitting during a Call hangs it up first, so the other side's Call ends with it.
#[test]
fn quit_from_the_tray_hangs_up_the_call_in_progress() {
    use xbabel_core::{RecordingTray, TrayMenuRow, TrayState};

    let tray = RecordingTray::default();
    let (mut hub, _, account_id) = boot_sip_hub();
    hub.attach_tray(Box::new(tray.clone()));
    hub.receive_incoming_call(&account_id, 10);
    hub.answer_call(&account_id).expect("answer");

    hub.choose_tray_row(&TrayMenuRow::Quit {
        label: "Beenden".into(),
    })
    .expect("quit");
    hub.sync_tray();

    assert_eq!(tray.state(), TrayState::Idle);
}

/// The hangup leaves through the call engine in the background: the Hub quits a few ticks
/// later, not in the tick that hung up.
#[test]
fn quit_during_a_call_ends_the_process_after_the_hangup_had_ticks_to_leave() {
    use xbabel_core::{TrayMenuRow, TrayShellRequest};

    let (mut hub, _, account_id) = boot_sip_hub();
    hub.receive_incoming_call(&account_id, 10);
    hub.answer_call(&account_id).expect("answer");

    let now = hub
        .choose_tray_row(&TrayMenuRow::Quit {
            label: "Beenden".into(),
        })
        .expect("quit");
    let waited: Vec<bool> = (0..3).map(|_| hub.take_due_quit()).collect();

    assert_eq!(now, None::<TrayShellRequest>);
    assert_eq!(waited, [false, false, true]);
}
