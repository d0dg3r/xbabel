//! How wide each **Participant** is drawn in the live **Call**: the **Provider** asks for each
//! picture in that size.

use std::collections::HashMap;

use super::*;
use xbabel_core::{CallCommand, ParticipantTile};

/// The width of a person whose tile is not drawn, in device pixels: a tile of the strip. The
/// picture is there at once when the tile comes back.
pub const HIDDEN_TILE_WIDTH: u32 = 176;

/// Widths change with every pixel of a window that is resized; the **Provider** hears of steps.
const WIDTH_STEP: u32 = 16;

impl HubController {
    /// Tells the **Provider** the width of everybody in the live Teams **Call**. `drawn` holds
    /// the tiles on the screen, in device pixels. Nothing is sent while nothing changed.
    pub fn report_drawn_call_tiles(&mut self, drawn: &HashMap<String, u32>) {
        let Some(account_id) = self.active_call_account().cloned() else {
            return;
        };
        if !matches!(
            self.provider_of_account(&account_id),
            ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
        ) {
            return;
        }
        let Some(stage) = self.call_stage_view_model() else {
            return;
        };
        let mut tiles: Vec<ParticipantTile> = stage
            .remote_tiles
            .into_iter()
            .map(|tile| {
                let width = drawn.get(&tile.participant_id).copied();
                ParticipantTile {
                    width: width
                        .filter(|width| *width > 0)
                        .unwrap_or(HIDDEN_TILE_WIDTH)
                        .next_multiple_of(WIDTH_STEP),
                    participant_id: tile.participant_id,
                }
            })
            .collect();
        tiles.sort_by(|one, other| one.participant_id.cmp(&other.participant_id));
        if tiles == self.call.reported_tiles {
            return;
        }
        self.call.reported_tiles.clone_from(&tiles);
        // The page of a Teams Personal **Account** has no such request. It keeps its own size.
        if let Ok(provider) = self.call_provider_mut(&account_id) {
            let _ = provider.dispatch_call_command(CallCommand::SetTileWidths(tiles));
        }
    }
}

#[cfg(test)]
#[path = "call_tile_widths_tests.rs"]
mod tests;
