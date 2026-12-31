use crate::controller::HubController;
use crate::controller::call_volume::tests::hub_in_org_1_1;
use xbabel_core::{
    CallEvent, CallMediaSurface, CallTile, InterfaceLanguage, Participant, ParticipantOrigin,
};

const PEOPLE: [(&str, &str, ParticipantOrigin); 4] = [
    ("ada", "Ada", ParticipantOrigin::OwnOrganization),
    ("bea", "Bea", ParticipantOrigin::External),
    ("cem", "Cem", ParticipantOrigin::Guest),
    ("dora", "Dora", ParticipantOrigin::Unverified),
];

fn person(id: &str, name: &str) -> Participant {
    Participant {
        id: id.into(),
        display_name: name.into(),
        email: None,
    }
}

/// The names and marks of the **Lobby**, the tiles and the chips.
fn shown(hub: &HubController) -> [Vec<(String, Option<&'static str>)>; 3] {
    let lobby = hub.call_lobby_view().expect("lobby").rows;
    let tiles = hub.call_stage_view_model().expect("stage").remote_tiles;
    let chips = hub.call_cockpit_mails(0).participant_chips;
    [
        lobby
            .into_iter()
            .map(|row| (row.display_name, row.origin_mark))
            .collect(),
        tiles
            .into_iter()
            .map(|tile| (tile.display_name, tile.origin_mark))
            .collect(),
        chips
            .into_iter()
            .map(|chip| (chip.display_name, chip.origin_mark))
            .collect(),
    ]
}

#[test]
fn a_mark_behind_the_name_says_who_is_from_somewhere_else() {
    let (mut hub, org, _) = hub_in_org_1_1();
    // Eve's name only looks like a mark, and nothing is known about her.
    let mut people = PEOPLE.map(|(id, name, _)| person(id, name)).to_vec();
    people.push(person("eve", "Eve (Extern)"));
    let tiles = people.iter().cloned();
    let surface = CallMediaSurface {
        tiles: tiles.map(|participant| CallTile { participant }).collect(),
        shared_screen: None,
    };
    hub.apply_call_event(org.clone(), CallEvent::Lobby(people));
    hub.apply_call_event(org.clone(), CallEvent::Media(surface));
    let unmarked = shown(&hub);
    assert!(unmarked.iter().flatten().all(|(_, mark)| mark.is_none()));

    // The directory answers later, in two parts.
    for part in PEOPLE.chunks(2) {
        let origins = part.iter().map(|(id, _, origin)| (id.to_string(), *origin));
        hub.apply_call_event(
            org.clone(),
            CallEvent::ParticipantOrigins(origins.collect()),
        );
    }
    for (language, external, guest, unverified) in [
        (
            InterfaceLanguage::German,
            "Extern",
            "Gast",
            "Nicht verifiziert",
        ),
        (
            InterfaceLanguage::English,
            "External",
            "Guest",
            "Unverified",
        ),
    ] {
        hub.interface_language = language;
        let expected = [
            ("Ada", None),
            ("Bea", Some(external)),
            ("Cem", Some(guest)),
            ("Dora", Some(unverified)),
            ("Eve (Extern)", None),
        ]
        .map(|(name, mark)| (name.to_owned(), mark));
        for place in shown(&hub) {
            assert_eq!(place, expected);
        }
    }
}
