//! One OS worker per blocking **Provider** (Slack, Matrix, Nextcloud Talk, IPC plugin; ADR-0038).
//! The worker owns the **Provider** for the life of the **Account** and runs one blocking call at
//! a time from its queue. The reads the **Hub** makes on every tick (list, health, latest lines,
//! list error) answer from the last result and never reach the server. A plain OS worker, not a
//! tokio task: blocking HTTP clients and Matrix's own runtime break inside one.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use xbabel_core::{
    AccountId, ChatAction, ChatActionOutcome, ChatActionTicket, ChatLine, ChatProvider,
    ConversationSummary, FinishedChatAction, ProviderError, ResultWaker, SessionHealth,
};

/// A blocking **Provider** that may move to its own OS worker.
pub(crate) type BlockingProvider = Box<dyn ChatProvider + Send>;

/// A call the UI side waits for, run on the worker's **Provider**.
type WaitedCall = Box<dyn FnOnce(&mut dyn ChatProvider) + Send>;

/// A call the worker runs on the **Provider** it owns.
enum Job {
    /// List refresh and health check, asked by a background inbox refresh.
    RefreshInbox,
    /// The latest messages of one **Conversation**, asked by a background load.
    LatestMessages(String),
    /// One started chat action of the action pair.
    Action(ChatActionTicket, ChatAction),
    /// A call the UI side still waits for (send, mark read, stream open) until it moves to the
    /// action pair.
    Call(WaitedCall),
}

/// The jobs waiting for the worker. Actions go ahead of reads; each kind runs in the order it
/// was asked, so sends to one **Conversation** keep their order.
#[derive(Default)]
struct Queue {
    actions: VecDeque<Job>,
    reads: VecDeque<Job>,
    closed: bool,
}

/// What the last finished calls answered.
#[derive(Default)]
struct LastResults {
    /// `None` (unknown) until the first health check answers.
    health: Option<SessionHealth>,
    /// `None` until the first **Conversation** list arrives.
    list: Option<Vec<ConversationSummary>>,
    /// `true` once a list refresh answered, with rows or an error.
    listed_once: bool,
    list_error: Option<String>,
    /// Latest activity per **Conversation**, read with the last list.
    activity: HashMap<String, i64>,
    latest: HashMap<String, Vec<ChatLine>>,
    inbox_running: bool,
    inbox_finished: Option<Result<Vec<ConversationSummary>, ProviderError>>,
    /// Background loads of latest messages queued and not finished, per **Conversation**.
    latest_running: Vec<String>,
    latest_finished: VecDeque<(String, Result<Vec<ChatLine>, ProviderError>)>,
    finished_actions: Vec<FinishedChatAction>,
}

struct Shared {
    queue: Mutex<Queue>,
    queued: Condvar,
    last: Mutex<LastResults>,
    waker: Mutex<ResultWaker>,
}

impl Shared {
    fn last(&self) -> MutexGuard<'_, LastResults> {
        self.last
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.queue
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn push(&self, job: Job) {
        let mut queue = self.queue();
        match job {
            Job::Action(..) => queue.actions.push_back(job),
            _ => queue.reads.push_back(job),
        }
        drop(queue);
        self.queued.notify_one();
    }

    /// The one place a finished chat action becomes visible to the **Hub**.
    fn publish(&self, finished: FinishedChatAction) {
        self.last().finished_actions.push(finished);
        self.wake();
    }

    /// Tell the **Hub** a result is ready; called after the result is in [`LastResults`].
    fn wake(&self) {
        let waker = self
            .waker
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        waker.wake();
    }

    /// Blocks the worker until a job waits; `None` once the wrapper is gone.
    fn next_job(&self) -> Option<Job> {
        let mut queue = self.queue();
        loop {
            if queue.closed {
                return None;
            }
            if let Some(job) = queue.actions.pop_front() {
                return Some(job);
            }
            if let Some(job) = queue.reads.pop_front() {
                return Some(job);
            }
            queue = self
                .queued
                .wait(queue)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
}

/// The **Hub**'s view of a wrapped **Account**: what it knows without asking the server.
#[derive(Clone)]
pub(crate) struct BlockingProviderReads(Arc<Shared>);

impl BlockingProviderReads {
    /// The last health check; `None` (unknown) until the first one answers.
    pub(crate) fn health(&self) -> Option<SessionHealth> {
        self.0.last().health
    }

    /// `true` until the first list refresh answers, with rows or an error.
    pub(crate) fn list_loading(&self) -> bool {
        !self.0.last().listed_once
    }
}

/// The wrapper the **Hub** holds in place of a blocking **Provider**.
pub(crate) struct BlockingProviderWorker {
    account_id: AccountId,
    shared: Arc<Shared>,
    last_ticket: u64,
}

impl BlockingProviderWorker {
    /// Moves `provider` onto its own OS worker.
    pub(crate) fn start(provider: BlockingProvider) -> Self {
        let account_id = provider.account_id().clone();
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue::default()),
            queued: Condvar::new(),
            last: Mutex::new(LastResults::default()),
            waker: Mutex::default(),
        });
        let worker_shared = Arc::clone(&shared);
        let spawned = std::thread::Builder::new()
            .name(format!("xbabel-chat-{}", account_id.0))
            .spawn(move || run(provider, &worker_shared));
        if let Err(err) = spawned {
            super::write_error_log_line(format!(
                "blocking chat worker for {} did not start: {err}",
                account_id.0
            ));
        }
        Self {
            account_id,
            shared,
            last_ticket: 0,
        }
    }

    pub(crate) fn reads(&self) -> BlockingProviderReads {
        BlockingProviderReads(Arc::clone(&self.shared))
    }

    /// Runs `call` on the worker and waits for it: the calls not yet on the action pair.
    fn wait_for<T: Send + 'static>(
        &self,
        call: impl FnOnce(&mut dyn ChatProvider) -> Result<T, ProviderError> + Send + 'static,
    ) -> Result<T, ProviderError> {
        let (answer, answered) = mpsc::channel();
        self.shared.push(Job::Call(Box::new(move |provider| {
            let _ = answer.send(call(provider));
        })));
        answered
            .recv()
            .unwrap_or_else(|_| Err(ProviderError::new("Chat-Provider beendet")))
    }
}

impl Drop for BlockingProviderWorker {
    /// Ends the worker after its running call; never waits for it.
    fn drop(&mut self) {
        self.shared.queue().closed = true;
        self.shared.queued.notify_all();
    }
}

fn run(mut provider: BlockingProvider, shared: &Shared) {
    while let Some(job) = shared.next_job() {
        match job {
            Job::RefreshInbox => refresh_inbox(provider.as_ref(), shared),
            Job::LatestMessages(conversation_id) => {
                let loaded = provider.latest_messages(&conversation_id);
                let mut last = shared.last();
                if let Ok(lines) = &loaded {
                    last.latest.insert(conversation_id.clone(), lines.clone());
                }
                last.latest_running.retain(|id| id != &conversation_id);
                last.latest_finished.push_back((conversation_id, loaded));
                drop(last);
                shared.wake();
            }
            Job::Action(ticket, action) => {
                let result = run_action(provider.as_mut(), action);
                shared.publish(FinishedChatAction { ticket, result });
            }
            Job::Call(call) => call(provider.as_mut()),
        }
    }
}

/// The blocking method that answers `action`. A blocking send returns no server message id, so
/// its send ends `Done`: the **Hub** keeps the confirmed line under its local id.
fn run_action(
    provider: &mut dyn ChatProvider,
    action: ChatAction,
) -> Result<ChatActionOutcome, ProviderError> {
    use ChatAction as A;
    match action {
        A::SendText {
            conversation_id,
            text,
        } => provider.send_text(&conversation_id, &text),
        A::SendReply {
            conversation_id,
            text,
            quoted_message_id,
            quoted_preview,
        } => provider.send_reply(&conversation_id, &text, &quoted_message_id, &quoted_preview),
        A::SendMention {
            conversation_id,
            text,
            mention_mri,
            mention_name,
        } => provider.send_mention(&conversation_id, &text, &mention_mri, &mention_name),
        A::MarkRead { conversation_id } => provider.mark_read(&conversation_id),
        A::EditMessage {
            conversation_id,
            message_id,
            text,
        } => provider.edit_message(&conversation_id, &message_id, &text),
        A::DeleteMessage {
            conversation_id,
            message_id,
        } => provider.soft_delete_message(&conversation_id, &message_id),
        A::UndoDeleteMessage {
            conversation_id,
            message_id,
        } => provider.undo_delete_message(&conversation_id, &message_id),
        A::AddReaction {
            conversation_id,
            message_id,
            reaction,
        } => provider.add_reaction(&conversation_id, &message_id, &reaction),
        A::RemoveReaction {
            conversation_id,
            message_id,
            reaction,
        } => provider.remove_reaction(&conversation_id, &message_id, &reaction),
        A::SendGif {
            conversation_id,
            gif_url,
            title,
        } => provider.send_gif(&conversation_id, &gif_url, &title),
        A::InvokeCardAction {
            conversation_id,
            message_id,
            action_name,
            action_value_json,
        } => provider.invoke_card_action(
            &conversation_id,
            &message_id,
            &action_name,
            &action_value_json,
        ),
        A::CreateScheduledMessage {
            conversation_or_channel_id,
            text,
            send_at_epoch_secs,
        } => {
            return provider
                .create_scheduled_message(&conversation_or_channel_id, &text, send_at_epoch_secs)
                .map(ChatActionOutcome::Scheduled);
        }
        A::CancelScheduledMessage {
            scheduled_message_id,
        } => provider.cancel_scheduled_message(&scheduled_message_id),
    }
    .map(|()| ChatActionOutcome::Done)
}

fn refresh_inbox(provider: &dyn ChatProvider, shared: &Shared) {
    let health = provider.session_health();
    let listed = provider.conversation_list();
    let list_error = provider.conversation_list_error();
    let activity: HashMap<String, i64> = listed
        .iter()
        .flatten()
        .filter_map(|chat| {
            provider
                .latest_message_epoch_secs(&chat.id)
                .map(|secs| (chat.id.clone(), secs))
        })
        .collect();
    let mut last = shared.last();
    last.health = Some(health);
    if let Ok(list) = &listed {
        last.list = Some(list.clone());
        last.activity = activity;
    }
    last.listed_once = true;
    last.list_error = list_error;
    last.inbox_running = false;
    last.inbox_finished = Some(listed);
    drop(last);
    shared.wake();
}

impl ChatProvider for BlockingProviderWorker {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    /// The last health check; `Offline` while unknown (the **Hub** reads unknown from
    /// [`BlockingProviderReads::health`]).
    fn session_health(&self) -> SessionHealth {
        self.shared.last().health.unwrap_or(SessionHealth::Offline)
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.shared.last().list.clone().unwrap_or_default())
    }

    fn conversation_list_error(&self) -> Option<String> {
        self.shared.last().list_error.clone()
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.shared.last().activity.get(conversation_id).copied()
    }

    fn begin_background_inbox_refresh(&self) -> bool {
        let mut last = self.shared.last();
        if !last.inbox_running && last.inbox_finished.is_none() {
            last.inbox_running = true;
            drop(last);
            self.shared.push(Job::RefreshInbox);
        }
        true
    }

    fn background_inbox_refresh_pending(&self) -> bool {
        let last = self.shared.last();
        last.inbox_running || last.inbox_finished.is_some()
    }

    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        self.shared.last().inbox_finished.take()
    }

    /// The lines of the last background load of `conversation_id`.
    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self
            .shared
            .last()
            .latest
            .get(conversation_id)
            .cloned()
            .unwrap_or_default())
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        let mut last = self.shared.last();
        if !last.latest_running.iter().any(|id| id == conversation_id) {
            last.latest_running.push(conversation_id.to_string());
            drop(last);
            self.shared
                .push(Job::LatestMessages(conversation_id.to_string()));
        }
        true
    }

    /// Finished loads in the order they finished, each with its **Conversation**.
    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        self.shared.last().latest_finished.pop_front()
    }

    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        self.last_ticket += 1;
        let ticket = ChatActionTicket(self.last_ticket);
        self.shared.push(Job::Action(ticket, action));
        Some(ticket)
    }

    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut self.shared.last().finished_actions)
    }

    fn set_result_waker(&mut self, waker: ResultWaker) {
        *self
            .shared
            .waker
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = waker;
    }

    fn open_stream(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let conversation_id = conversation_id.to_string();
        self.wait_for(move |provider| provider.open_stream(&conversation_id))
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        let (conversation_id, text) = (conversation_id.to_string(), text.to_string());
        self.wait_for(move |provider| provider.send_text(&conversation_id, &text))
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        let conversation_id = conversation_id.to_string();
        self.wait_for(move |provider| provider.mark_read(&conversation_id))
    }
}
