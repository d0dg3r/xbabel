//! The fixture **Call** **Provider** of the dev fixtures: the Teams Org **Account** of the
//! fixture chat. It answers an outgoing **Call** at once with Anna Example on the **Call**
//! surface and her camera off. Nothing leaves the process; no media device opens.
//! For `call-load` it holds three **Participant**s and switches the synthetic load on and off
//! with the **Call** (see `call_load.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use xbabel_core::{
    AccountId, CallMediaSurface, CallProvider, CallState, CallTile, Participant, ProviderError,
};

use super::chat::{ANNA_EMAIL, ANNA_ID, ANNA_NAME};

/// **Call** **Provider** of the dev fixtures. One **Call** at a time, held in memory.
pub(super) struct FixtureCall {
    account_id: AccountId,
    state: Option<CallState>,
    muted: bool,
    participants: Vec<Participant>,
    /// Set while connected: the synthetic load sends pictures only then.
    streaming: Option<Arc<AtomicBool>>,
}

impl FixtureCall {
    pub(super) fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            state: None,
            muted: false,
            participants: vec![Self::anna()],
            streaming: None,
        }
    }

    /// The `call-load` **Call**: the three camera **Participant**s of the synthetic load.
    pub(super) fn with_load(account_id: AccountId, streaming: Arc<AtomicBool>) -> Self {
        let participants = super::call_load::CAMERAS
            .iter()
            .map(|(id, name)| Participant {
                id: (*id).into(),
                display_name: (*name).into(),
                email: (*id == ANNA_ID).then(|| ANNA_EMAIL.into()),
            })
            .collect();
        Self {
            participants,
            streaming: Some(streaming),
            ..Self::new(account_id)
        }
    }

    fn anna() -> Participant {
        Participant {
            id: ANNA_ID.into(),
            display_name: ANNA_NAME.into(),
            email: Some(ANNA_EMAIL.into()),
        }
    }

    fn set_state(&mut self, state: Option<CallState>) {
        self.state = state;
        if let Some(streaming) = &self.streaming {
            streaming.store(state == Some(CallState::Connected), Ordering::Relaxed);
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
        self.set_state(Some(CallState::Connected));
        self.muted = false;
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.set_state(Some(CallState::Connected));
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.set_state(None);
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.set_state(None);
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.muted = muted;
        Ok(())
    }

    fn is_muted(&self) -> bool {
        self.muted
    }

    /// The tiles on the **Hub** **Call** surface. In `call-cockpit` Anna sends no video, so her
    /// monogram **Avatar** shows; in `call-load` the synthetic load fills the tiles.
    fn call_media(&self) -> Option<CallMediaSurface> {
        (self.state == Some(CallState::Connected)).then(|| CallMediaSurface {
            tiles: self
                .participants
                .iter()
                .map(|participant| CallTile {
                    participant: participant.clone(),
                })
                .collect(),
            shared_screen: None,
        })
    }
}
