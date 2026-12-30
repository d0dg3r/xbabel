//! Read receipts of the open **Conversation** or **Channel**, kept per **Account** and id in **Hub** state and
//! loaded off the UI side on the tick. Render (`open_read_receipts`) only reads what this module
//! stored (call-frame-budget 08).

use super::*;
use xbabel_core::ReadReceipt;

/// The last known read receipts per **Conversation** or **Channel**, and the load in flight.
#[derive(Debug, Default)]
pub(crate) struct OpenReadReceipts {
    known: HashMap<(AccountId, String), Vec<ReadReceipt>>,
    /// The open row whose receipts were last asked for. Another open row starts a new load.
    requested: Option<(AccountId, String)>,
    /// The row whose background load has started and was not taken yet.
    pending: Option<(AccountId, String)>,
    /// A message was sent or arrived in the requested row: load its receipts again.
    reload: bool,
}

impl HubController {
    /// The last known read receipts of `target_id`; none while the first load is pending.
    pub fn open_read_receipts(&self, target_id: &str) -> Vec<ReadReceipt> {
        self.open_target_account_id(target_id)
            .ok()
            .and_then(|account_id| {
                let row = (account_id, target_id.to_string());
                self.open_read_receipts.known.get(&row).cloned()
            })
            .unwrap_or_default()
    }

    /// Every tick: take a finished receipt load, and start one when another **Conversation** or
    /// **Channel** is open than was asked for. `true` when the open receipts changed.
    pub fn poll_open_read_receipts(&mut self) -> bool {
        let open = self.open_thread.as_ref().and_then(|thread| {
            let account_id = self.open_target_account_id(&thread.conversation_id).ok()?;
            Some((account_id, thread.conversation_id.clone()))
        });
        let Some(open) = open else {
            self.open_read_receipts.requested = None;
            return false;
        };
        let changed = self.take_open_read_receipts(&open);
        let state = &mut self.open_read_receipts;
        if state.pending.is_none() && (state.reload || state.requested.as_ref() != Some(&open)) {
            state.requested = Some(open.clone());
            state.reload = false;
            return self.begin_open_read_receipts(&open) || changed;
        }
        changed
    }

    /// A message was sent or arrived in `target_id`: when it is open, the next tick loads its
    /// receipts again.
    pub(crate) fn note_read_receipts_stale(&mut self, account_id: &AccountId, target_id: &str) {
        let state = &mut self.open_read_receipts;
        if state
            .requested
            .as_ref()
            .is_some_and(|(account, id)| account == account_id && id == target_id)
        {
            state.reload = true;
        }
    }

    /// Take the finished background load and keep it under its row. `true` when that is `open`.
    fn take_open_read_receipts(&mut self, open: &(AccountId, String)) -> bool {
        let Some(pending) = self.open_read_receipts.pending.clone() else {
            return false;
        };
        let Some(provider) = self.receipt_provider(&pending.0) else {
            self.open_read_receipts.pending = None;
            return false;
        };
        let Some((loaded_id, loaded)) = provider.take_background_read_receipts() else {
            return false;
        };
        self.open_read_receipts.pending = None;
        let row = (pending.0, loaded_id);
        let is_open = &row == open;
        self.keep_read_receipts(row, loaded) && is_open
    }

    /// Ask the **ChatProvider** of `open` for its receipts, in the background when it can;
    /// otherwise read them once here, on the tick.
    fn begin_open_read_receipts(&mut self, open: &(AccountId, String)) -> bool {
        let Some(provider) = self.receipt_provider(&open.0) else {
            return false;
        };
        if provider.begin_background_read_receipts(&open.1) {
            self.open_read_receipts.pending = Some(open.clone());
            return false;
        }
        let loaded = provider.read_receipts(&open.1);
        self.keep_read_receipts(open.clone(), loaded)
    }

    /// Keep loaded receipts; an error keeps the last known ones. `true` when they changed.
    fn keep_read_receipts(
        &mut self,
        row: (AccountId, String),
        loaded: Result<Vec<ReadReceipt>, ProviderError>,
    ) -> bool {
        let Ok(receipts) = loaded else {
            return false;
        };
        let known = &mut self.open_read_receipts.known;
        if known.get(&row) == Some(&receipts) {
            return false;
        }
        known.insert(row, receipts);
        true
    }

    /// The receipts of a removed **Account** go with it.
    pub(super) fn purge_read_receipts(&mut self, account_id: &AccountId) {
        let state = &mut self.open_read_receipts;
        state.known.retain(|(account, _), _| account != account_id);
        state
            .requested
            .take_if(|(account, _)| account == account_id);
        state.pending.take_if(|(account, _)| account == account_id);
    }

    fn receipt_provider(&self, account_id: &AccountId) -> Option<&dyn ChatProvider> {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .map(|provider| provider.as_ref())
    }
}
