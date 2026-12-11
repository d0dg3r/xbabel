//! Read receipts of the open **Conversation** or **Channel**, kept per id in **Hub** state and
//! loaded off the UI side on the tick. Render (`open_read_receipts`) only reads what this module
//! stored (call-frame-budget 08).

use super::*;
use xbabel_core::ReadReceipt;

/// The last known read receipts per **Conversation** or **Channel**, and the load in flight.
#[derive(Debug, Default)]
pub(crate) struct OpenReadReceipts {
    known: HashMap<String, Vec<ReadReceipt>>,
    /// The open id whose receipts were last asked for. Another open id starts a new load.
    requested: Option<String>,
    /// The id whose background load has started and was not taken yet.
    pending: Option<String>,
    /// A message was sent or arrived in the requested id: load its receipts again.
    reload: bool,
}

impl HubController {
    /// The last known read receipts of `target_id`; none while the first load is pending.
    pub fn open_read_receipts(&self, target_id: &str) -> Vec<ReadReceipt> {
        self.open_read_receipts
            .known
            .get(target_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Every tick: take a finished receipt load, and start one when another **Conversation** or
    /// **Channel** is open than was asked for. `true` when the open receipts changed.
    pub fn poll_open_read_receipts(&mut self) -> bool {
        let Some(open_id) = self
            .open_thread
            .as_ref()
            .map(|thread| thread.conversation_id.clone())
        else {
            self.open_read_receipts.requested = None;
            return false;
        };
        let changed = self.take_open_read_receipts(&open_id);
        let state = &mut self.open_read_receipts;
        if state.pending.is_none()
            && (state.reload || state.requested.as_deref() != Some(open_id.as_str()))
        {
            state.requested = Some(open_id.clone());
            state.reload = false;
            return self.begin_open_read_receipts(&open_id) || changed;
        }
        changed
    }

    /// A message was sent or arrived in `target_id`: when it is open, the next tick loads its
    /// receipts again.
    pub(crate) fn note_read_receipts_stale(&mut self, target_id: &str) {
        let state = &mut self.open_read_receipts;
        if state.requested.as_deref() == Some(target_id) {
            state.reload = true;
        }
    }

    /// Take the finished background load and keep it under its id. `true` when that is `open_id`.
    fn take_open_read_receipts(&mut self, open_id: &str) -> bool {
        let Some(pending_id) = self.open_read_receipts.pending.clone() else {
            return false;
        };
        let Some(provider) = self.receipt_provider(&pending_id) else {
            self.open_read_receipts.pending = None;
            return false;
        };
        let Some((loaded_id, loaded)) = provider.take_background_read_receipts() else {
            return false;
        };
        self.open_read_receipts.pending = None;
        self.keep_read_receipts(loaded_id.clone(), loaded) && loaded_id == open_id
    }

    /// Ask the **ChatProvider** of `open_id` for its receipts, in the background when it can;
    /// otherwise read them once here, on the tick.
    fn begin_open_read_receipts(&mut self, open_id: &str) -> bool {
        let Some(provider) = self.receipt_provider(open_id) else {
            return false;
        };
        if provider.begin_background_read_receipts(open_id) {
            self.open_read_receipts.pending = Some(open_id.to_owned());
            return false;
        }
        let loaded = provider.read_receipts(open_id);
        self.keep_read_receipts(open_id.to_owned(), loaded)
    }

    /// Keep loaded receipts; an error keeps the last known ones. `true` when they changed.
    fn keep_read_receipts(
        &mut self,
        id: String,
        loaded: Result<Vec<ReadReceipt>, ProviderError>,
    ) -> bool {
        let Ok(receipts) = loaded else {
            return false;
        };
        let known = &mut self.open_read_receipts.known;
        if known.get(&id) == Some(&receipts) {
            return false;
        }
        known.insert(id, receipts);
        true
    }

    fn receipt_provider(&self, target_id: &str) -> Option<&dyn ChatProvider> {
        let account_id = self.open_target_account_id(target_id).ok()?;
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == &account_id)
            .map(|provider| provider.as_ref())
    }
}
