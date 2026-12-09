//! Reactions other **Participant**s send during a **Call**, shown next to the sender for a short
//! time. The **Hub** only shows them; it has no way to send one.

use super::*;
use xbabel_core::CallReaction;

/// How long a reaction stays next to its sender.
const SHOWN_SECS: i64 = 4;

/// One reaction on show, from the **Account** whose **Call** reported it.
#[derive(Debug, Clone)]
struct ShownReaction {
    account_id: AccountId,
    participant_id: String,
    reaction: CallReaction,
    /// The first clock tick that saw it; `None` until then.
    since: Option<i64>,
}

/// The reactions on show, at most one per **Participant**.
#[derive(Debug, Clone, Default)]
pub(crate) struct ShownReactions(Vec<ShownReaction>);

impl HubController {
    /// A **Participant** sent reactions: the last one replaces what that **Participant** showed.
    pub(crate) fn on_call_reactions(
        &mut self,
        account_id: AccountId,
        participant_id: String,
        reactions: &[CallReaction],
    ) {
        let Some(&reaction) = reactions.last() else {
            return;
        };
        let shown = &mut self.call_reactions.0;
        shown.retain(|s| !(s.account_id == account_id && s.participant_id == participant_id));
        shown.push(ShownReaction {
            account_id,
            participant_id,
            reaction,
            since: None,
        });
    }

    /// The **Call** of this **Account** ended: its reactions go, another **Account**'s stay.
    pub(crate) fn forget_call_reactions(&mut self, account_id: &AccountId) {
        self.call_reactions
            .0
            .retain(|s| &s.account_id != account_id);
    }

    /// The shell's clock tick: reactions shown for a few seconds clear. `true` when one cleared.
    pub fn expire_call_reactions(&mut self, now_epoch_secs: i64) -> bool {
        let shown = &mut self.call_reactions.0;
        let before = shown.len();
        shown.retain_mut(|s| now_epoch_secs - *s.since.get_or_insert(now_epoch_secs) < SHOWN_SECS);
        shown.len() != before
    }

    /// The reaction on show next to this **Participant** of the live **Call**.
    pub(crate) fn shown_call_reaction(&self, participant_id: &str) -> Option<CallReaction> {
        let account_id = self.active_call_account()?;
        self.call_reactions
            .0
            .iter()
            .find(|s| &s.account_id == account_id && s.participant_id == participant_id)
            .map(|s| s.reaction)
    }
}
