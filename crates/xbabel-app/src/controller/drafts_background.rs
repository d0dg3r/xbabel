//! Babelfish in the background: a summary or translation starts here, the model answers on a
//! worker thread, and the tick turns the answer into one **DraftProposal**. Nothing is sent.

use super::*;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use xbabel_babelfish::{BabelfishError, BabelfishLlm, DraftTarget, store_answer_draft};
use xbabel_core::DraftProposal;

type Model = Arc<dyn BabelfishLlm + Send + Sync>;

/// The worker ended, or never started, without an answer of the model.
pub(super) const BABELFISH_NO_ANSWER: &str = "babelfish: no answer";

/// What the model should do with the text.
enum Task {
    Summarise,
    Translate { lang: String },
}

/// The one request that may run, and the model of the tests.
#[derive(Default)]
pub(super) struct BabelfishDesk {
    running: Option<RunningRequest>,
    #[cfg(test)]
    model: Option<Model>,
}

/// The target is fixed at the start: the user may open another **Conversation** meanwhile.
struct RunningRequest {
    target: DraftTarget,
    answer: Receiver<Result<String, BabelfishError>>,
}

impl HubController {
    /// Start a summary of the open **Conversation** or **Channel** (Babelfish opt-in).
    /// Does nothing while another request runs.
    pub fn start_open_conversation_summary(&mut self) -> Result<(), BabelfishError> {
        let (target, text) = self.open_thread_draft_target("draft-summary")?;
        self.start_babelfish(target, text, Task::Summarise)
    }

    /// Start a translation of the open **Conversation** or **Channel** (Babelfish opt-in).
    ///
    /// `lang_override` replaces Settings `translate_default` when `Some`.
    pub fn start_open_conversation_translation(
        &mut self,
        lang_override: Option<&str>,
    ) -> Result<(), BabelfishError> {
        let (target, text) = self.open_thread_draft_target("draft-translate")?;
        let lang = self.translate_lang(lang_override).to_string();
        self.start_babelfish(target, text, Task::Translate { lang })
    }

    /// Start a summary of the selected **UnifiedEvent** (Babelfish opt-in).
    pub fn start_selected_event_summary(&mut self) -> Result<(), BabelfishError> {
        let (target, text) = self.selected_event_draft_target("draft-summary")?;
        self.start_babelfish(target, text, Task::Summarise)
    }

    /// Start a translation of the selected **UnifiedEvent** (Babelfish opt-in).
    pub fn start_selected_event_translation(
        &mut self,
        lang_override: Option<&str>,
    ) -> Result<(), BabelfishError> {
        let (target, text) = self.selected_event_draft_target("draft-translate")?;
        let lang = self.translate_lang(lang_override).to_string();
        self.start_babelfish(target, text, Task::Translate { lang })
    }

    /// Whether a summary or translation runs; the controls show it and take no second start.
    pub fn babelfish_busy(&self) -> bool {
        self.babelfish.running.is_some()
    }

    /// The tooltip of a Babelfish control: its action, or that Babelfish is working.
    pub fn babelfish_control_label(&self, action: &'static str) -> &'static str {
        if self.babelfish_busy() {
            self.babelfish_working()
        } else {
            action
        }
    }

    /// Take a finished answer on the tick and store it as one **DraftProposal**.
    /// `None` while nothing runs or the model has not answered. An answer that comes after
    /// Babelfish was switched off is dropped.
    pub fn poll_babelfish(&mut self) -> Option<Result<DraftProposal, BabelfishError>> {
        let running = self.babelfish.running.take()?;
        if !crate::babelfish::babelfish_actions_visible(&self.config) {
            return None;
        }
        let answer = match running.answer.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => {
                self.babelfish.running = Some(running);
                return None;
            }
            // The worker ended without an answer: the controls must not stay busy.
            Err(TryRecvError::Disconnected) => Err(BabelfishError::new(BABELFISH_NO_ANSWER)),
        };
        Some(answer.and_then(|body| store_answer_draft(&mut *self.store, &running.target, body)))
    }

    /// Select a new draft and open **Drafts**. A draft whose **Context** the user filtered out
    /// meanwhile is not in that list: nothing moves, and the returned sentence says where it is.
    pub fn show_finished_draft(&mut self, draft_id: &str) -> Option<String> {
        let drafts = match self.list_drafts_for_active_context() {
            Ok(drafts) => drafts,
            Err(err) => return Some(self.settings_shown_message(&err.message)),
        };
        if drafts.iter().any(|draft| draft.id == draft_id) {
            self.select_draft(Some(draft_id));
            self.set_section(HubSection::Drafts);
            return None;
        }
        Some(self.babelfish_draft_elsewhere())
    }

    /// A removed **Account** gets no draft any more.
    pub(super) fn drop_babelfish_request_of(&mut self, account_id: &AccountId) {
        self.babelfish
            .running
            .take_if(|running| &running.target.account_id == account_id);
    }

    fn start_babelfish(
        &mut self,
        target: DraftTarget,
        text: String,
        task: Task,
    ) -> Result<(), BabelfishError> {
        if self.babelfish_busy() {
            return Ok(());
        }
        let (sender, answer) = channel();
        let model = self.babelfish_model();
        std::thread::Builder::new()
            .name("babelfish".into())
            .spawn(move || {
                let model = model();
                let result = match task {
                    Task::Summarise => model.summarize(&text),
                    Task::Translate { lang } => model.translate(&text, &lang),
                };
                // Nobody listens any more when Babelfish was switched off meanwhile.
                let _ = sender.send(result);
            })
            .map_err(|_| BabelfishError::new(BABELFISH_NO_ANSWER))?;
        self.babelfish.running = Some(RunningRequest { target, answer });
        Ok(())
    }

    /// Makes the model on the worker thread. Unit tests never reach the network: without a
    /// model of their own they get the fixed fake.
    #[cfg(test)]
    fn babelfish_model(&self) -> impl FnOnce() -> Model + Send + 'static {
        let model = self.babelfish.model.clone();
        move || model.unwrap_or_else(|| Arc::new(xbabel_babelfish::FakeBabelfishLlm))
    }

    #[cfg(not(test))]
    fn babelfish_model(&self) -> impl FnOnce() -> Model + Send + 'static {
        let config = self.config.babelfish.clone();
        move || ollama_model(config)
    }
}

/// The configured local model.
fn ollama_model(config: xbabel_store::BabelfishConfig) -> Model {
    Arc::new(xbabel_babelfish::OllamaHttpLlm::new(
        config.ollama_base_url,
        config.model,
    ))
}

#[cfg(test)]
impl HubController {
    /// Wait (at most five seconds) for the running request, as the tick would.
    pub(super) fn settle_babelfish(&mut self) -> Result<DraftProposal, BabelfishError> {
        for _ in 0..2500 {
            if let Some(outcome) = self.poll_babelfish() {
                return outcome;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("Babelfish did not answer within five seconds");
    }
}

#[cfg(test)]
mod tests;
