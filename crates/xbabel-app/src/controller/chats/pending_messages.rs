//! **PendingMessage**s: a send from the **Hub** shows at once and goes through the chat action
//! pair (ADR-0038). Sends to one **Conversation** start in the order written, one after another.

use super::*;
use xbabel_core::{ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction};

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
    /// The started send. `None` while it waits for the send before it, or once it was refused.
    ticket: Option<ChatActionTicket>,
    mark: PendingMark,
    /// The **Provider**'s live copy already took the place of this line.
    echoed: bool,
}

/// Every **PendingMessage** of the run, in the order written, and the counter of local ids.
#[derive(Debug, Default)]
pub(crate) struct PendingSends {
    last_local: u64,
    sends: Vec<PendingSend>,
    /// Lines a **Provider** without the action pair sent on the caller: `(conversation, local
    /// id)`. Their live copy still takes their place until ticket 10 retires that send.
    blocking_sent: Vec<(String, String)>,
}

impl HubController {
    /// A local line id that never repeats in the run (audit A29).
    pub(super) fn next_local_line_id(&mut self) -> String {
        self.pending_sends.last_local += 1;
        format!("local-{}", self.pending_sends.last_local)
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
    /// Start a send through the action pair and show it as a **PendingMessage**.
    /// `false` when the **Provider** has no action pair: the caller sends on its own side.
    pub(super) fn start_pending_send(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
    ) -> bool {
        let waits = self
            .pending_sends
            .sends
            .iter()
            .any(|send| send.conversation_id == target_id && send.mark == PendingMark::Sending);
        let ticket = if waits {
            None
        } else {
            let Some(ticket) = self.begin_send_action(account_id, target_id, text) else {
                return false;
            };
            Some(ticket)
        };
        let local_id = self.next_local_line_id();
        self.show_local_line(target_id, &local_id, text);
        self.pending_sends.sends.push(PendingSend {
            local_id,
            account_id: account_id.clone(),
            conversation_id: target_id.to_string(),
            text: text.to_string(),
            ticket,
            mark: PendingMark::Sending,
            echoed: false,
        });
        true
    }

    fn begin_send_action(
        &mut self,
        account_id: &AccountId,
        target_id: &str,
        text: &str,
    ) -> Option<ChatActionTicket> {
        self.chat_providers
            .iter_mut()
            .find(|provider| provider.account_id() == account_id)?
            .begin_chat_action(ChatAction::SendText {
                conversation_id: target_id.to_string(),
                text: text.to_string(),
            })
    }

    /// The user's line under `local_id` in the open **Conversation** and the live lines.
    pub(super) fn show_local_line(&mut self, target_id: &str, local_id: &str, text: &str) {
        let split = xbabel_core::split_message_code_blocks(text);
        let line = ChatLine {
            id: local_id.to_string(),
            body: split.text.trim().to_string(),
            parts: split.code_blocks,
            edited: false,
            deleted: false,
            from_self: true,
            sender_id: None,
            sender_name: None,
        };
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == target_id
        {
            thread.lines.push(line.clone());
        }
        upsert_chat_line(
            self.live_conversation_lines
                .entry(target_id.to_string())
                .or_default(),
            line,
        );
    }

    /// Every tick: apply each finished send. `true` when a line of the **Hub** changed.
    pub fn poll_chat_actions(&mut self) -> bool {
        let mut finished = Vec::new();
        for provider in &mut self.chat_providers {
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
        changed
    }

    fn apply_finished_send(&mut self, account_id: &AccountId, action: FinishedChatAction) -> bool {
        let Some(at) =
            self.pending_sends.sends.iter().position(|send| {
                &send.account_id == account_id && send.ticket == Some(action.ticket)
            })
        else {
            // A mark read shows nothing; another action may set the chat notice.
            return !self.apply_finished_mark_read(account_id, &action)
                && self.apply_finished_open_action(account_id, &action);
        };
        let conversation_id = self.pending_sends.sends[at].conversation_id.clone();
        match action.result {
            Ok(ChatActionOutcome::Sent { message_id }) => {
                let send = self.pending_sends.sends.remove(at);
                self.confirm_local_line(&conversation_id, &send.local_id, &message_id);
                self.note_read_receipts_stale(&conversation_id);
            }
            Ok(_) => {
                self.pending_sends.sends.remove(at);
                self.note_read_receipts_stale(&conversation_id);
            }
            Err(_) => {
                let send = &mut self.pending_sends.sends[at];
                send.ticket = None;
                send.mark = PendingMark::NotSent;
            }
        }
        self.start_next_send(&conversation_id);
        true
    }

    /// Start the oldest waiting send of `conversation_id` once none of it runs.
    fn start_next_send(&mut self, conversation_id: &str) {
        loop {
            let sends = &self.pending_sends.sends;
            let of_conversation = |send: &&PendingSend| send.conversation_id == conversation_id;
            if sends
                .iter()
                .filter(of_conversation)
                .any(|send| send.ticket.is_some())
            {
                return;
            }
            let Some(at) = sends.iter().position(|send| {
                send.conversation_id == conversation_id && send.mark == PendingMark::Sending
            }) else {
                return;
            };
            let next = &sends[at];
            let (account_id, text) = (next.account_id.clone(), next.text.clone());
            let ticket = self.begin_send_action(&account_id, conversation_id, &text);
            let next = &mut self.pending_sends.sends[at];
            match ticket {
                Some(ticket) => next.ticket = Some(ticket),
                None => next.mark = PendingMark::NotSent,
            }
        }
    }

    /// The line `local_id` now carries the server id. Where the live copy already holds that
    /// id, the local line goes, so the message shows once.
    fn confirm_local_line(&mut self, conversation_id: &str, local_id: &str, message_id: &str) {
        let live = self
            .live_conversation_lines
            .entry(conversation_id.to_string())
            .or_default();
        confirm_line(live, local_id, message_id);
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == conversation_id
        {
            confirm_line(&mut thread.lines, local_id, message_id);
        }
    }
}

fn confirm_line(lines: &mut Vec<ChatLine>, local_id: &str, message_id: &str) {
    if lines.iter().any(|line| line.id == message_id) {
        lines.retain(|line| line.id != local_id);
    } else if let Some(line) = lines.iter_mut().find(|line| line.id == local_id) {
        line.id = message_id.to_string();
    }
}

impl HubController {
    /// A line a **Provider** sent on the caller, kept for its live copy.
    pub(super) fn note_blocking_sent_line(&mut self, conversation_id: &str, local_id: &str) {
        self.pending_sends
            .blocking_sent
            .push((conversation_id.to_string(), local_id.to_string()));
    }

    /// A delivered line from the live connection. The user's own line with an id the **Hub**
    /// does not know takes the place of the oldest sending **PendingMessage** with the same
    /// body, so a sent message shows once. `true` when the line is new.
    pub(super) fn deliver_chat_line(&mut self, conversation_id: &str, line: ChatLine) -> bool {
        let known = self
            .live_conversation_lines
            .get(conversation_id)
            .is_some_and(|lines| lines.iter().any(|existing| existing.id == line.id));
        let local_id = (!known && line.from_self)
            .then(|| self.take_local_line_for_copy(conversation_id, &line.body))
            .flatten();
        let live = self
            .live_conversation_lines
            .entry(conversation_id.to_string())
            .or_default();
        let thread = self
            .open_thread
            .as_mut()
            .filter(|thread| thread.conversation_id == conversation_id);
        match local_id {
            Some(local_id) => {
                replace_line(live, &local_id, line.clone());
                if let Some(thread) = thread {
                    replace_line(&mut thread.lines, &local_id, line);
                }
                false
            }
            None => {
                let is_new = upsert_chat_line(live, line.clone());
                if let Some(thread) = thread {
                    upsert_chat_line(&mut thread.lines, line);
                }
                is_new
            }
        }
    }

    fn take_local_line_for_copy(&mut self, conversation_id: &str, body: &str) -> Option<String> {
        let lines = self.live_conversation_lines.get(conversation_id)?;
        let same_body = |local_id: &str| {
            lines
                .iter()
                .any(|line| line.id == local_id && line.body == body)
        };
        let sends = &mut self.pending_sends;
        if let Some(send) = sends.sends.iter_mut().find(|send| {
            send.conversation_id == conversation_id
                && send.mark == PendingMark::Sending
                && !send.echoed
                && same_body(&send.local_id)
        }) {
            send.echoed = true;
            return Some(send.local_id.clone());
        }
        let at = sends
            .blocking_sent
            .iter()
            .position(|(conversation, local_id)| {
                conversation == conversation_id && same_body(local_id)
            })?;
        Some(sends.blocking_sent.remove(at).1)
    }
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
        let conversation_id = send.conversation_id.clone();
        self.pending_sends.sends.push(send);
        self.move_line_to_end(&conversation_id, line_id);
        self.start_next_send(&conversation_id);
        self.remember_open_row_slot();
    }

    /// Discard on a not-sent **PendingMessage**: its line goes; the other lines stay.
    pub fn discard_pending_message(&mut self, line_id: &str) {
        let Some(at) = self.not_sent_at(line_id) else {
            return;
        };
        let send = self.pending_sends.sends.remove(at);
        if let Some(lines) = self.live_conversation_lines.get_mut(&send.conversation_id) {
            lines.retain(|line| line.id != line_id);
        }
        if let Some(thread) = self.open_thread.as_mut()
            && thread.conversation_id == send.conversation_id
        {
            thread.lines.retain(|line| line.id != line_id);
        }
        self.remember_open_row_slot();
    }

    /// Whether the line `line_id` offers Retry and Discard: only a not-sent **PendingMessage**.
    pub fn pending_message_offers_retry(&self, line_id: &str) -> bool {
        self.not_sent_at(line_id).is_some()
    }

    fn not_sent_at(&self, line_id: &str) -> Option<usize> {
        self.pending_sends
            .sends
            .iter()
            .position(|send| send.local_id == line_id && send.mark == PendingMark::NotSent)
    }

    fn move_line_to_end(&mut self, conversation_id: &str, line_id: &str) {
        let thread = self
            .open_thread
            .as_mut()
            .filter(|thread| thread.conversation_id == conversation_id)
            .map(|thread| &mut thread.lines);
        let live = self.live_conversation_lines.get_mut(conversation_id);
        for lines in thread.into_iter().chain(live) {
            if let Some(at) = lines.iter().position(|line| line.id == line_id) {
                let line = lines.remove(at);
                lines.push(line);
            }
        }
    }
}
