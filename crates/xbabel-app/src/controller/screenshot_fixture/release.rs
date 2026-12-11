//! The release side of the dev fixtures' seam (`screenshot_fixture`): no fixture screen
//! states, and the calendar views' clock is the UI's reading as it is. No fixture data.

use super::screen_state::ScreenState;
use super::*;

/// A release build knows no fixture screen state, so `chat-open`, `call-cockpit`, `palette`
/// and the others are unknown names there.
pub(super) const FIXTURE_SCREEN_STATE_NAMES: [(ScreenState, &str); 0] = [];

impl HubController {
    /// The calendar views' «now» from the UI's one wall-clock `reading`: in a release build
    /// nothing pins it. The controller never reads the wall clock itself.
    pub fn calendar_clock(
        &self,
        reading: chrono::DateTime<chrono::Utc>,
    ) -> chrono::DateTime<chrono::Utc> {
        reading
    }
}
