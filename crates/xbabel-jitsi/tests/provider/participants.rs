//! **Participant**s from MUC presence: join, leave, mute and camera (ticket jitsi-native-call 07).

use xbabel_core::{
    CallEvent, CallMediaSurface, CallParticipantMarks, CallParticipantState, CallProvider,
};

use crate::support::{DOCKER_CONFIG_JS, Harness, MEETING_URL, ROOM_JID, ServerLink};

const BROWSER: &str = "b7c41d02";

fn joined() -> (Harness, ServerLink) {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(&h);
    (h, link)
}

/// A browser **Participant**'s presence as jitsi-meet sends it.
fn browser_presence(nick: &str, audio_muted: bool, video_muted: bool) -> String {
    format!(
        r#"<presence xmlns="jabber:client" from="{ROOM_JID}/{BROWSER}"><x xmlns="http://jabber.org/protocol/muc#user"><item affiliation="none" role="participant"/></x><SourceInfo>{{"{BROWSER}-a0":{{"muted":{audio_muted}}},"{BROWSER}-v0":{{"muted":{video_muted},"videoType":"camera"}}}}</SourceInfo><nick xmlns="http://jabber.org/protocol/nick">{nick}</nick></presence>"#
    )
}

fn last_surface(events: &[CallEvent]) -> CallMediaSurface {
    events
        .iter()
        .rev()
        .find_map(|e| match e {
            CallEvent::Media(surface) => Some(surface.clone()),
            _ => None,
        })
        .expect("a Media event")
}

#[test]
fn a_joining_participant_becomes_a_tile_with_its_nick() {
    let (mut h, link) = joined();

    link.send(&browser_presence("Browser", false, false));

    let events = h.events_until(|e| matches!(e, CallEvent::Media(_)));
    let tiles: Vec<(String, String)> = last_surface(&events)
        .tiles
        .into_iter()
        .map(|t| (t.participant.id, t.participant.display_name))
        .collect();
    assert_eq!(tiles, vec![(BROWSER.to_string(), "Browser".to_string())]);
}

#[test]
fn a_leaving_participant_loses_its_tile() {
    let (mut h, link) = joined();
    link.send(&browser_presence("Browser", false, false));
    h.events_until(|e| matches!(e, CallEvent::Media(s) if !s.tiles.is_empty()));

    link.send(&format!(
        r#"<presence xmlns="jabber:client" type="unavailable" from="{ROOM_JID}/{BROWSER}"/>"#
    ));

    let events = h.events_until(|e| matches!(e, CallEvent::Media(s) if s.tiles.is_empty()));
    assert!(last_surface(&events).tiles.is_empty());
}

fn last_marks(events: &[CallEvent]) -> CallParticipantMarks {
    events
        .iter()
        .rev()
        .find_map(|e| match e {
            CallEvent::ParticipantMarks(marks) => Some(marks.clone()),
            _ => None,
        })
        .expect("a ParticipantMarks event")
}

#[test]
fn source_info_reports_the_participants_mute_and_camera_state() {
    let (mut h, link) = joined();

    link.send(&browser_presence("Browser", true, false));

    let events = h.events_until(|e| matches!(e, CallEvent::ParticipantMarks(_)));
    assert_eq!(
        last_marks(&events).states,
        vec![CallParticipantState {
            participant_id: BROWSER.into(),
            muted: true,
            camera: true,
        }]
    );
}

#[test]
fn the_provider_keeps_the_last_tiles_as_its_call_media() {
    let (mut h, link) = joined();

    link.send(&browser_presence("Browser", false, true));
    h.events_until(|e| matches!(e, CallEvent::Media(_)));

    let tiles = h.provider.call_media().expect("Hub-owned media").tiles;
    assert_eq!(tiles.len(), 1);
    assert_eq!(tiles[0].participant.display_name, "Browser");
}
