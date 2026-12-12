//! An answer runs in the background (account-calendars 13): choosing Accept, Maybe or Decline
//! hands out a plain request and marks the answer pending; the shell runs it off the UI side;
//! the Hub applies the result when it lands.

use super::invitation_answer::{
    hub_with_invitation_calendar, invitation_event, spawn_caldav, store_and_select,
};
use super::*;
use std::time::Duration;
use xbabel_core::RsvpStatus;

/// The **Invitation** event of `hub_with_invitation_calendar` at the CalDAV mock `base`,
/// selected.
fn selected_invitation(base: &str) -> HubController {
    let mut setup = hub_with_invitation_calendar(format!("{base}/cal/einladungen/"));
    let href = format!("{base}/cal/einladungen/inv-1-example-com.ics");
    store_and_select(
        &mut setup.hub,
        invitation_event(&setup.invitation_calendar_id, href),
    );
    setup.hub
}

#[test]
fn choosing_accept_returns_before_any_request_is_sent() {
    let (base, seen) = spawn_caldav();
    let mut hub = selected_invitation(&base);

    let _ = hub
        .rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    assert!(
        seen.recv_timeout(Duration::from_millis(300)).is_err(),
        "a request went out on the click"
    );
}

#[test]
fn a_chosen_answer_shows_as_pending_in_the_inspector() {
    let (base, _seen) = spawn_caldav();
    let mut hub = selected_invitation(&base);
    hub.resolve_interface_language("de");

    let _ = hub
        .rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    assert_eq!(
        hub.event_inspector().expect("selected").answer_pending,
        Some("Antwort wird gesendet…")
    );
}

#[test]
fn the_pending_answer_is_the_active_segment() {
    let (base, _seen) = spawn_caldav();
    let mut hub = selected_invitation(&base);

    let _ = hub
        .rsvp_selected_event(RsvpStatus::Tentative)
        .expect("maybe");

    let active: Vec<RsvpStatus> = hub
        .event_inspector()
        .expect("selected")
        .rsvp
        .iter()
        .filter(|segment| segment.active)
        .map(|segment| segment.status)
        .collect();
    assert_eq!(active, vec![RsvpStatus::Tentative]);
}

#[test]
fn a_landed_answer_is_no_longer_pending() {
    let (base, _seen) = spawn_caldav();
    let mut hub = selected_invitation(&base);

    answer_selected_event(&mut hub, RsvpStatus::Accepted).expect("accept");

    assert_eq!(
        hub.event_inspector().expect("selected").answer_pending,
        None
    );
}

/// A Hub holding the own event «Planung» in the CalDAV calendar «Team», answered Maybe, at a
/// server that refuses every connection.
fn own_event_on_a_dead_server() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    let calendar_id = hub
        .add_caldav_sources(
            "Firma",
            "owner@example.com",
            "app-password",
            ContextKind::Work,
            vec![crate::controller::DiscoveredCalendar {
                name: "Team".into(),
                url: "http://127.0.0.1:1/cal/team/".into(),
                color_hex: "#2DD4BF".into(),
                writable: true,
            }],
        )
        .expect("caldav")
        .remove(0);
    store_and_select(
        &mut hub,
        UnifiedEvent {
            id: "ev-own-1".into(),
            ical_uid: Some("own-1@example.com".into()),
            title: "Planung".into(),
            start_epoch_secs: 1_797_325_200,
            end_epoch_secs: 1_797_327_000,
            source_ids: vec![calendar_id],
            remote_href: Some("http://127.0.0.1:1/cal/team/own-1.ics".into()),
            rsvp_status: Some(RsvpStatus::Tentative),
            ..UnifiedEvent::default()
        },
    );
    hub
}

#[test]
fn a_failed_answer_restores_the_old_answer() {
    let mut hub = own_event_on_a_dead_server();

    answer_selected_event(&mut hub, RsvpStatus::Accepted).expect("accept");

    assert_eq!(
        hub.selected_event().and_then(|event| event.rsvp_status),
        Some(RsvpStatus::Tentative)
    );
}

#[test]
fn a_landed_answer_sets_the_events_answer() {
    let (base, _seen) = spawn_caldav();
    let mut hub = selected_invitation(&base);

    answer_selected_event(&mut hub, RsvpStatus::Accepted).expect("accept");

    assert_eq!(
        hub.selected_event().and_then(|event| event.rsvp_status),
        Some(RsvpStatus::Accepted)
    );
}

#[test]
fn a_failed_answer_shows_its_error_on_its_calendar_source() {
    let mut hub = own_event_on_a_dead_server();

    answer_selected_event(&mut hub, RsvpStatus::Accepted).expect("accept");

    let failed: Vec<&str> = hub
        .last_sync_errors()
        .iter()
        .map(|error| error.source_name.as_str())
        .collect();
    assert_eq!(failed, ["Team"]);
}

#[test]
fn an_english_hub_shows_the_answer_as_sending() {
    let (base, _seen) = spawn_caldav();
    let mut hub = selected_invitation(&base);
    hub.resolve_interface_language("en");

    let _ = hub
        .rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    assert_eq!(
        hub.event_inspector().expect("selected").answer_pending,
        Some("Sending answer…")
    );
}

/// Chooses `status` on the selected event and lands its background run, as the shell does;
/// `sender` stands in for SMTP.
pub(super) fn answer_selected_event_with(
    hub: &mut HubController,
    status: RsvpStatus,
    sender: &dyn xbabel_mail::InvitationReplySender,
) -> Result<(), StoreError> {
    if let Some(answer) = hub.rsvp_selected_event(status)? {
        let answered = run_event_answer(answer, &hub.secrets, sender);
        hub.apply_event_answer(answered)?;
    }
    Ok(())
}

/// `answer_selected_event_with` and a recording sender that sends nothing.
pub(super) fn answer_selected_event(
    hub: &mut HubController,
    status: RsvpStatus,
) -> Result<(), StoreError> {
    answer_selected_event_with(hub, status, &xbabel_mail::FakeReplySender::default())
}
