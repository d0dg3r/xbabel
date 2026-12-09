//! Which Teams Org roster members the **Hub** shows as **Participant** tiles.

use super::*;

/// Teams marks service bots (recorder, captions, apps) with this MRI prefix. They are no
/// **Participant**: the mixer lists them without a name, even in a 1:1 **Call**.
const BOT_PREFIX: &str = "28:";

/// The media surface of a roster: one tile per person in the **Call**, and the screen
/// one of them shares.
pub(super) fn media_surface(entries: &[calling::RosterEntry]) -> CallMediaSurface {
    let people = || {
        entries
            .iter()
            .filter(|entry| !entry.mri.starts_with(BOT_PREFIX))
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

fn participant(entry: &calling::RosterEntry) -> Participant {
    Participant {
        id: entry.mri.clone(),
        display_name: entry.display_name.clone(),
        email: None,
    }
}
