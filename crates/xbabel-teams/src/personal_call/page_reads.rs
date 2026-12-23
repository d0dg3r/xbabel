//! The two page reads of a Personal **Call**: the last calling-Trouter frame and whether the
//! page still shows call controls. Each runs a page script that can take seconds, so the
//! transport runs them in the background and the caller never waits for the page.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use xbabel_core::ProviderError;

use super::{PERSONAL_CALLING_PROGRESS_JS, PERSONAL_CALLING_TROUTER_JS};

/// The page reads a Personal **Call** makes on every take. They block on the page, so they
/// must be callable from a background read (`Send + Sync`).
pub trait PersonalPageReads: Send + Sync {
    /// Last calling-Trouter frame, if the page kept one.
    fn last_progress(&self) -> Result<Option<serde_json::Value>, ProviderError>;

    /// Which call controls the page shows. Unknown stays `None`.
    fn call_controls(&self) -> Option<PageCallControls>;
}

/// The call controls a Personal page shows: the page's own report of its **Call**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageCallControls {
    /// No Accept, Decline, or Hang up: the page holds no **Call**.
    Gone,
    /// Accept or Decline: the **Call** still rings on the page.
    Ringing,
    /// Hang up or Leave with the page's call status («Calling …»): a placed **Call** dials and
    /// rings out (live probe 2026-12-10).
    Dialing,
    /// Hang up or Leave, no Accept and no call status: the page is in the **Call**.
    InCall,
    /// The retry screen a placed **Call** ends on when it never connected (live 2026-12-10
    /// 17:47). `declined` when its alert text says «Declined».
    RetryScreen { declined: bool },
}

/// Reads which call controls the page shows. The retry screen comes first: it replaces the
/// **Call**'s controls. Only `declined` leaves the page, never the alert text itself.
const PERSONAL_CALL_CONTROLS_JS: &str = r#"
if (document.querySelector('[data-tid="calling-retry-screen"]')) {
  const alert = document.querySelector('[data-tid="calling-retry-screen-alert-container"]');
  const text = alert ? String(alert.textContent || "").trim() : "";
  return { state: "retry", declined: /^Declined\b/.test(text) };
}
const shows = function (labels) {
  return labels.some(function (label) {
    return document.querySelector('button[aria-label="' + label + '"]');
  });
};
if (shows(["Accept with audio", "Accept with video", "Decline call"])) {
  return { state: "ringing" };
}
if (shows(["Hang up", "Leave", "Leave call"])) {
  const dialing = document.querySelector('[data-tid="call-status"]');
  return { state: dialing ? "dialing" : "inCall" };
}
return { state: "gone" };
"#;

/// One kind of page read: at most one runs at a time, and its answer waits until taken.
pub(super) struct BackgroundRead<T> {
    running: Option<JoinHandle<T>>,
}

impl<T> Default for BackgroundRead<T> {
    fn default() -> Self {
        Self { running: None }
    }
}

impl<T: Send + 'static> BackgroundRead<T> {
    /// The answer of the read that finished since the last take, if any. Starts the next
    /// read when none is running. Never waits.
    pub(super) fn take_or_begin(&mut self, read: impl FnOnce() -> T + Send + 'static) -> Option<T> {
        let finished = match self.running.take() {
            Some(handle) if handle.is_finished() => handle.join().ok(),
            Some(handle) => {
                self.running = Some(handle);
                return None;
            }
            None => None,
        };
        self.running = Some(thread::spawn(read));
        finished
    }
}

/// The page reads of a live Personal **Session**: page scripts over the DevTools port.
pub(super) struct SessionPageReads {
    pub(super) runtime: tokio::runtime::Handle,
    pub(super) session: session::Session,
}

impl PersonalPageReads for SessionPageReads {
    fn last_progress(&self) -> Result<Option<serde_json::Value>, ProviderError> {
        let session = self.session.clone();
        crate::org_chat::run_on_runtime(&self.runtime, move || async move {
            // The page drops the listener on navigation. Put it back before reading.
            let _ = session
                .run_page_script(
                    session::App::Personal,
                    PERSONAL_CALLING_TROUTER_JS,
                    &serde_json::json!({}),
                    true,
                )
                .await;
            let value = session
                .run_page_script(
                    session::App::Personal,
                    PERSONAL_CALLING_PROGRESS_JS,
                    &serde_json::json!({}),
                    false,
                )
                .await
                .map_err(|error| ProviderError::new(error.to_string()))?;
            if value.is_null() {
                Ok(None)
            } else {
                Ok(Some(value))
            }
        })
    }

    fn call_controls(&self) -> Option<PageCallControls> {
        let session = self.session.clone();
        crate::org_chat::run_on_runtime(&self.runtime, move || async move {
            let value = session
                .run_page_script(
                    session::App::Personal,
                    PERSONAL_CALL_CONTROLS_JS,
                    &serde_json::json!({}),
                    false,
                )
                .await
                .map_err(|error| ProviderError::new(error.to_string()))?;
            Ok::<Option<PageCallControls>, ProviderError>(
                match value.get("state").and_then(serde_json::Value::as_str) {
                    Some("gone") => Some(PageCallControls::Gone),
                    Some("ringing") => Some(PageCallControls::Ringing),
                    Some("dialing") => Some(PageCallControls::Dialing),
                    Some("inCall") => Some(PageCallControls::InCall),
                    Some("retry") => Some(PageCallControls::RetryScreen {
                        declined: value.get("declined").and_then(serde_json::Value::as_bool)
                            == Some(true),
                    }),
                    _ => None,
                },
            )
        })
        .ok()
        .flatten()
    }
}

/// How long a held read waits for its answer before it gives up.
const HELD_READ_LIMIT: Duration = Duration::from_secs(5);

/// One kind of held read: counts its calls and answers what the test handed it, or holds.
struct HeldRead<T> {
    calls: Arc<AtomicUsize>,
    answers: Mutex<Receiver<T>>,
}

impl<T> HeldRead<T> {
    fn new() -> (Self, Sender<T>, Arc<AtomicUsize>) {
        let (sender, receiver) = mpsc::channel();
        let calls = Arc::new(AtomicUsize::new(0));
        let read = Self {
            calls: Arc::clone(&calls),
            answers: Mutex::new(receiver),
        };
        (read, sender, calls)
    }

    /// The next answer. Holds while none is handed in; a dropped handle answers `None`.
    fn next(&self) -> Result<Option<T>, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let answers = self
            .answers
            .lock()
            .map_err(|_| ProviderError::new("held page read poisoned"))?;
        match answers.recv_timeout(HELD_READ_LIMIT) {
            Ok(answer) => Ok(Some(answer)),
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Err(RecvTimeoutError::Timeout) => Err(ProviderError::new("held page read")),
        }
    }
}

/// Personal page reads for tests: each read answers what the test hands it, or holds.
struct HeldPersonalPageReads {
    progress: HeldRead<Option<serde_json::Value>>,
    controls: HeldRead<Option<PageCallControls>>,
}

impl PersonalPageReads for HeldPersonalPageReads {
    fn last_progress(&self) -> Result<Option<serde_json::Value>, ProviderError> {
        Ok(self.progress.next()?.flatten())
    }

    fn call_controls(&self) -> Option<PageCallControls> {
        self.controls.next().ok().flatten().flatten()
    }
}

/// The test's end of held Personal page reads. No tokens or passwords.
pub struct HeldPageAnswers {
    progress: Sender<Option<serde_json::Value>>,
    controls: Sender<Option<PageCallControls>>,
    progress_reads: Arc<AtomicUsize>,
    controls_reads: Arc<AtomicUsize>,
}

impl HeldPageAnswers {
    /// The answer of one calling-Trouter frame read.
    pub fn answer_progress(&self, frame: Option<serde_json::Value>) {
        let _ = self.progress.send(frame);
    }

    /// The answer of one call-controls read.
    pub fn answer_controls(&self, controls: Option<PageCallControls>) {
        let _ = self.controls.send(controls);
    }

    /// How many calling-Trouter frame reads started.
    pub fn progress_reads(&self) -> usize {
        self.progress_reads.load(Ordering::SeqCst)
    }

    /// How many call-controls reads started.
    pub fn controls_reads(&self) -> usize {
        self.controls_reads.load(Ordering::SeqCst)
    }
}

/// Personal page reads that hold until the test answers them (Provider and **Hub** tests).
pub fn held_personal_page_reads() -> (Arc<dyn PersonalPageReads>, HeldPageAnswers) {
    let (progress, progress_tx, progress_reads) = HeldRead::new();
    let (controls, controls_tx, controls_reads) = HeldRead::new();
    let reads = Arc::new(HeldPersonalPageReads { progress, controls });
    let answers = HeldPageAnswers {
        progress: progress_tx,
        controls: controls_tx,
        progress_reads,
        controls_reads,
    };
    (reads, answers)
}
