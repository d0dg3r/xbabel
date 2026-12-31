//! The chat action pair (ADR-0038) of the Teams Personal **Provider**: each action runs on a
//! worker thread against the tokio runtime the **Provider** holds and lands in a slot shared
//! across clones; the caller never waits for teams.live.com.

use std::sync::{Arc, Mutex};

use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, ChatProvider, FinishedChatAction,
    ProviderError, ResultWaker, SendAttempt, catch_action_panic,
};

use super::{PersonalMessageChange, TeamsPersonalLibraryChat};

/// Finished chat actions of one Personal **Provider**, shared with its worker threads.
#[derive(Debug, Default)]
pub(super) struct PersonalFinishedActions {
    finished: Mutex<Vec<FinishedChatAction>>,
    waker: Mutex<ResultWaker>,
}

impl PersonalFinishedActions {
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
    /// Start `action` in the background. Send, mark read and the changes of a message need the
    /// live page: without it they answer `None`, and the Hub shows the send as not sent and skips the mark read; it
    /// never falls back to a blocking call. Every action Personal does not support finishes at
    /// once with the error its blocking method answers; none of them reaches the network.
    pub(super) fn begin_action(
        &mut self,
        action: ChatAction,
        attempt: &SendAttempt,
    ) -> Option<ChatActionTicket> {
        let attempt = attempt.clone();
        let done = |result: Result<(), ProviderError>| result.map(|()| ChatActionOutcome::Done);
        let result = match action {
            ChatAction::AnswerChatRequest { .. } => {
                Err(ProviderError::unsupported("answer_chat_request"))
            }
            ChatAction::ChangeReminder { .. } => Err(ProviderError::unsupported("change_reminder")),
            ChatAction::LoadOlderMessages { conversation_id } => self
                .older_messages(&conversation_id)
                .map(ChatActionOutcome::Older),
            ChatAction::SendText {
                conversation_id,
                text,
            } => {
                let live = self.live_page_fetch.as_ref()?;
                let (runtime, transport) = (live.runtime.clone(), Arc::clone(&live.transport));
                let display_name = self.display_name.clone();
                return Some(self.spawn_action(move || {
                    transport
                        .send_text(&runtime, &conversation_id, &text, &display_name, attempt)
                        .map(|message_id| ChatActionOutcome::Sent { message_id })
                }));
            }
            ChatAction::SendVoice {
                conversation_id,
                clip,
            } => {
                let live = self.live_page_fetch.as_ref()?;
                let (runtime, transport) = (live.runtime.clone(), Arc::clone(&live.transport));
                let display_name = self.display_name.clone();
                return Some(self.spawn_action(move || {
                    let url = transport.upload_voice(&runtime, &conversation_id, &clip.bytes)?;
                    transport
                        .post_voice(
                            &runtime,
                            &conversation_id,
                            &url,
                            clip.seconds,
                            &display_name,
                            attempt,
                        )
                        .map(|message_id| ChatActionOutcome::Sent { message_id })
                }));
            }
            ChatAction::MarkRead { conversation_id } => {
                let live = self.live_page_fetch.as_ref()?;
                let (runtime, transport) = (live.runtime.clone(), Arc::clone(&live.transport));
                let last_arrival_ms = self.last_arrival_of(&conversation_id);
                return Some(self.spawn_action(move || {
                    transport
                        .mark_read(&runtime, &conversation_id, last_arrival_ms)
                        .map(|()| ChatActionOutcome::Done)
                }));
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
            } => {
                let change = PersonalMessageChange::Edit(text);
                return self.start_change(conversation_id, message_id, change);
            }
            ChatAction::DeleteMessage {
                conversation_id,
                message_id,
            } => {
                let change = PersonalMessageChange::Delete;
                return self.start_change(conversation_id, message_id, change);
            }
            ChatAction::UndoDeleteMessage {
                conversation_id,
                message_id,
            } => {
                let change = PersonalMessageChange::UndoDelete;
                return self.start_change(conversation_id, message_id, change);
            }
            ChatAction::AddReaction {
                conversation_id,
                message_id,
                reaction,
            } => {
                let change = PersonalMessageChange::React(reaction);
                return self.start_change(conversation_id, message_id, change);
            }
            ChatAction::RemoveReaction {
                conversation_id,
                message_id,
                reaction,
            } => {
                let change = PersonalMessageChange::Unreact(reaction);
                return self.start_change(conversation_id, message_id, change);
            }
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
        };
        let ticket = ChatActionTicket::next();
        self.finished_actions
            .push(FinishedChatAction { ticket, result });
        Some(ticket)
    }

    fn start_change(
        &self,
        conversation_id: String,
        message_id: String,
        change: PersonalMessageChange,
    ) -> Option<ChatActionTicket> {
        let live = self.live_page_fetch.as_ref()?;
        let (runtime, transport) = (live.runtime.clone(), Arc::clone(&live.transport));
        Some(self.spawn_action(move || {
            transport
                .change_message(&runtime, &conversation_id, &message_id, change)
                .map(|()| ChatActionOutcome::Done)
        }))
    }

    /// Run `call` on a worker thread; its result lands in the finished slot under a new ticket.
    fn spawn_action<Call>(&self, call: Call) -> ChatActionTicket
    where
        Call: FnOnce() -> Result<ChatActionOutcome, ProviderError> + Send + 'static,
    {
        let ticket = ChatActionTicket::next();
        let finished = Arc::clone(&self.finished_actions);
        std::thread::spawn(move || {
            let result = catch_action_panic(call);
            finished.push(FinishedChatAction { ticket, result });
        });
        ticket
    }
}
