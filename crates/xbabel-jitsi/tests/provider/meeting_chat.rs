//! **MeetingChat** in and out: MUC `groupchat` bodies (ticket jitsi-native-call 08).

use xbabel_core::{CallEvent, CallProvider, ChatLine};

use crate::support::{DOCKER_CONFIG_JS, ENDPOINT, Harness, MEETING_URL, ROOM_JID, ServerLink};

const BROWSER: &str = "b7c41d02";

fn joined() -> (Harness, ServerLink) {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);
    (h, link)
}

fn chat_lines(events: &[CallEvent]) -> Vec<ChatLine> {
    events
        .iter()
        .filter_map(|e| match e {
            CallEvent::MeetingChat(line) => Some(line.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_groupchat_body_arrives_as_a_meeting_chat_line_with_the_senders_nick() {
    let (mut h, link) = joined();

    link.send(&format!(
        r#"<message xmlns="jabber:client" type="groupchat" from="{ROOM_JID}/{BROWSER}"><body>Hallo Hub</body><nick xmlns="http://jabber.org/protocol/nick">Browser</nick></message>"#
    ));

    let events = h.events_until(|e| matches!(e, CallEvent::MeetingChat(_)));
    let lines: Vec<(String, Option<String>, bool)> = chat_lines(&events)
        .into_iter()
        .map(|l| (l.body, l.sender_name, l.from_self))
        .collect();
    assert_eq!(
        lines,
        vec![("Hallo Hub".to_string(), Some("Browser".to_string()), false)]
    );
}

#[test]
fn sending_posts_a_groupchat_message_with_our_nick() {
    let (mut h, mut link) = joined();

    h.provider.send_meeting_chat("Hallo Raum").unwrap();

    let message = link.expect(&h, "message");
    assert_eq!(
        (
            message.a("to"),
            message.a("type"),
            message.child("body").map(|b| b.text.as_str()),
            message.child("nick").map(|n| n.text.as_str()),
        ),
        (ROOM_JID, "groupchat", Some("Hallo Raum"), Some("Ada Hub"))
    );
}

#[test]
fn our_own_message_coming_back_from_the_room_is_not_a_second_line() {
    let (mut h, link) = joined();

    link.send(&format!(
        r#"<message xmlns="jabber:client" type="groupchat" from="{ROOM_JID}/{ENDPOINT}"><body>Hallo Raum</body><nick xmlns="http://jabber.org/protocol/nick">Ada Hub</nick></message>"#
    ));
    link.send(&format!(
        r#"<message xmlns="jabber:client" type="groupchat" from="{ROOM_JID}/{BROWSER}"><body>Hallo Ada</body></message>"#
    ));

    let events = h.events_until(|e| matches!(e, CallEvent::MeetingChat(_)));
    let bodies: Vec<String> = chat_lines(&events).into_iter().map(|l| l.body).collect();
    assert_eq!(bodies, vec!["Hallo Ada".to_string()]);
}

/// The **TranscriptConsent** request as the **Hub** sends it: two lines, German and English.
const CONSENT_REQUEST: &str = "Ada Hub möchte diesen Call lokal auf diesem Computer \
     transkribieren (keine Cloud). Bitte antworte mit «ja» / «yes», um zuzustimmen, oder \
     «nein» / «no», um abzulehnen.\nAda Hub would like to transcribe this call locally on this \
     computer (no cloud). Please reply «ja» / «yes» to agree, or «nein» / «no» to decline.";

#[test]
fn the_transcript_consent_request_goes_out_unchanged_as_one_meeting_chat_message() {
    let (mut h, mut link) = joined();

    h.provider.send_meeting_chat(CONSENT_REQUEST).unwrap();

    let message = link.expect(&h, "message");
    assert_eq!(
        message.child("body").map(|b| b.text.as_str()),
        Some(CONSENT_REQUEST)
    );
}
