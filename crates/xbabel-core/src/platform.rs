//! Linux-first process and URL boundaries (ADR-0002).
//! Windows and macOS adapters can implement the same traits later.

use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use crate::ProviderError;

/// A process argv handed to a `ProcessSpawner`. Callers do not spawn it themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessCommand {
    pub program: String,
    pub args: Vec<String>,
}

/// A spawned process the caller can stop. The concrete OS child stays behind this trait.
pub trait ManagedProcess: Send {
    fn try_exited(&mut self) -> bool;
    fn stop(&mut self);
}

/// Starts browser and helper processes. The Linux adapter is `OsProcessSpawner`.
pub trait ProcessSpawner: Send {
    fn chromium_binary(&self) -> Option<String>;
    fn spawn(&self, command: &ProcessCommand) -> Result<Box<dyn ManagedProcess>, ProviderError>;
}

/// Opens an http(s) URL in the desktop environment. The Linux adapter is `XdgUrlOpener`.
pub trait UrlOpener: Send + Sync {
    fn open_url(&self, url: &str) -> Result<(), ProviderError>;
}

struct OsChild(Child);

impl ManagedProcess for OsChild {
    fn try_exited(&mut self) -> bool {
        matches!(self.0.try_wait(), Ok(Some(_)) | Err(_))
    }

    fn stop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Spawns processes with `std::process::Command`.
#[derive(Debug, Default)]
pub struct OsProcessSpawner;

impl ProcessSpawner for OsProcessSpawner {
    fn chromium_binary(&self) -> Option<String> {
        crate::cdp::detect_chromium_binary().map(str::to_string)
    }

    fn spawn(&self, command: &ProcessCommand) -> Result<Box<dyn ManagedProcess>, ProviderError> {
        let child = Command::new(&command.program)
            .args(&command.args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err| {
                ProviderError::new(format!(
                    "Prozess '{}' starten fehlgeschlagen: {err}",
                    command.program
                ))
            })?;
        Ok(Box::new(OsChild(child)))
    }
}

/// Opens a URL with `xdg-open`.
#[derive(Debug, Default)]
pub struct XdgUrlOpener;

impl UrlOpener for XdgUrlOpener {
    fn open_url(&self, url: &str) -> Result<(), ProviderError> {
        Command::new("xdg-open")
            .arg(url)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|err| ProviderError::new(format!("URL öffnen fehlgeschlagen: {err}")))
    }
}

struct NoopProcess;

impl ManagedProcess for NoopProcess {
    fn try_exited(&mut self) -> bool {
        false
    }

    fn stop(&mut self) {}
}

/// Records spawn requests and does not start an OS process.
#[derive(Debug, Clone, Default)]
pub struct RecordingProcessSpawner {
    commands: Arc<Mutex<Vec<ProcessCommand>>>,
    binary: Arc<Mutex<Option<String>>>,
}

impl RecordingProcessSpawner {
    pub fn with_binary(binary: impl Into<String>) -> Self {
        Self {
            commands: Arc::new(Mutex::new(Vec::new())),
            binary: Arc::new(Mutex::new(Some(binary.into()))),
        }
    }

    pub fn commands(&self) -> Vec<ProcessCommand> {
        self.commands.lock().expect("spawn log").clone()
    }
}

impl ProcessSpawner for RecordingProcessSpawner {
    fn chromium_binary(&self) -> Option<String> {
        self.binary
            .lock()
            .expect("binary")
            .clone()
            .or_else(|| Some("chromium-test".into()))
    }

    fn spawn(&self, command: &ProcessCommand) -> Result<Box<dyn ManagedProcess>, ProviderError> {
        self.commands
            .lock()
            .expect("spawn log")
            .push(command.clone());
        Ok(Box::new(NoopProcess))
    }
}

/// Records URLs and does not call `xdg-open`.
#[derive(Debug, Default)]
pub struct RecordingUrlOpener {
    pub urls: Mutex<Vec<String>>,
}

impl RecordingUrlOpener {
    pub fn urls(&self) -> Vec<String> {
        self.urls.lock().expect("url log").clone()
    }
}

impl UrlOpener for RecordingUrlOpener {
    fn open_url(&self, url: &str) -> Result<(), ProviderError> {
        self.urls.lock().expect("url log").push(url.to_string());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorization_url_is_handed_to_the_opener() {
        let opener = RecordingUrlOpener::default();
        opener
            .open_url("https://accounts.google.com/o/oauth2/v2/auth?state=abc")
            .expect("open");
        assert_eq!(
            opener.urls(),
            vec!["https://accounts.google.com/o/oauth2/v2/auth?state=abc".to_string()]
        );
    }

    #[test]
    fn spawner_records_chromium_argv_without_starting_a_process() {
        let spawner = RecordingProcessSpawner::with_binary("chromium-test");
        let command = ProcessCommand {
            program: spawner.chromium_binary().expect("binary"),
            args: vec![
                "--app=https://meet.jit.si/room".into(),
                "--user-data-dir=/tmp/xbabel/stage/work".into(),
                "--remote-debugging-port=9333".into(),
                "--no-first-run".into(),
            ],
        };
        spawner.spawn(&command).expect("spawn");
        let recorded = spawner.commands();
        assert_eq!(recorded.len(), 1);
        assert_eq!(recorded[0].program, "chromium-test");
        assert!(
            recorded[0]
                .args
                .iter()
                .any(|arg| arg == "--app=https://meet.jit.si/room")
        );
        assert!(
            recorded[0]
                .args
                .iter()
                .any(|arg| arg.starts_with("--user-data-dir="))
        );
    }
}
