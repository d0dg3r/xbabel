use crate::support::{DOCKER_CONFIG_JS, ENDPOINT, Harness, MEETING_URL, ROOM_JID};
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

    assert_eq!(presence.child("nick").map(|n| n.text.as_str()), Some("Ada Hub"));
}
