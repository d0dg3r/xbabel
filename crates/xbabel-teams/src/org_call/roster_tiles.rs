//! Which Teams Org roster members the **Hub** shows as **Participant** tiles.

use super::*;

/// Teams marks service bots (recorder, captions, apps) with this MRI prefix. They are no
/// **Participant**: the mixer lists them without a name, even in a 1:1 **Call**.
const BOT_PREFIX: &str = "28:";

/// The media surface of a roster: one tile per person in the **Call**, and the screen
/// one of them shares. A person still in the lobby is not in the **Call** yet.
pub(super) fn media_surface(entries: &[calling::RosterEntry]) -> CallMediaSurface {
    let people = || {
        entries
            .iter()
            .filter(|entry| !entry.mri.starts_with(BOT_PREFIX) && !entry.in_lobby)
    };
    CallMediaSurface {
        tiles: people()
            .map(|entry| CallTile {
                participant: participant(entry),
            })
            .collect(),
        shared_screen: people()
            .find(|entry| entry.sharing)
            .map(|entry| CallScreenShare {
                participant: participant(entry),
            }),
    }
}

/// Whether somebody besides `own_mri` is in the **Call**.
pub(super) fn has_others(entries: &[calling::RosterEntry], own_mri: &str) -> bool {
    entries
        .iter()
        .any(|entry| entry.mri != own_mri && !entry.mri.starts_with(BOT_PREFIX) && !entry.in_lobby)
}

/// The people waiting in the meeting lobby; the **Hub** marks them and offers to admit them.
pub(super) fn lobby(entries: &[calling::RosterEntry]) -> Vec<Participant> {
    entries
        .iter()
        .filter(|entry| entry.in_lobby && !entry.mri.starts_with(BOT_PREFIX))
        .map(participant)
        .collect()
}

fn participant(entry: &calling::RosterEntry) -> Participant {
    Participant {
        id: entry.mri.clone(),
        display_name: entry.display_name.clone(),
        email: None,
    }
}
