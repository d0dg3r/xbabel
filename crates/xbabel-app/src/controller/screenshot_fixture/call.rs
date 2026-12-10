//! The fixture **Call** **Provider** of the dev fixtures: the Teams Org **Account** of the
//! fixture chat. It answers an outgoing **Call** at once with Anna Example on the **Call**
//! surface and her camera off. Nothing leaves the process; no media device opens.

use xbabel_core::{
    AccountId, CallMediaSurface, CallProvider, CallState, CallTile, Participant, ProviderError,
};

use super::chat::{ANNA_EMAIL, ANNA_ID, ANNA_NAME};

/// **Call** **Provider** of the dev fixtures. One **Call** at a time, held in memory.
pub(super) struct FixtureCall {
    account_id: AccountId,
    state: Option<CallState>,
    muted: bool,
}

impl FixtureCall {
    pub(super) fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            state: None,
            muted: false,
        }
    }

    fn anna() -> Participant {
        Participant {
            id: ANNA_ID.into(),
            display_name: ANNA_NAME.into(),
            email: Some(ANNA_EMAIL.into()),
        }
    }
}

impl CallProvider for FixtureCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn audio_call_ready(&self) -> bool {
        true
    }

    /// The other side answers at once: the **Call** is connected when the place returns.
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        self.state = Some(CallState::Connected);
        self.muted = false;
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Connected);
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.state = None;
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = None;
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.muted = muted;
        Ok(())
    }

    fn is_muted(&self) -> bool {
        self.muted
    }

    /// Anna's tile on the **Hub** **Call** surface. She sends no video, so her monogram
    /// **Avatar** shows.
    fn call_media(&self) -> Option<CallMediaSurface> {
        (self.state == Some(CallState::Connected)).then(|| CallMediaSurface {
            tiles: vec![CallTile {
                participant: Self::anna(),
            }],
            shared_screen: None,
        })
    }
}
