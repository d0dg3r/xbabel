//! The reply to the organizer of an **Invitation** (account-calendars 09): after the answer is
//! in the **InvitationCalendar**, the **Hub** sends one iTIP `METHOD:REPLY` mail from the IMAP
//! login through the SMTP server of that mailbox. The sender is a fake; the SMTP dialogue
//! itself is tested in `xbabel-mail` (`smtp_reply`).

use super::invitation_answer::{
    hub_with_invitation_calendar, invitation_event, next_request, spawn_caldav, store_and_select,
};
use super::*;
use xbabel_core::RsvpStatus;
use xbabel_mail::{FakeReplySender, SmtpServer};

/// The **Invitation** event of `hub_with_invitation_calendar`, selected, with a fake sender in
/// place of SMTP.
fn selected_invitation(base: &str) -> (HubController, FakeReplySender) {
    let mut setup = hub_with_invitation_calendar(format!("{base}/cal/einladungen/"));
    let href = format!("{base}/cal/einladungen/inv-1-example-com.ics");
    store_and_select(
        &mut setup.hub,
        invitation_event(&setup.invitation_calendar_id, href),
    );
    let sender = FakeReplySender::default();
    setup.hub.invitation_reply_sender = Box::new(sender.clone());
    (setup.hub, sender)
}

#[test]
fn accepting_an_invitation_sends_one_reply_from_the_imap_login_to_the_organizer() {
    let (base, _seen) = spawn_caldav();
    let (mut hub, sender) = selected_invitation(&base);

    hub.rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    let sent: Vec<(SmtpServer, String, String, String, Option<String>)> = sender
        .sent()
        .into_iter()
        .map(|sent| {
            (
                sent.server,
                sent.login.username,
                sent.login.password,
                sent.reply.owner_address,
                sent.reply.invitation.organizer,
            )
        })
        .collect();
    assert_eq!(
        sent,
        vec![(
            SmtpServer {
                host: "imap.example.com".into(),
                port: 587,
            },
            "owner@example.com".to_string(),
            "s3cret".to_string(),
            "owner@example.com".to_string(),
            Some("organizer@example.com".to_string()),
        )]
    );
}

#[test]
fn a_failed_reply_shows_its_error_on_the_event() {
    let (base, _seen) = spawn_caldav();
    let (mut hub, _) = selected_invitation(&base);
    hub.resolve_interface_language("de");
    hub.invitation_reply_sender = Box::new(FakeReplySender::refusing(
        "SMTP send failed: permanent error (535): 5.7.8 Authentication credentials invalid",
    ));

    hub.rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    assert_eq!(
        hub.event_inspector().expect("selected").reply_error,
        Some(
            "Antwort an den Organisator nicht gesendet: SMTP send failed: permanent error (535): \
             5.7.8 Authentication credentials invalid"
                .to_string()
        )
    );
}

#[test]
fn a_failed_reply_keeps_the_answer_in_the_calendar() {
    let (base, seen) = spawn_caldav();
    let (mut hub, _) = selected_invitation(&base);
    hub.invitation_reply_sender = Box::new(FakeReplySender::refusing("SMTP send failed"));

    hub.rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    let _get = next_request(&seen);
    let put = next_request(&seen);
    assert_eq!(
        (
            put.body
                .contains("ATTENDEE;CN=Owner;PARTSTAT=ACCEPTED:mailto:owner@example.com\r\n"),
            hub.selected_event().and_then(|event| event.rsvp_status),
        ),
        (true, Some(RsvpStatus::Accepted))
    );
}

#[test]
fn an_english_hub_says_the_reply_to_the_organizer_was_not_sent() {
    let (base, _seen) = spawn_caldav();
    let (mut hub, _) = selected_invitation(&base);
    hub.resolve_interface_language("en");
    hub.invitation_reply_sender = Box::new(FakeReplySender::refusing("SMTP send failed"));

    hub.rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    assert_eq!(
        hub.event_inspector().expect("selected").reply_error,
        Some("Reply to the organizer not sent: SMTP send failed".to_string())
    );
}

#[test]
fn declining_an_invitation_replies_declined_for_the_deleted_copy() {
    let (base, _seen) = spawn_caldav();
    let (mut hub, sender) = selected_invitation(&base);

    hub.rsvp_selected_event(RsvpStatus::Declined)
        .expect("decline");

    let sent: Vec<(RsvpStatus, String)> = sender
        .sent()
        .into_iter()
        .map(|sent| (sent.reply.status, sent.reply.invitation.uid))
        .collect();
    assert_eq!(
        sent,
        vec![(RsvpStatus::Declined, "inv-1@example.com".to_string())]
    );
}

#[test]
fn a_failed_reply_to_a_declined_invitation_shows_on_the_mail_source_row() {
    let (base, _seen) = spawn_caldav();
    let (mut hub, _) = selected_invitation(&base);
    hub.resolve_interface_language("de");
    hub.invitation_reply_sender = Box::new(FakeReplySender::refusing("SMTP send failed"));
    let mail_source_id = hub.config().mail_sources[0].id.clone();

    hub.rsvp_selected_event(RsvpStatus::Declined)
        .expect("decline");

    assert_eq!(
        hub.settings_mail_source_status(&mail_source_id),
        Some("Antwort an den Organisator nicht gesendet: SMTP send failed".to_string())
    );
}

#[test]
fn the_reply_goes_through_the_smtp_host_saved_on_the_card() {
    let (base, _seen) = spawn_caldav();
    let (mut hub, sender) = selected_invitation(&base);
    let mail_source_id = hub.config().mail_sources[0].id.clone();
    hub.set_mail_smtp_host(&mail_source_id, "smtp.example.com")
        .expect("save");

    hub.rsvp_selected_event(RsvpStatus::Accepted)
        .expect("accept");

    let servers: Vec<SmtpServer> = sender.sent().into_iter().map(|sent| sent.server).collect();
    assert_eq!(
        servers,
        vec![SmtpServer {
            host: "smtp.example.com".into(),
            port: 587,
        }]
    );
}
