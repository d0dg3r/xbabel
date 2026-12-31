//! A Teams Org 1:1 **Call** on **Hold** that waits while this **Account** is in a second one:
//! setting it aside, taking it back, and making one **Call** of the two.

use super::call_history::OpenCall;
use super::*;
use xbabel_core::{CallCommand, CallEvent, CallHoldState, Participant};

/// The **Call** kept aside.
#[derive(Debug)]
pub(super) struct HeldCall {
    account_id: AccountId,
    conversation_id: String,
    title: String,
    person: Option<Participant>,
    started_epoch_secs: Option<i64>,
    history: Option<OpenCall>,
    merging: bool,
    /// Teams refused the last merge.
    refused: bool,
}

/// The **Call** kept aside as the **Call Cockpit** draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldCallView {
    /// «Gehalten: Ada» / «On hold: Ada».
    pub title: String,
    /// «Anrufe zusammenlegen» / «Merge calls», while that is possible.
    pub merge_label: Option<&'static str>,
    /// What a merge is doing, or that it failed.
    pub status: Option<&'static str>,
}

impl HubController {
    /// The **Call** kept aside while another one is live.
    pub fn held_call_view(&self) -> Option<HeldCallView> {
        let held = self.held_call.as_ref()?;
        Some(HeldCallView {
            title: self.held_call_title(&held.title),
            merge_label: self
                .merge_command()
                .is_some()
                .then(|| self.held_call_merge_label()),
            status: if held.merging {
                Some(self.held_call_merging_line())
            } else {
                held.refused.then(|| self.held_call_merge_failed_line())
            },
        })
    }

    /// Whether `account_id` can place a **Call**: it has none, or one on **Hold** that can wait.
    pub(crate) fn account_may_place(&self, account_id: &AccountId) -> bool {
        self.can_keep_held_call(account_id)
            || (!self.account_call_busy(account_id)
                && self.session_use(account_id) == SessionUse::TeamsClient)
    }

    /// Whether the live **Call** of `account_id` is a 1:1 this **Account** put on **Hold**.
    fn can_keep_held_call(&self, account_id: &AccountId) -> bool {
        self.held_call.is_none()
            && self.active_call_account() == Some(account_id)
            && self.call_hold.as_ref() == Some(&(account_id.clone(), CallHoldState::Local))
            && self.provider_of_account(account_id) == ProviderKind::TeamsOrg
            && self.live_direct_conversation().is_some()
    }

    fn live_direct_conversation(&self) -> Option<&ConversationSummary> {
        self.call
            .active_call_conversation_id
            .as_deref()
            .and_then(|id| self.conversation_for(id))
            .filter(|chat| chat.kind == ConversationKind::Direct)
    }

    /// The other person of the live 1:1 **Call**.
    fn live_direct_person(&self) -> Option<Participant> {
        let chat = self.live_direct_conversation()?;
        let known = self.conversation_participants.get(&chat.id);
        match chat.direct_participant_id.clone() {
            Some(id) if !id.is_empty() => Some(Participant {
                id,
                display_name: chat.title.clone(),
                email: chat.direct_participant_email.clone(),
            }),
            _ => known.and_then(|people| people.first()).cloned(),
        }
    }

    /// Before a second **Call** of `account_id`: keep a held one aside, else hang the live one
    /// up. Returns whether a live **Call** was hung up.
    pub(crate) fn make_room_for_call(
        &mut self,
        account_id: &AccountId,
    ) -> Result<bool, ProviderError> {
        if self.keep_held_call(account_id)? || self.session_use(account_id) != SessionUse::InCall {
            return Ok(false);
        }
        self.call_provider_mut(account_id)?.hangup()?;
        self.finish_call_history(account_id);
        self.forget_live_call(account_id);
        Ok(true)
    }

    /// Set the live **Call** on **Hold** aside. Returns whether there was one.
    pub(crate) fn keep_held_call(&mut self, account_id: &AccountId) -> Result<bool, ProviderError> {
        if !self.can_keep_held_call(account_id) {
            return Ok(false);
        }
        let Some(chat) = self.live_direct_conversation() else {
            return Ok(false);
        };
        let (conversation_id, title) = (chat.id.clone(), chat.title.clone());
        let person = self.live_direct_person();
        self.call_provider_mut(account_id)?
            .dispatch_call_command(CallCommand::KeepHeldCall)?;
        self.held_call = Some(HeldCall {
            account_id: account_id.clone(),
            conversation_id,
            title,
            person,
            started_epoch_secs: self.call.call_started_epoch_secs,
            history: self.set_call_history_aside(account_id),
            merging: false,
            refused: false,
        });
        self.finish_call_transcript();
        self.forget_live_call(account_id);
        // The ring that brought the second **Call** stays on screen.
        let (banner, on_stage) = (self.call.call_banner.take(), self.call.incoming_on_stage);
        self.call.end(account_id);
        self.call.call_banner = banner;
        self.call.incoming_on_stage = on_stage;
        Ok(true)
    }

    /// The live **Call** of `account_id` is over: the one kept aside is live again, on **Hold**.
    pub(crate) fn take_back_held_call(&mut self, account_id: &AccountId) {
        let Some(held) = self
            .held_call
            .take_if(|held| &held.account_id == account_id)
        else {
            return;
        };
        let taken = self.call_provider_mut(account_id).and_then(|provider| {
            provider.dispatch_call_command(CallCommand::TakeBackHeldCall)?;
            Ok(provider.drain_call_events())
        });
        if let Some(history) = held.history {
            self.reopen_call_history(history);
        }
        let events = match taken {
            Ok(events) => events,
            Err(err) => {
                self.finish_call_history(account_id);
                self.chat_error = Some(err.message);
                return;
            }
        };
        self.call.active_call_conversation_id = Some(held.conversation_id);
        self.call.call_started_epoch_secs = held.started_epoch_secs;
        self.call_hold = Some((account_id.clone(), CallHoldState::Local));
        self.apply_reported_call(account_id.clone(), Some(CallState::Connected));
        for event in events {
            self.apply_call_event(account_id.clone(), event);
        }
    }

    /// What merges the two **Call**s. Two 1:1 **Call**s become a group with a new chat; a live
    /// group takes the person in. A meeting takes nobody in this way.
    fn merge_command(&self) -> Option<CallCommand> {
        let held = self.held_call.as_ref().filter(|held| !held.merging)?;
        let connected = self.call_banner().is_some_and(|banner| {
            banner.account_id == held.account_id && banner.state == CallState::Connected
        });
        let live_id = self.call.active_call_conversation_id.as_deref()?;
        let live = match self.conversation_for(live_id)?.kind {
            ConversationKind::Direct => Some(self.live_direct_person()?),
            ConversationKind::Group => None,
            _ => return None,
        };
        connected.then_some(CallCommand::MergeHeldCall {
            held: held.person.clone()?,
            live,
        })
    }

    /// Take the person of the **Call** kept aside into the live one.
    pub fn merge_held_call(&mut self) -> Result<(), ProviderError> {
        let (Some(command), Some(held)) = (self.merge_command(), self.held_call.as_mut()) else {
            return Ok(());
        };
        held.refused = false;
        held.merging = true;
        let account_id = held.account_id.clone();
        let sent = self.call_provider_mut(&account_id).and_then(|provider| {
            provider.dispatch_call_command(command)?;
            Ok(provider.drain_call_events())
        });
        match sent {
            Ok(events) => {
                for event in events {
                    self.apply_call_event(account_id.clone(), event);
                }
                Ok(())
            }
            Err(err) => {
                self.note_held_call(&account_id, &CallEvent::MergeFailed);
                Err(err)
            }
        }
    }

    /// Keep what the **Provider** says about the **Call** kept aside.
    pub(crate) fn note_held_call(&mut self, account_id: &AccountId, event: &CallEvent) {
        let of_account = |held: &mut HeldCall| &held.account_id == account_id;
        match event {
            CallEvent::MergeFailed => {
                if let Some(held) = self.held_call.as_mut().filter(|held| held.merging) {
                    held.merging = false;
                    held.refused = true;
                }
            }
            CallEvent::HeldCallMerged { conversation_id } => {
                if let Some(id) = conversation_id {
                    self.call.active_call_conversation_id = Some(id.clone());
                }
                let merged = self.held_call.take_if(of_account);
                self.store_held_call_history(merged);
            }
            CallEvent::HeldCallEnded => {
                let ended = self.held_call.take_if(of_account);
                self.store_held_call_history(ended);
            }
            _ => {}
        }
    }

    fn store_held_call_history(&mut self, held: Option<HeldCall>) {
        if let Some(history) = held.and_then(|held| held.history) {
            self.store_finished_call(history);
        }
    }

    /// Forget everything the **Hub** kept about the live **Call** outside of `Call`.
    pub(crate) fn forget_live_call(&mut self, account_id: &AccountId) {
        self.call_participant_marks
            .take_if(|(marked, _)| marked == account_id);
        self.forget_call_lobby(account_id);
        self.forget_call_hold(account_id);
        self.forget_call_volume(account_id);
        self.forget_call_timer(account_id);
        self.forget_call_alone(account_id);
        self.forget_turned_off_for_me(account_id);
        self.forget_call_notice(account_id);
        self.forget_presented_content(account_id);
        self.forget_recording_consent(account_id);
        self.forget_recording_running(account_id);
        self.forget_call_reactions(account_id);
    }
}

#[cfg(test)]
#[path = "held_call_tests.rs"]
mod tests;
