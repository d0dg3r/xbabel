//! The chat action pair of the Teams Org **Provider** (ADR-0038). Each [`ChatAction`] has one
//! path: a check on the caller, the chatsvc call, then the bookkeeping on this provider. The
//! blocking `ChatProvider` methods run that path on the caller; `begin_chat_action` runs the
//! chatsvc call on a worker thread (its futures are not `Send`, so `block_on`, as the history
//! load does) and `take_finished_chat_actions` settles what landed.

use super::*;
use crate::send_once::SendOnce;
use crate::voice_message::post_voice_message;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, FinishedChatAction, ResultWaker,
    catch_action_panic,
};

/// What chatsvc answered for one action: the posted message id, if the call was a post.
type ChatsvcAnswer = Result<Option<String>, ProviderError>;

/// The chatsvc call of one action, ready to run off the caller.
type OrgActionCall = Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = ChatsvcAnswer>>> + Send>;

fn org_call<Make, F>(make: Make) -> OrgActionCall
where
    Make: FnOnce() -> F + Send + 'static,
    F: Future<Output = ChatsvcAnswer> + 'static,
{
    Box::new(move || Box::pin(make()))
}

/// How far an action reached before its bookkeeping on this provider.
enum Reached {
    /// No chatsvc call: a snapshot provider or an action this provider keeps local.
    Locally,
    Chatsvc {
        message_id: Option<String>,
    },
}

/// One action in the slot: settled on the caller, or answered by chatsvc and not yet settled.
#[derive(Debug)]
enum Landed {
    Settled(FinishedChatAction),
    Answered {
        ticket: ChatActionTicket,
        action: ChatAction,
        answer: ChatsvcAnswer,
    },
}

/// The finished-actions slot the worker threads write and the **Hub** drains.
#[derive(Debug, Default)]
pub(super) struct OrgBackgroundActions {
    landed: Mutex<Vec<Landed>>,
    waker: Mutex<ResultWaker>,
}

impl OrgBackgroundActions {
    /// Puts `landed` in the slot, then wakes the **Hub** to take it.
    fn land(&self, landed: Landed) {
        self.landed.lock().expect("Org-Actions").push(landed);
        self.waker().wake();
    }

    pub(super) fn set_waker(&self, waker: ResultWaker) {
        *self.waker.lock().expect("Org-Actions") = waker;
    }

    /// The waker the **Hub** handed this **Provider**, for its other background loads.
    pub(super) fn waker(&self) -> ResultWaker {
        self.waker.lock().expect("Org-Actions").clone()
    }
}

impl TeamsOrgLibraryChat {
    /// Start `action`; its chatsvc call runs on a worker thread, never on the caller.
    pub(super) fn begin_action(
        &mut self,
        action: ChatAction,
        attempt: &SendAttempt,
    ) -> ChatActionTicket {
        let background = Arc::clone(&self.background_actions);
        let ticket = ChatActionTicket::next();
        if let Err(err) = self.check_action(&action) {
            background.land(Landed::Settled(FinishedChatAction {
                ticket,
                result: Err(err),
            }));
            return ticket;
        }
        if let ChatAction::LoadOlderMessages { conversation_id } = &action {
            self.begin_older_load(ticket, conversation_id);
            return ticket;
        }
        let Some((runtime, call)) = self.action_call(&action, attempt) else {
            let result = self.settle_action(&action, Reached::Locally);
            background.land(Landed::Settled(FinishedChatAction { ticket, result }));
            return ticket;
        };
        std::thread::spawn(move || {
            let answer = catch_action_panic(|| runtime.block_on(call()));
            background.land(Landed::Answered {
                ticket,
                action,
                answer,
            });
        });
        ticket
    }

    /// Read the older page on a worker thread; it lands as the result of `ticket`.
    fn begin_older_load(&self, ticket: ChatActionTicket, conversation_id: &str) {
        let background = Arc::clone(&self.background_actions);
        match self.older_lines_call(conversation_id) {
            Ok(read) => {
                std::thread::spawn(move || {
                    let result = catch_action_panic(read).map(ChatActionOutcome::Older);
                    background.land(Landed::Settled(FinishedChatAction { ticket, result }));
                });
            }
            Err(err) => background.land(Landed::Settled(FinishedChatAction {
                ticket,
                result: Err(err),
            })),
        }
    }

    /// Every action that landed since the last take, oldest first, settled on this provider.
    pub(super) fn take_actions(&mut self) -> Vec<FinishedChatAction> {
        let landed =
            std::mem::take(&mut *self.background_actions.landed.lock().expect("Org-Actions"));
        landed
            .into_iter()
            .map(|landed| match landed {
                Landed::Settled(finished) => finished,
                Landed::Answered {
                    ticket,
                    action,
                    answer,
                } => FinishedChatAction {
                    ticket,
                    result: answer.and_then(|message_id| {
                        self.settle_action(&action, Reached::Chatsvc { message_id })
                    }),
                },
            })
            .collect()
    }

    /// Run `action` on the caller, chatsvc call included (the blocking `ChatProvider` methods).
    pub(super) fn run_action(
        &mut self,
        action: ChatAction,
    ) -> Result<ChatActionOutcome, ProviderError> {
        self.check_action(&action)?;
        let reached = match self.action_call(&action, &SendAttempt::first()) {
            Some((runtime, call)) => Reached::Chatsvc {
                message_id: run_on_runtime(&runtime, call)?,
            },
            None => Reached::Locally,
        };
        self.settle_action(&action, reached)
    }

    /// Refusals this provider knows before any chatsvc call.
    fn check_action(&self, action: &ChatAction) -> Result<(), ProviderError> {
        let refusal = match action {
            ChatAction::SendText { .. } => self.send_error.clone(),
            ChatAction::MarkRead { .. } => self.mark_read_error.clone(),
            ChatAction::SendGif {
                conversation_id, ..
            } if !self.histories.contains_key(conversation_id)
                && !self
                    .conversations
                    .iter()
                    .any(|row| &row.id == conversation_id)
                && !self.channels.iter().any(|row| &row.id == conversation_id) =>
            {
                Some("Org-GIF braucht offene Conversation/Channel; Hub nutzt send_org_gif".into())
            }
            _ => None,
        };
        refusal.map_or(Ok(()), |message| Err(ProviderError::new(message)))
    }

    /// The chatsvc call of `action`, or `None` when it has none on this provider.
    fn action_call(
        &self,
        action: &ChatAction,
        attempt: &SendAttempt,
    ) -> Option<(tokio::runtime::Handle, OrgActionCall)> {
        let paging = self.paging.as_ref()?;
        let transport = SendOnce::new(paging.transport.clone(), attempt.clone());
        let region = paging.region.clone();
        let display_name = self.display_name.clone();
        let call = match action.clone() {
            ChatAction::SendText {
                conversation_id,
                text,
            } => org_call(move || async move {
                send_org_text(transport, &conversation_id, &text, &display_name, &region)
                    .await
                    .map(Some)
            }),
            ChatAction::SendMention {
                conversation_id,
                text,
                mention_mri,
                mention_name,
            } => org_call(move || async move {
                send_org_mention(
                    transport,
                    &conversation_id,
                    &text,
                    &mention_mri,
                    &mention_name,
                    &display_name,
                    &region,
                )
                .await
                .map(Some)
            }),
            ChatAction::SendReply {
                conversation_id,
                text,
                quoted_message_id,
                quoted_preview,
            } => org_call(move || async move {
                send_org_reply(
                    transport,
                    &conversation_id,
                    &text,
                    &quoted_message_id,
                    &quoted_preview,
                    &display_name,
                    &region,
                )
                .await
                .map(Some)
            }),
            ChatAction::SendVoice {
                conversation_id,
                clip,
            } => {
                let live = self.live_directory.clone()?;
                org_call(move || async move {
                    let url = live.transport.upload_voice(
                        &live.runtime,
                        &conversation_id,
                        &clip.bytes,
                    )?;
                    post_voice_message(
                        Messages::with_transport(transport, &region),
                        &conversation_id,
                        &url,
                        clip.seconds,
                        &display_name,
                    )
                    .await
                    .map(Some)
                })
            }
            ChatAction::AnswerChatRequest {
                conversation_id,
                accept,
            } => {
                let live = self.live_directory.clone()?;
                let answer = self.chat_request_answer(&conversation_id, accept)?;
                org_call(move || async move {
                    live.transport
                        .answer_chat_request(&live.runtime, answer)
                        .map(|()| None)
                })
            }
            ChatAction::ChangeReminder {
                conversation_id,
                root_id,
                message_id,
                change,
            } => org_call(move || async move {
                org_reminders::change_org_reminder(
                    transport,
                    &conversation_id,
                    &root_id,
                    &message_id,
                    change,
                    &region,
                )
                .await
                .map(|()| None)
            }),
            ChatAction::MarkRead { conversation_id } => {
                let last_arrival_ms = self.last_arrival_ms(&conversation_id).unwrap_or(0);
                org_call(move || async move {
                    mark_org_read(transport, &conversation_id, last_arrival_ms, &region)
                        .await
                        .map(|()| None)
                })
            }
            ChatAction::EditMessage {
                conversation_id,
                message_id,
                text,
            } => org_call(move || async move {
                edit_org_message(transport, &conversation_id, &message_id, &text, &region)
                    .await
                    .map(|()| None)
            }),
            ChatAction::DeleteMessage {
                conversation_id,
                message_id,
            } => org_call(move || async move {
                soft_delete_org_message(transport, &conversation_id, &message_id, &region)
                    .await
                    .map(|()| None)
            }),
            ChatAction::AddReaction {
                conversation_id,
                message_id,
                reaction,
            } => org_call(move || async move {
                add_org_reaction(transport, &conversation_id, &message_id, &reaction, &region)
                    .await
                    .map(|()| None)
            }),
            ChatAction::SendGif {
                conversation_id,
                gif_url,
                title,
            } => org_call(move || async move {
                send_org_gif(
                    transport,
                    &conversation_id,
                    &gif_url,
                    &title,
                    &display_name,
                    &region,
                )
                .await
                .map(Some)
            }),
            _ => return None,
        };
        Some((paging.runtime.clone(), call))
    }

    /// The bookkeeping after `action` went through as far as `reached`; actions without a
    /// chatsvc call do their whole work here.
    fn settle_action(
        &mut self,
        action: &ChatAction,
        reached: Reached,
    ) -> Result<ChatActionOutcome, ProviderError> {
        let (networked, posted) = match reached {
            Reached::Locally => (false, None),
            Reached::Chatsvc { message_id } => (true, message_id),
        };
        match action {
            ChatAction::LoadOlderMessages { conversation_id } => self
                .fetch_older_lines(conversation_id)
                .map(ChatActionOutcome::Older),
            ChatAction::SendText {
                conversation_id,
                text,
            } => {
                self.sent_texts
                    .push((conversation_id.clone(), text.clone()));
                if !networked {
                    // The snapshot keeps its own copy, as its GIF does; the Hub's next load
                    // replaces the local line with it.
                    let lines = self.histories.entry(conversation_id.clone()).or_default();
                    let local_id = format!("sent-{}", lines.len() + 1);
                    lines.push(ChatLine::plain(local_id, text.clone()).with_from_self(true));
                }
                Ok(posted_or_done(posted))
            }
            ChatAction::SendMention { .. } if !networked => {
                Err(ProviderError::unsupported("send_mention"))
            }
            ChatAction::SendReply { .. } if !networked => {
                Err(ProviderError::unsupported("send_reply"))
            }
            ChatAction::SendVoice { .. } if !networked => {
                Err(ProviderError::unsupported("send_voice"))
            }
            ChatAction::ChangeReminder { .. } if !networked => {
                Err(ProviderError::unsupported("change_reminder"))
            }
            ChatAction::ChangeReminder { .. } => Ok(ChatActionOutcome::Done),
            ChatAction::AnswerChatRequest { .. } if !networked => {
                Err(ProviderError::unsupported("answer_chat_request"))
            }
            ChatAction::AnswerChatRequest {
                conversation_id,
                accept,
            } => {
                if *accept {
                    self.note_accepted_request(conversation_id);
                }
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::SendMention { .. }
            | ChatAction::SendReply { .. }
            | ChatAction::SendVoice { .. } => Ok(posted_or_done(posted)),
            ChatAction::MarkRead { conversation_id } => {
                if !self.marked_read.contains(conversation_id) {
                    self.marked_read.push(conversation_id.clone());
                }
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::AddReaction { .. } if networked => Ok(ChatActionOutcome::Done),
            ChatAction::AddReaction {
                conversation_id,
                message_id,
                reaction,
            } => {
                let my_user_id = self.my_user_id.clone();
                let line = self.reacted_line(conversation_id, message_id, "add_org_reaction")?;
                line.parts.push(MessagePart::Reaction {
                    key: reaction.clone(),
                    user_id: Some(my_user_id),
                });
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::RemoveReaction {
                conversation_id,
                message_id,
                reaction,
            } => {
                let my_user_id = self.my_user_id.clone();
                let line = self.reacted_line(conversation_id, message_id, "remove_org_reaction")?;
                line.parts.retain(|part| {
                    !matches!(
                        part,
                        MessagePart::Reaction { key, user_id }
                            if key == reaction && user_id.as_deref() == Some(my_user_id.as_str())
                    )
                });
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::InvokeCardAction {
                conversation_id,
                message_id,
                action_name,
                ..
            } => {
                // Validates the open history only; the live invoke goes through chatsvc.
                let Some(lines) = self.histories.get(conversation_id) else {
                    return Err(ProviderError::new(
                        "Org-Kartenaktion braucht geladene Nachrichten; Hub nutzt invoke_org_card_action",
                    ));
                };
                if !lines.iter().any(|line| &line.id == message_id) {
                    return Err(ProviderError::new("Org-Nachricht für Kartenaktion fehlt"));
                }
                if action_name.is_empty() {
                    return Err(ProviderError::new("Org-Kartenaktion ohne Namen"));
                }
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::SendGif {
                conversation_id,
                gif_url,
                title,
            } => {
                let lines = self.histories.entry(conversation_id.clone()).or_default();
                let local_id = format!("gif-{}", lines.len() + 1);
                lines.push(ChatLine {
                    parts: vec![MessagePart::Gif {
                        url: gif_url.clone(),
                        title: title.clone(),
                    }],
                    ..ChatLine::plain(local_id, title.clone()).with_from_self(true)
                });
                Ok(posted_or_done(posted))
            }
            ChatAction::CreateScheduledMessage { .. } => Err(ProviderError::new(
                "ScheduledMessage create geht über chatsvc scheduled-draft; Hub erfindet keine Send-Uhr",
            )),
            ChatAction::CancelScheduledMessage {
                scheduled_message_id,
            } => {
                let before = self.scheduled_messages.len();
                self.scheduled_messages
                    .retain(|row| &row.id != scheduled_message_id);
                if self.scheduled_messages.len() == before {
                    return Err(ProviderError::new("ScheduledMessage nicht gefunden"));
                }
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::EditMessage {
                conversation_id,
                message_id,
                text,
            } => {
                if let Some(line) = self.cached_line(conversation_id, message_id) {
                    // A quote stands before the user's own words and stays. A body that does
                    // not end with them cannot be put together here: the reload brings it.
                    let own = line.own_text.as_deref().unwrap_or(&line.body);
                    if let Some(quoted) = line.body.strip_suffix(own) {
                        let body = format!("{quoted}{text}");
                        line.links = carried_links(&line.body, &line.links, &body);
                        line.body = body;
                    }
                    line.own_text = line.own_text.is_some().then(|| text.clone());
                    line.edited = true;
                    line.deleted = false;
                }
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::DeleteMessage {
                conversation_id,
                message_id,
            } => {
                if let Some(line) = self.cached_line(conversation_id, message_id) {
                    line.deleted = true;
                }
                Ok(ChatActionOutcome::Done)
            }
            ChatAction::UndoDeleteMessage {
                conversation_id,
                message_id,
            } => {
                if let Some(line) = self.cached_line(conversation_id, message_id) {
                    line.deleted = false;
                }
                Ok(ChatActionOutcome::Done)
            }
        }
    }

    fn cached_line(&mut self, conversation_id: &str, message_id: &str) -> Option<&mut ChatLine> {
        self.histories
            .get_mut(conversation_id)?
            .iter_mut()
            .find(|line| line.id == message_id)
    }

    /// The loaded line a snapshot reaction changes; `hub_call` names the live path.
    fn reacted_line(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        hub_call: &str,
    ) -> Result<&mut ChatLine, ProviderError> {
        let Some(lines) = self.histories.get_mut(conversation_id) else {
            return Err(ProviderError::new(format!(
                "Org-Reaktion braucht geladene Nachrichten; Hub nutzt {hub_call}"
            )));
        };
        lines
            .iter_mut()
            .find(|line| line.id == message_id)
            .ok_or_else(|| ProviderError::new("Org-Nachricht für Reaktion fehlt"))
    }
}

/// A post answers the server message id; a send nothing posted, or whose post answered no
/// id, is `Done`. A local id is never passed off as a server id.
fn posted_or_done(posted: Option<String>) -> ChatActionOutcome {
    match posted {
        Some(message_id) => ChatActionOutcome::Sent { message_id },
        None => ChatActionOutcome::Done,
    }
}
