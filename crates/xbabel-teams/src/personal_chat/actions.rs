//! The chat action pair (ADR-0038) of the Teams Personal **Provider**: each action runs on a
//! worker thread against the tokio runtime the **Provider** holds and lands in a slot shared
//! across clones; the caller never waits for teams.live.com.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, ChatProvider, FinishedChatAction,
    ProviderError, ResultWaker,
};

use super::TeamsPersonalLibraryChat;

/// Finished chat actions of one Personal **Provider**, shared with its worker threads.
#[derive(Debug, Default)]
pub(super) struct PersonalFinishedActions {
    last_ticket: AtomicU64,
    finished: Mutex<Vec<FinishedChatAction>>,
    waker: Mutex<ResultWaker>,
}

impl PersonalFinishedActions {
    fn next_ticket(&self) -> ChatActionTicket {
        ChatActionTicket(self.last_ticket.fetch_add(1, Ordering::AcqRel) + 1)
    }

    /// Puts `finished` in the slot, then wakes the **Hub** to take it.
    fn push(&self, finished: FinishedChatAction) {
        self.finished
            .lock()
            .expect("Personal-Aktionen")
            .push(finished);
        self.waker().wake();
    }

    pub(super) fn set_waker(&self, waker: ResultWaker) {
        *self.waker.lock().expect("Personal-Aktionen") = waker;
    }

    /// The waker the **Hub** handed this **Provider**, for its other background loads.
    pub(super) fn waker(&self) -> ResultWaker {
        self.waker.lock().expect("Personal-Aktionen").clone()
    }

    pub(super) fn take(&self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut *self.finished.lock().expect("Personal-Aktionen"))
    }
}

impl TeamsPersonalLibraryChat {
    /// Start `action` in the background. Send and mark read need the live page: without it
    /// they answer `None` and the Hub runs them as today. Every action Personal does not
    /// support finishes at once with the error its blocking method answers.
    pub(super) fn begin_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        match action {
            ChatAction::SendText {
                conversation_id,
                text,
            } => {
                let live = self.live_page_fetch.as_ref()?;
                let (runtime, transport) = (live.runtime.clone(), Arc::clone(&live.transport));
                let display_name = self.display_name.clone();
                Some(self.spawn_action(move || {
                    transport
                        .send_text(&runtime, &conversation_id, &text, &display_name)
                        .map(|message_id| ChatActionOutcome::Sent { message_id })
                }))
            }
            ChatAction::MarkRead { conversation_id } => {
                let live = self.live_page_fetch.as_ref()?;
                let (runtime, transport) = (live.runtime.clone(), Arc::clone(&live.transport));
                let last_arrival_ms = self.last_arrival_of(&conversation_id);
                Some(self.spawn_action(move || {
                    transport
                        .mark_read(&runtime, &conversation_id, last_arrival_ms)
                        .map(|()| ChatActionOutcome::Done)
                }))
            }
            unsupported => {
                let result = self.answer_unsupported(unsupported);
                let ticket = self.finished_actions.next_ticket();
                self.finished_actions
                    .push(FinishedChatAction { ticket, result });
                Some(ticket)
            }
        }
    }

    /// The answer of the blocking method Personal has for `action`; none reaches the network.
    fn answer_unsupported(
        &mut self,
        action: ChatAction,
    ) -> Result<ChatActionOutcome, ProviderError> {
        let done = |result: Result<(), ProviderError>| result.map(|()| ChatActionOutcome::Done);
        match action {
            ChatAction::SendText { .. } | ChatAction::MarkRead { .. } => {
                unreachable!("Personal starts send and mark read in the background")
            }
            ChatAction::SendReply {
                conversation_id,
                text,
                quoted_message_id,
                quoted_preview,
            } => {
                done(self.send_reply(&conversation_id, &text, &quoted_message_id, &quoted_preview))
            }
            ChatAction::SendMention {
                conversation_id,
                text,
                mention_mri,
                mention_name,
            } => done(self.send_mention(&conversation_id, &text, &mention_mri, &mention_name)),
            ChatAction::EditMessage {
                conversation_id,
                message_id,
                text,
            } => done(self.edit_message(&conversation_id, &message_id, &text)),
            ChatAction::DeleteMessage {
                conversation_id,
                message_id,
            } => done(self.soft_delete_message(&conversation_id, &message_id)),
            ChatAction::UndoDeleteMessage {
                conversation_id,
                message_id,
            } => done(self.undo_delete_message(&conversation_id, &message_id)),
            ChatAction::AddReaction {
                conversation_id,
                message_id,
                reaction,
            } => done(self.add_reaction(&conversation_id, &message_id, &reaction)),
            ChatAction::RemoveReaction {
                conversation_id,
                message_id,
                reaction,
            } => done(self.remove_reaction(&conversation_id, &message_id, &reaction)),
            ChatAction::SendGif {
                conversation_id,
                gif_url,
                title,
            } => done(self.send_gif(&conversation_id, &gif_url, &title)),
            ChatAction::InvokeCardAction {
                conversation_id,
                message_id,
                action_name,
                action_value_json,
            } => done(self.invoke_card_action(
                &conversation_id,
                &message_id,
                &action_name,
                &action_value_json,
            )),
            ChatAction::CreateScheduledMessage {
                conversation_or_channel_id,
                text,
                send_at_epoch_secs,
            } => self
                .create_scheduled_message(&conversation_or_channel_id, &text, send_at_epoch_secs)
                .map(ChatActionOutcome::Scheduled),
            ChatAction::CancelScheduledMessage {
                scheduled_message_id,
            } => done(self.cancel_scheduled_message(&scheduled_message_id)),
        }
    }

    /// Run `call` on a worker thread; its result lands in the finished slot under a new ticket.
    fn spawn_action<Call>(&self, call: Call) -> ChatActionTicket
    where
        Call: FnOnce() -> Result<ChatActionOutcome, ProviderError> + Send + 'static,
    {
        let ticket = self.finished_actions.next_ticket();
        let finished = Arc::clone(&self.finished_actions);
        std::thread::spawn(move || {
            let result = call();
            finished.push(FinishedChatAction { ticket, result });
        });
        ticket
    }
}
