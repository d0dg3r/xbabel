//! **PendingMessage**s: a send from the **Hub** shows at once and goes through the chat action
//! pair (ADR-0038). Sends to one **Conversation** start in the order written, one after another.

use super::*;
use crate::controller::voice_message::own_clip_url;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, MessagePart, SendAttempt,
    VoiceClip,
};

/// The start of a line id the **Hub** gave itself; no service knows such an id.
const LOCAL_LINE_PREFIX: &str = "local-";

/// Whether the line still carries the **Hub**'s own id: a **PendingMessage**, or a sent line
/// whose id the **Provider** has not named yet.
pub(crate) fn has_local_line_id(line_id: &str) -> bool {
    line_id.starts_with(LOCAL_LINE_PREFIX)
}

/// The mark a **PendingMessage** carries in the open **Conversation**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingMark {
    Sending,
    NotSent,
}

#[derive(Debug)]
struct PendingSend {
    local_id: String,
    account_id: AccountId,
    conversation_id: String,
    text: String,
    /// The message this send quotes; `None` for a plain send.
    reply_to: Option<QuotedMessage>,
    /// The recording of a voice message, which has no text.
    voice: Option<VoiceClip>,
    /// The started send. `None` while it waits for the send before it, or once it was refused.
    ticket: Option<ChatActionTicket>,
    /// The id of this message for the **Provider**, and whether it was tried before.
    attempt: SendAttempt,
    mark: PendingMark,
    /// The **Provider**'s live copy already took the place of this line.
    echoed: bool,
}

impl PendingSend {
    fn goes_to(&self, account_id: &AccountId, conversation_id: &str) -> bool {
        &self.account_id == account_id && self.conversation_id == conversation_id
    }
}

/// The message a reply quotes.
#[derive(Debug, Clone)]
struct QuotedMessage {
    message_id: String,
    preview: String,
}

/// Every **PendingMessage** of the run, in the order written, and the counter of local ids.
#[derive(Debug, Default)]
pub(crate) struct PendingSends {
    last_local: u64,
    sends: Vec<PendingSend>,
}

impl HubController {
    /// A local line id that never repeats in the run (audit A29).
    pub(super) fn next_local_line_id(&mut self) -> String {
        self.pending_sends.last_local += 1;
        format!("{LOCAL_LINE_PREFIX}{}", self.pending_sends.last_local)
    }

    /// The mark of the line `line_id`, while it is a **PendingMessage**.
    pub(crate) fn pending_mark(&self, line_id: &str) -> Option<PendingMark> {
        self.pending_sends
            .sends
            .iter()
            .find(|send| send.local_id == line_id && !send.echoed)
            .map(|send| send.mark)
    }
}

impl HubController {
    /// Start a send through the action pair and show it as a **PendingMessage**. A send the
    /// **Provider** does not start shows as not sent; nothing is sent on the caller.
    pub(super) fn start_pending_send(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
    ) {
        self.queue_send(account_id, target_id, text, None, None);
    }

    /// A reply to one message of the open **Conversation**: a send like any other, so it
    /// shows as a **PendingMessage** and keeps its text when the **Provider** refuses it.
    pub(super) fn send_open_reply(
        &mut self,
        target_id: &str,
        text: &str,
        quoted_message_id: &str,
        quoted_preview: &str,
    ) -> Result<(), ProviderError> {
        let account_id = self.open_target_account_id(target_id)?;
        if !matches!(
            self.session_use(&account_id),
            SessionUse::TeamsClient | SessionUse::InCall
        ) {
            return Err(ProviderError::new(
                self.settings_session_not_on_teams_client(),
            ));
        }
        if !self.has_chat_provider(&account_id) {
            return Err(ProviderError::new(self.settings_chat_provider_missing()));
        }
        self.check_accepted(&account_id, target_id)?;
        let quoted = QuotedMessage {
            message_id: quoted_message_id.to_string(),
            preview: quoted_preview.to_string(),
        };
        self.queue_send(&account_id, target_id, text, Some(quoted), None);
        self.chat_error = None;
        Ok(())
    }

    /// A voice message: a send like any other, so a refused one keeps its recording.
    pub(in crate::controller) fn queue_voice_message(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        clip: VoiceClip,
    ) {
        self.queue_send(account_id, target_id, "", None, Some(clip));
        self.remember_open_row_slot();
    }

    /// The recording of the **PendingMessage** `local_id`.
    pub(in crate::controller) fn pending_clip(&self, local_id: &str) -> Option<&VoiceClip> {
        let mut sends = self.pending_sends.sends.iter();
        sends.find(|send| send.local_id == local_id)?.voice.as_ref()
    }

    fn queue_send(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
        reply_to: Option<QuotedMessage>,
        voice: Option<VoiceClip>,
    ) {
        let local_id = self.next_local_line_id();
        match &voice {
            Some(clip) => {
                let mut line = ChatLine::plain(local_id.clone(), "").with_from_self(true);
                line.parts = vec![MessagePart::Voice {
                    url: own_clip_url(&local_id),
                    seconds: clip.seconds,
                }];
                self.push_local_line(account_id, target_id, line);
            }
            None => self.show_local_line(account_id, target_id, &local_id, text),
        }
        self.pending_sends.sends.push(PendingSend {
            local_id,
            account_id: account_id.clone(),
            conversation_id: target_id.to_string(),
            text: text.to_string(),
            reply_to,
            voice,
            ticket: None,
            attempt: SendAttempt::first(),
            mark: PendingMark::Sending,
            echoed: false,
        });
        self.start_next_send(account_id, target_id);
    }

    fn begin_send_action(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
        reply_to: Option<QuotedMessage>,
        voice: Option<VoiceClip>,
        attempt: &SendAttempt,
    ) -> Option<ChatActionTicket> {
        let conversation_id = target_id.to_string();
        let text = text.to_string();
        let action = match (reply_to, voice) {
            (_, Some(clip)) => ChatAction::SendVoice {
                conversation_id,
                clip,
            },
            (Some(quoted), None) => ChatAction::SendReply {
                conversation_id,
                text,
                quoted_message_id: quoted.message_id,
                quoted_preview: quoted.preview,
            },
            (None, None) => ChatAction::SendText {
                conversation_id,
                text,
            },
        };
        if self.is_held_back(account_id, &action) {
            return None;
        }
        self.chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)?
            .begin_send(action, attempt)
    }

    /// The user's line under `local_id` in the open **Conversation** and the live lines.
    pub(super) fn show_local_line(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        local_id: &str,
        text: &str,
    ) {
        let split = self.message_splitter(account_id)(text);
        let line = ChatLine {
            root_id: None,
            links: Vec::new(),
            id: local_id.to_string(),
            body: split.text.trim().to_string(),
            parts: split.code_blocks,
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: true,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        };
        self.push_local_line(account_id, target_id, line);
    }

    fn push_local_line(&mut self, account_id: &AccountId, target_id: &str, line: ChatLine) {
        if let Some(lines) = self.open_lines_on(account_id, target_id) {
            lines.push(line.clone());
        }
        upsert_chat_line(self.live_lines_mut(account_id, target_id), line);
    }

    /// Every tick: apply each finished send. `true` when a line of the **Hub** changed.
    pub fn poll_chat_actions(&mut self) -> bool {
        let mut finished = Vec::new();
        for provider in self
            .chat_providers
            .iter_mut()
            .chain(&mut self.retired_chat_providers)
        {
            let account_id = provider.account_id().clone();
            for action in provider.take_finished_chat_actions() {
                finished.push((account_id.clone(), action));
            }
        }
        let mut changed = false;
        for (account_id, action) in finished {
            changed |= self.apply_finished_send(&account_id, action);
        }
        if changed {
            self.remember_open_row_slot();
        }
        self.drop_finished_retired_providers();
        changed
    }

    /// Whether a started action of `account_id` has not finished yet.
    pub(super) fn has_unfinished_chat_actions(&self, account_id: &AccountId) -> bool {
        self.pending_sends
            .sends
            .iter()
            .any(|send| &send.account_id == account_id && send.ticket.is_some())
            || self.has_started_open_actions_of(account_id)
            || self.has_started_mark_reads_of(account_id)
    }

    fn drop_finished_retired_providers(&mut self) {
        let mut retired = std::mem::take(&mut self.retired_chat_providers);
        retired.retain(|provider| self.has_unfinished_chat_actions(provider.account_id()));
        self.retired_chat_providers = retired;
    }

    fn apply_finished_send(&mut self, account_id: &AccountId, action: FinishedChatAction) -> bool {
        let Some(at) =
            self.pending_sends.sends.iter().position(|send| {
                &send.account_id == account_id && send.ticket == Some(action.ticket)
            })
        else {
            // A mark read may change the unread count or, on Slack, set the chat notice;
            // another action may set the chat notice.
            return self.apply_finished_mark_read(account_id, &action)
                || self.apply_finished_open_action(account_id, &action);
        };
        let conversation_id = self.pending_sends.sends[at].conversation_id.clone();
        match action.result {
            Ok(ChatActionOutcome::Sent { message_id }) => {
                let send = self.pending_sends.sends.remove(at);
                self.confirm_local_line(account_id, &conversation_id, &send.local_id, &message_id);
                // The **Provider**'s copy of a reply carries the quote, that of a voice message
                // the address of its recording; load it.
                let load_copy = send.reply_to.is_some() || send.voice.is_some();
                if let Some(clip) = send.voice {
                    self.keep_sent_clip(&send.local_id, clip);
                }
                if load_copy {
                    self.await_provider_change(account_id, &conversation_id, message_id);
                }
                self.note_read_receipts_stale(account_id, &conversation_id);
            }
            Ok(_) => {
                let mut send = self.pending_sends.sends.remove(at);
                if let Some(clip) = send.voice.take() {
                    self.keep_sent_clip(&send.local_id, clip);
                }
                self.await_provider_copy(account_id, &conversation_id, send.local_id);
                self.note_read_receipts_stale(account_id, &conversation_id);
            }
            Err(_) => {
                let send = &mut self.pending_sends.sends[at];
                send.ticket = None;
                send.mark = PendingMark::NotSent;
            }
        }
        self.start_next_send(account_id, &conversation_id);
        true
    }

    /// The **Account** has no chat **Provider** any more: a send not started yet never will
    /// start by itself, so it shows as not sent. A started one waits for its answer.
    pub(in crate::controller) fn fail_waiting_sends(&mut self, account_id: &AccountId) {
        for send in &mut self.pending_sends.sends {
            if &send.account_id == account_id && send.ticket.is_none() {
                send.mark = PendingMark::NotSent;
            }
        }
    }

    /// Every **PendingMessage** of a removed **Account** goes with it.
    pub(super) fn purge_pending_sends(&mut self, account_id: &AccountId) {
        self.pending_sends
            .sends
            .retain(|send| &send.account_id != account_id);
    }

    /// Start the oldest waiting send of `account_id` to `conversation_id` once none of it runs.
    fn start_next_send(&mut self, account_id: &AccountId, conversation_id: &str) {
        loop {
            let sends = &self.pending_sends.sends;
            let Some(at) = sends.iter().position(|send| {
                send.goes_to(account_id, conversation_id)
                    && send.ticket.is_none()
                    && send.mark == PendingMark::Sending
            }) else {
                return;
            };
            let next = &sends[at];
            let text = next.text.clone();
            // Without a **Provider** nothing waits its turn: no send of the **Account** starts.
            if !self.has_chat_provider(account_id) {
                self.fail_waiting_sends(account_id);
                continue;
            }
            if sends_in_flight(&self.pending_sends.sends, account_id, conversation_id) {
                return;
            }
            let (reply_to, voice) = (next.reply_to.clone(), next.voice.clone());
            let attempt = next.attempt.clone();
            let ticket = self.begin_send_action(
                account_id,
                conversation_id,
                &text,
                reply_to,
                voice,
                &attempt,
            );
            let next = &mut self.pending_sends.sends[at];
            match ticket {
                Some(ticket) => {
                    next.ticket = Some(ticket);
                    // From here on the message may have arrived, whatever the answer says.
                    next.attempt = attempt.again();
                }
                None => next.mark = PendingMark::NotSent,
            }
        }
    }

    /// The line `local_id` now carries the server id. Where the live copy already holds that
    /// id, the local line goes, so the message shows once.
    fn confirm_local_line(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        local_id: &str,
        message_id: &str,
    ) {
        let live = self.live_lines_mut(account_id, conversation_id);
        confirm_line(live, local_id, message_id);
        if let Some(lines) = self.open_lines_on(account_id, conversation_id) {
            confirm_line(lines, local_id, message_id);
        }
    }
}

fn sends_in_flight(sends: &[PendingSend], account_id: &AccountId, conversation_id: &str) -> bool {
    sends
        .iter()
        .any(|send| send.goes_to(account_id, conversation_id) && send.ticket.is_some())
}

fn confirm_line(lines: &mut Vec<ChatLine>, local_id: &str, message_id: &str) {
    if lines.iter().any(|line| line.id == message_id) {
        lines.retain(|line| line.id != local_id);
    } else if let Some(line) = lines.iter_mut().find(|line| line.id == local_id) {
        line.id = message_id.to_string();
    }
}

impl HubController {
    /// A delivered line from the live connection. The user's own line with an id the **Hub**
    /// does not know takes the place of the oldest sending **PendingMessage** with the same
    /// words, so a sent message shows once. `true` when the line is new.
    pub(in crate::controller) fn deliver_chat_line(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        line: ChatLine,
    ) -> bool {
        let known = self
            .live_lines(account_id, conversation_id)
            .iter()
            .any(|existing| existing.id == line.id);
        let local_id = (!known && line.from_self)
            .then(|| self.take_local_line_for_copy(account_id, conversation_id, &line))
            .flatten();
        let live = self.live_lines_mut(account_id, conversation_id);
        match local_id {
            Some(local_id) => {
                replace_line(live, &local_id, line.clone());
                if let Some(open) = self.open_lines_on(account_id, conversation_id) {
                    replace_line(open, &local_id, line);
                }
                false
            }
            None => {
                let is_new = upsert_chat_line(live, line.clone());
                if let Some(open) = self.open_lines_on(account_id, conversation_id) {
                    upsert_chat_line(open, line);
                }
                is_new
            }
        }
    }

    fn take_local_line_for_copy(
        &mut self,
        account_id: &AccountId,
        conversation_id: &str,
        copy: &ChatLine,
    ) -> Option<String> {
        let lines = self
            .live_conversation_lines
            .get(&(account_id.clone(), conversation_id.to_string()))?;
        let same_body = |local_id: &str| {
            lines.iter().any(|line| {
                line.id == local_id
                    && holds_voice(line) == holds_voice(copy)
                    && same_words(&line.body, &copy.body)
            })
        };
        let send = self.pending_sends.sends.iter_mut().find(|send| {
            send.goes_to(account_id, conversation_id)
                && send.mark == PendingMark::Sending
                && !send.echoed
                && same_body(&send.local_id)
        })?;
        send.echoed = true;
        Some(send.local_id.clone())
    }
}

/// A voice message has no words, as a picture or a file has none.
fn holds_voice(line: &ChatLine) -> bool {
    let voice = |part: &MessagePart| matches!(part, MessagePart::Voice { .. });
    line.parts.iter().any(voice)
}

/// The same words in the same order: a **Provider** may give back other spaces and empty lines
/// than were typed.
fn same_words(one: &str, other: &str) -> bool {
    one.split_whitespace().eq(other.split_whitespace())
}

fn replace_line(lines: &mut Vec<ChatLine>, local_id: &str, line: ChatLine) {
    match lines.iter_mut().find(|existing| existing.id == local_id) {
        Some(existing) => *existing = line,
        None => {
            upsert_chat_line(lines, line);
        }
    }
}

impl HubController {
    /// Retry on a not-sent **PendingMessage**: it is marked sending again and goes out behind
    /// any send already queued for its **Conversation**. Any other line is left alone.
    pub fn retry_pending_message(&mut self, line_id: &str) {
        let Some(at) = self.not_sent_at(line_id) else {
            return;
        };
        let mut send = self.pending_sends.sends.remove(at);
        send.mark = PendingMark::Sending;
        let (account_id, conversation_id) = (send.account_id.clone(), send.conversation_id.clone());
        self.pending_sends.sends.push(send);
        self.move_line_to_end(&account_id, &conversation_id, line_id);
        self.start_next_send(&account_id, &conversation_id);
        self.remember_open_row_slot();
    }

    /// Discard on a not-sent **PendingMessage**: its line goes; the other lines stay.
    pub fn discard_pending_message(&mut self, line_id: &str) {
        let Some(at) = self.not_sent_at(line_id) else {
            return;
        };
        let send = self.pending_sends.sends.remove(at);
        self.live_lines_mut(&send.account_id, &send.conversation_id)
            .retain(|line| line.id != line_id);
        if let Some(lines) = self.open_lines_on(&send.account_id, &send.conversation_id) {
            lines.retain(|line| line.id != line_id);
        }
        self.remember_open_row_slot();
    }

    /// Whether the line `line_id` offers Retry and Discard: only a not-sent **PendingMessage**.
    pub fn pending_message_offers_retry(&self, line_id: &str) -> bool {
        self.not_sent_at(line_id).is_some()
    }

    #[cfg(test)]
    pub(in crate::controller) fn send_has_started(&self, line_id: &str) -> bool {
        self.pending_sends
            .sends
            .iter()
            .any(|send| send.local_id == line_id && send.ticket.is_some())
    }

    fn not_sent_at(&self, line_id: &str) -> Option<usize> {
        self.pending_sends
            .sends
            .iter()
            .position(|send| send.local_id == line_id && send.mark == PendingMark::NotSent)
    }

    fn move_line_to_end(&mut self, account_id: &AccountId, conversation_id: &str, line_id: &str) {
        let to_end = |lines: &mut Vec<ChatLine>| {
            if let Some(at) = lines.iter().position(|line| line.id == line_id) {
                let line = lines.remove(at);
                lines.push(line);
            }
        };
        to_end(self.live_lines_mut(account_id, conversation_id));
        if let Some(lines) = self.open_lines_on(account_id, conversation_id) {
            to_end(lines);
        }
    }
}
