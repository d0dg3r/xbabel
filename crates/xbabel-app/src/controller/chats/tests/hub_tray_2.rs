use super::*;

#[test]
fn tray_presence_keeps_a_partial_choice_and_names_every_rejecting_account() {
    use xbabel_core::{InterfaceLanguage, PresenceStatus, TrayMenuRow};

    let (mut split, work_state, personal_state) =
        publishing_pair(PresenceStatus::Available, PresenceStatus::Busy);
    work_state.borrow_mut().reject = true;
    personal_state.borrow_mut().reject = true;
    let request = split
        .choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Away,
        })
        .expect("pick");
    assert_eq!(request, None);
    assert_eq!(work_state.borrow().status, PresenceStatus::Available);
    assert_eq!(personal_state.borrow().status, PresenceStatus::Busy);
    assert!(
        presence_marks(&split.tray_snapshot().menu)
            .iter()
            .all(|(_, marked)| !marked)
    );
    assert_eq!(
        split.settings_shown_message(split.chat_error().expect("error")),
        "Erreichbarkeit für «Arbeit» und «Privat» fehlgeschlagen"
    );
    let snapshot = format!("{:?}", split.tray_snapshot());
    assert!(!snapshot.contains("fehlgeschlagen"));
    assert!(!snapshot.contains("dialog"));

    split
        .set_interface_language(InterfaceLanguage::English)
        .expect("english");
    assert_eq!(
        split.settings_shown_message(split.chat_error().expect("error")),
        "Presence for «Arbeit» and «Privat» failed"
    );

    let (mut partial, work_state, personal_state) =
        publishing_pair(PresenceStatus::Busy, PresenceStatus::Busy);
    personal_state.borrow_mut().reject = true;
    partial
        .choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Away,
        })
        .expect("pick");
    assert_eq!(work_state.borrow().status, PresenceStatus::Away);
    assert_eq!(personal_state.borrow().status, PresenceStatus::Busy);
    assert_eq!(
        presence_marks(&partial.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, false),
            (PresenceStatus::Busy, false),
            (PresenceStatus::Away, true),
            (PresenceStatus::Offline, false),
        ]
    );
    assert_eq!(
        partial.settings_shown_message(partial.chat_error().expect("error")),
        "Erreichbarkeit für «Privat» fehlgeschlagen"
    );
    assert!(!format!("{:?}", partial.tray_snapshot()).contains("fehlgeschlagen"));

    let (mut agreed, work_state, personal_state) =
        publishing_pair(PresenceStatus::Available, PresenceStatus::Available);
    work_state.borrow_mut().reject = true;
    personal_state.borrow_mut().reject = true;
    agreed
        .choose_tray_row(&TrayMenuRow::PresenceChoice {
            status: PresenceStatus::Busy,
        })
        .expect("pick");
    assert_eq!(work_state.borrow().status, PresenceStatus::Available);
    assert_eq!(personal_state.borrow().status, PresenceStatus::Available);
    assert_eq!(
        presence_marks(&agreed.tray_snapshot().menu),
        vec![
            (PresenceStatus::Available, true),
            (PresenceStatus::Busy, false),
            (PresenceStatus::Away, false),
            (PresenceStatus::Offline, false),
        ]
    );
    assert_eq!(
        agreed.settings_shown_message(agreed.chat_error().expect("error")),
        "Erreichbarkeit für «Arbeit» und «Privat» fehlgeschlagen"
    );
}

#[test]
fn rejected_presence_choice_stays_on_the_error_line_after_the_inbox_refresh() {
    use xbabel_core::{PresenceStatus, TrayMenuRow, TrayPointerDecision};

    let (mut hub, state) = hub_with_publishing_presence(PresenceStatus::Available);
    state.borrow_mut().reject = true;
    hub.apply_window_visibility(TrayPointerDecision::Hide);
    hub.choose_tray_row(&TrayMenuRow::PresenceChoice {
        status: PresenceStatus::Away,
    })
    .expect("pick");
    hub.refresh_live_inbox_at(12);
    hub.apply_window_visibility(TrayPointerDecision::Show);

    assert!(hub.hub_window_visible());
    assert_eq!(
        hub.settings_shown_message(hub.chat_error().expect("error")),
        "Erreichbarkeit für «Arbeit» fehlgeschlagen"
    );
}

#[test]
fn ending_a_call_returns_the_presence_from_before_the_call() {
    use xbabel_core::PresenceStatus;

    let (mut hub, state) = hub_with_publishing_presence(PresenceStatus::Away);
    let work = AccountId("work".into());
    hub.apply_reported_call(work.clone(), Some(CallState::Connected));
    state.borrow_mut().status = PresenceStatus::InCall;

    hub.end_call(&work);

    assert_eq!(state.borrow().status, PresenceStatus::Away);
}
