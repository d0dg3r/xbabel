//! DevTools over Chromium's `--remote-debugging-pipe` (audit B1): Chromium reads commands
//! from fd 3 and writes answers and events to fd 4. Only the **Hub** holds those pipes, so
//! no other process can reach DevTools, unlike a TCP debugging port.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, mpsc};
use std::time::Duration;

use serde_json::{Value, json};

use crate::ProviderError;

/// A process-local name of one browser's pipe. It is no TCP port: nothing outside the
/// **Hub** can use it.
pub type DevtoolsId = u16;

/// Called once with the `result` of an answer, or the error text.
pub type Reply = Box<dyn FnOnce(Result<Value, String>) + Send>;
/// Called with `(method, params)` of each event on its session; `false` unsubscribes.
/// It runs on the pipe's reader and must not block.
pub type EventSink = Box<dyn FnMut(&str, &Value) -> bool + Send>;

/// The fixed text of a call whose browser went away.
pub const BROWSER_GONE: &str = "DevTools-Pipe geschlossen";

#[derive(Default)]
struct Waiting {
    replies: HashMap<u64, Reply>,
    sinks: HashMap<String, EventSink>,
    closed: bool,
}

/// One DevTools connection over a pair of pipes.
pub struct CdpPipe {
    writer: Mutex<Box<dyn Write + Send>>,
    waiting: Arc<Mutex<Waiting>>,
    next_id: AtomicU64,
}

fn lock(waiting: &Mutex<Waiting>) -> MutexGuard<'_, Waiting> {
    waiting.lock().unwrap_or_else(|err| err.into_inner())
}

impl CdpPipe {
    /// Starts the reader on `reader`; commands go to `writer`.
    pub fn new(
        writer: impl Write + Send + 'static,
        reader: impl Read + Send + 'static,
    ) -> Arc<Self> {
        let waiting = Arc::new(Mutex::new(Waiting::default()));
        let reader_waiting = waiting.clone();
        std::thread::Builder::new()
            .name("cdp-pipe".into())
            .spawn(move || read_frames(reader, &reader_waiting))
            .expect("spawn the DevTools pipe reader");
        Arc::new(Self {
            writer: Mutex::new(Box::new(writer)),
            waiting,
            next_id: AtomicU64::new(1),
        })
    }

    /// Sends `method` on `session` (the browser itself with `None`); `reply` gets the answer.
    pub fn send(&self, session: Option<&str>, method: &str, params: Value, reply: Reply) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut frame = json!({"id": id, "method": method, "params": params});
        if let Some(session) = session {
            frame["sessionId"] = Value::String(session.to_string());
        }
        {
            let mut waiting = lock(&self.waiting);
            if waiting.closed {
                drop(waiting);
                reply(Err(BROWSER_GONE.into()));
                return;
            }
            waiting.replies.insert(id, reply);
        }
        let mut bytes = frame.to_string().into_bytes();
        bytes.push(0);
        let written = {
            let mut writer = self.writer.lock().unwrap_or_else(|err| err.into_inner());
            writer.write_all(&bytes).and_then(|()| writer.flush())
        };
        if written.is_err() {
            let reply = lock(&self.waiting).replies.remove(&id);
            if let Some(reply) = reply {
                reply(Err(BROWSER_GONE.into()));
            }
        }
    }

    /// Sends `method` and waits up to `timeout` for its answer.
    pub fn call(
        &self,
        session: Option<&str>,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> Result<Value, ProviderError> {
        let (answer_tx, answer) = mpsc::channel();
        self.send(
            session,
            method,
            params,
            Box::new(move |outcome| {
                let _ = answer_tx.send(outcome);
            }),
        );
        match answer.recv_timeout(timeout) {
            Ok(Ok(result)) => Ok(result),
            Ok(Err(message)) => Err(ProviderError::new(format!("CDP Fehler: {message}"))),
            Err(_) => Err(ProviderError::new(format!("CDP {method}: keine Antwort"))),
        }
    }

    /// Hands every event of `session` to `sink`.
    pub fn subscribe(&self, session: &str, sink: EventSink) {
        let mut waiting = lock(&self.waiting);
        if !waiting.closed {
            waiting.sinks.insert(session.to_string(), sink);
        }
    }

    /// Stops handing events of `session` on.
    pub fn unsubscribe(&self, session: &str) {
        lock(&self.waiting).sinks.remove(session);
    }

    /// `true` once the browser end is gone.
    pub fn is_closed(&self) -> bool {
        lock(&self.waiting).closed
    }

    /// Attaches to page `target_id` as a flattened session and returns its id.
    pub fn attach(&self, target_id: &str, timeout: Duration) -> Result<String, ProviderError> {
        let answer = self.call(
            None,
            "Target.attachToTarget",
            json!({"targetId": target_id, "flatten": true}),
            timeout,
        )?;
        answer["sessionId"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| ProviderError::new("CDP Target.attachToTarget ohne sessionId"))
    }

    /// Ends a session `attach` opened. Nothing waits for the answer.
    pub fn detach(&self, session: &str) {
        self.unsubscribe(session);
        self.send(
            None,
            "Target.detachFromTarget",
            json!({"sessionId": session}),
            Box::new(|_| {}),
        );
    }
}

fn read_frames(reader: impl Read, waiting: &Mutex<Waiting>) {
    let mut reader = BufReader::new(reader);
    let mut frame = Vec::new();
    loop {
        frame.clear();
        match reader.read_until(0, &mut frame) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if frame.last() == Some(&0) {
            frame.pop();
        }
        let Ok(message) = serde_json::from_slice::<Value>(&frame) else {
            continue;
        };
        dispatch(&message, waiting);
    }
    let replies = {
        let mut waiting = lock(waiting);
        waiting.closed = true;
        waiting.sinks.clear();
        std::mem::take(&mut waiting.replies)
    };
    for reply in replies.into_values() {
        reply(Err(BROWSER_GONE.into()));
    }
}

fn dispatch(message: &Value, waiting: &Mutex<Waiting>) {
    if let Some(id) = message.get("id").and_then(Value::as_u64) {
        let reply = lock(waiting).replies.remove(&id);
        if let Some(reply) = reply {
            reply(match message.get("error") {
                Some(error) => Err(error
                    .get("message")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| error.to_string())),
                None => Ok(message.get("result").cloned().unwrap_or(Value::Null)),
            });
        }
        return;
    }
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return;
    };
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let mut waiting = lock(waiting);
    if method == "Target.detachedFromTarget"
        && let Some(session) = params.get("sessionId").and_then(Value::as_str)
    {
        waiting.sinks.remove(session);
        return;
    }
    let Some(session) = message.get("sessionId").and_then(Value::as_str) else {
        return;
    };
    let keep = waiting
        .sinks
        .get_mut(session)
        .is_some_and(|sink| sink(method, &params));
    if !keep {
        waiting.sinks.remove(session);
    }
}

fn registry() -> MutexGuard<'static, HashMap<DevtoolsId, Arc<CdpPipe>>> {
    static PIPES: OnceLock<Mutex<HashMap<DevtoolsId, Arc<CdpPipe>>>> = OnceLock::new();
    PIPES
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|err| err.into_inner())
}

/// A fresh `DevtoolsId` for a browser about to start.
pub fn reserve() -> DevtoolsId {
    static NEXT: AtomicU16 = AtomicU16::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed).max(1)
}

/// Makes `pipe` reachable under `id`.
pub fn register(id: DevtoolsId, pipe: Arc<CdpPipe>) {
    registry().insert(id, pipe);
}

/// The pipe of a running browser.
pub fn lookup(id: DevtoolsId) -> Option<Arc<CdpPipe>> {
    registry().get(&id).cloned()
}

/// Forgets the pipe of a stopped browser.
pub fn unregister(id: DevtoolsId) {
    registry().remove(&id);
}

/// Spawns `command` with Chromium's DevTools pipes on fd 3 (commands in) and fd 4 (answers
/// and events out), and returns the connection to it.
#[cfg(unix)]
pub fn spawn_on_pipe(
    command: &mut std::process::Command,
) -> std::io::Result<(std::process::Child, Arc<CdpPipe>)> {
    use std::os::fd::{AsRawFd, OwnedFd};
    use std::os::unix::process::CommandExt;

    let (browser_reads, hub_writes) = std::io::pipe()?;
    let (hub_reads, browser_writes) = std::io::pipe()?;
    let browser_reads = OwnedFd::from(browser_reads);
    let browser_writes = OwnedFd::from(browser_writes);
    let (commands_in, answers_out) = (browser_reads.as_raw_fd(), browser_writes.as_raw_fd());
    // SAFETY: between fork and exec the closure only calls async-signal-safe `fcntl`,
    // `dup2` and `close`.
    unsafe {
        command.pre_exec(move || {
            // Copy both ends above 9 first: a `dup2` onto its own number keeps close-on-exec,
            // and a copy that landed on 3 or 4 would be overwritten before it was moved.
            let high_in = libc::fcntl(commands_in, libc::F_DUPFD, 10);
            let high_out = libc::fcntl(answers_out, libc::F_DUPFD, 10);
            if high_in < 0
                || high_out < 0
                || libc::dup2(high_in, 3) < 0
                || libc::dup2(high_out, 4) < 0
            {
                return Err(std::io::Error::last_os_error());
            }
            libc::close(high_in);
            libc::close(high_out);
            Ok(())
        });
    }
    let child = command.spawn()?;
    // Only the child keeps the browser ends: Chromium's exit then ends the reader.
    drop(browser_reads);
    drop(browser_writes);
    Ok((child, CdpPipe::new(hub_writes, hub_reads)))
}

/// Without unix pipes there is no DevTools pipe.
#[cfg(not(unix))]
pub fn spawn_on_pipe(
    _command: &mut std::process::Command,
) -> std::io::Result<(std::process::Child, Arc<CdpPipe>)> {
    Err(std::io::Error::other("DevTools pipe needs unix"))
}
