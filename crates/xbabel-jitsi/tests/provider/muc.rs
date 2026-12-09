use crate::support::{BOUND_JID, DOCKER_CONFIG_JS, ENDPOINT, Harness, MEETING_URL, ROOM_JID};
use xbabel_core::CallProvider;

#[test]
fn the_muc_resource_is_the_first_eight_characters_of_the_bound_jid() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();

    let presence = link.up_to_muc_join(&h);

    assert_eq!(presence.a("to"), format!("{ROOM_JID}/{ENDPOINT}"));
}

#[test]
fn the_muc_join_carries_the_profile_display_name() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();

    let presence = link.up_to_muc_join(&h);

    assert_eq!(
        presence.child("nick").map(|n| n.text.as_str()),
        Some("Ada Hub")
    );
}

fn disco_features(h: &mut Harness) -> Vec<String> {
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();
    link.up_to_muc_join(h);
    link.send(&format!(
        r#"<iq xmlns="jabber:client" type="get" from="{ROOM_JID}/focus" to="{BOUND_JID}" id="disco-1"><query xmlns="http://jabber.org/protocol/disco#info"/></iq>"#
    ));
    let result = link.expect_where(h, "iq", |e| e.a("id") == "disco-1");
    assert_eq!(result.a("type"), "result");
    result
        .child("query")
        .expect("disco#info query")
        .all("feature")
        .map(|f| f.a("var").to_string())
        .collect()
}

#[test]
fn disco_info_advertises_json_encoded_sources_and_ssrc_rewriting() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));

    let features = disco_features(&mut h);

    for needed in [
        "http://jitsi.org/json-encoded-sources",
        "http://jitsi.org/ssrc-rewriting-1",
        "http://jitsi.org/source-name",
        "http://jitsi.org/receive-multiple-video-streams",
        "urn:xmpp:jingle:transports:dtls-sctp:1",
        "http://jitsi.org/visitors-1",
        "http://jitsi.org/start-muted-room-metadata",
        "http://jitsi.org/client-requirements-1",
    ] {
        assert!(features.iter().any(|f| f == needed), "missing {needed}");
    }
}

#[test]
fn disco_info_advertises_neither_rtp_mid_demux_nor_e2ee() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));

    let features = disco_features(&mut h);

    assert!(!features.is_empty());
    assert!(
        !features
            .iter()
            .any(|f| f.contains("rtp-mid-demux") || f.contains("e2ee")),
        "{features:?}"
    );
}

#[test]
fn the_muc_join_asks_for_vp8_first_in_the_codec_list() {
    let mut h = Harness::new(Some(DOCKER_CONFIG_JS));
    h.provider.join_meeting(MEETING_URL).unwrap();
    let mut link = h.accept_link();

    let presence = link.up_to_muc_join(&h);

    let codecs = presence
        .child("jitsi_participant_codecList")
        .map(|c| c.text.clone())
        .unwrap_or_default();
    assert_eq!(codecs.split(',').next(), Some("vp8"), "{codecs:?}");
}
