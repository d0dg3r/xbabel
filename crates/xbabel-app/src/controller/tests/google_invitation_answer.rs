//! Answering an **Invitation** event whose **InvitationCalendar** is a Google calendar
//! (account-calendars 12): the answer reaches the Google copy, also when the **UnifiedEvent**
//! merges it behind another **CalendarSource**.

use super::event_answer::{answer_selected_event, answer_selected_event_with};
use super::invitation_answer::{invitation_event, store_and_select};
use super::*;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
use xbabel_core::RsvpStatus;
use xbabel_store::InMemorySecretStore;

/// The **Invitation** as the Google calendar holds it, event id `g-inv-1`.
fn stored_google_invitation() -> String {
    serde_json::json!({
        "id": "g-inv-1",
        "iCalUID": "inv-1@example.com",
        "sequence": 2,
        "summary": "Planung",
        "start": { "dateTime": "2026-12-15T10:00:00+01:00" },
        "end": { "dateTime": "2026-12-15T10:30:00+01:00" },
        "organizer": { "email": "organizer@example.com", "displayName": "Ada" },
        "attendees": [
            { "email": "owner@example.com", "displayName": "Owner", "responseStatus": "needsAction" },
            { "email": "bob@example.com", "responseStatus": "accepted" }
        ]
    })
    .to_string()
}

/// A Google API holding `stored_google_invitation`: the token endpoint grants a token, the
/// `iCalUID` lookup lists the event, a GET of the event and a PATCH answer it. Every request
/// line is reported.
fn spawn_google() -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind google mock");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let (sender, seen) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buf = [0u8; 16384];
            let n = stream.read(&mut buf).unwrap_or(0);
            let request_line = String::from_utf8_lossy(&buf[..n])
                .lines()
                .next()
                .unwrap_or("")
                .to_string();
            let body = if request_line.contains("/token") {
                r#"{"access_token":"ya29.mock","expires_in":3600,"token_type":"Bearer"}"#.into()
            } else if request_line.contains("iCalUID=") {
                format!(r#"{{"items":[{}]}}"#, stored_google_invitation())
            } else {
                stored_google_invitation()
            };
            let reply = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            sender.send(request_line).ok();
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (base, seen)
}

/// A Hub with the IMAP **MailSource** owner@example.com whose **InvitationCalendar** is the
/// Google calendar «Privat» of the Google login owner.private@example.com at `base`. Returns
/// the Hub and that calendar's id.
fn hub_with_google_invitation_calendar(base: &str) -> (HubController, String) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let mail_source_id = hub
        .add_imap_mail_source(
            "Postfach",
            "imap.example.com",
            "owner@example.com",
            "s3cret",
            ContextKind::Personal,
            Some(993),
        )
        .expect("imap");
    let calendar_id = hub
        .add_google_calendar_sources(
            "Google".into(),
            Some("owner.private@example.com".into()),
            ContextKind::Personal,
            &GoogleOAuthSecret {
                client_id: "cid".into(),
                client_secret: None,
                refresh_token: "rt".into(),
                token_endpoint: Some(format!("{base}/token")),
                granted_at_epoch_secs: None,
                scopes: Vec::new(),
            },
            base,
            vec![GoogleCalendarInfo {
                id: "primary".into(),
                summary: "Privat".into(),
                primary: true,
                writable: true,
                background_color: None,
            }],
        )
        .expect("google")
        .remove(0)
        .id;
    hub.set_mail_invitation_calendar(&mail_source_id, Some(calendar_id.clone()))
        .expect("assign");
    (hub, calendar_id)
}

#[test]
fn accepting_a_merged_invitation_finds_the_google_copy_by_its_ical_uid() {
    let (base, seen) = spawn_google();
    let (mut hub, google_calendar_id) = hub_with_google_invitation_calendar(&base);
    let org_calendar_id = hub
        .add_caldav_sources(
            "Firma",
            "owner@work.example.com",
            "work-password",
            ContextKind::Work,
            vec![crate::controller::DiscoveredCalendar {
                name: "Team".into(),
                url: "https://dav.example.com/cal/team/".into(),
                color_hex: "#2DD4BF".into(),
                writable: true,
            }],
        )
        .expect("org caldav")
        .remove(0);
    store_and_select(
        &mut hub,
        UnifiedEvent {
            source_ids: vec![org_calendar_id, google_calendar_id],
            ..invitation_event("", "https://dav.example.com/cal/team/planung.ics".into())
        },
    );

    answer_selected_event(&mut hub, RsvpStatus::Accepted).expect("accept");

    let requests: Vec<String> = seen.try_iter().collect();
    assert!(
        requests
            .iter()
            .any(|line| line == "PATCH /calendars/primary/events/g-inv-1 HTTP/1.1"),
        "{requests:?}"
    );
}

#[test]
fn accepting_a_google_invitation_replies_with_the_identity_google_holds() {
    let (base, _seen) = spawn_google();
    let (mut hub, google_calendar_id) = hub_with_google_invitation_calendar(&base);
    store_and_select(
        &mut hub,
        invitation_event(
            &google_calendar_id,
            format!("{base}/calendars/primary/events/g-inv-1"),
        ),
    );
    let sender = xbabel_mail::FakeReplySender::default();

    answer_selected_event_with(&mut hub, RsvpStatus::Accepted, &sender).expect("accept");

    let replied: Vec<(String, u32, Option<String>, i64, i64)> = sender
        .sent()
        .into_iter()
        .map(|sent| {
            let invitation = sent.reply.invitation;
            (
                invitation.uid,
                invitation.sequence,
                invitation.organizer,
                invitation.start_epoch_secs,
                invitation.end_epoch_secs,
            )
        })
        .collect();
    assert_eq!(
        replied,
        vec![(
            "inv-1@example.com".to_string(),
            2,
            Some("organizer@example.com".to_string()),
            1_797_325_200,
            1_797_327_000,
        )]
    );
}
