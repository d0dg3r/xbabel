//! The async side: takes `CallCommand`s, runs one Jitsi meeting at a time, emits `CallEvent`s.

use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, CallState, CallTarget};

use crate::deployment;
use crate::meeting;
use crate::ports::JitsiPorts;
use crate::provider::JitsiJoinOptions;

/// Reported when the meeting URL's origin serves no Jitsi `config.js`.
pub const NOT_JITSI: &str = "kein Jitsi-Meeting";

pub(crate) fn spawn(
    runtime: &tokio::runtime::Handle,
    ports: JitsiPorts,
    options: JitsiJoinOptions,
    events: mpsc::UnboundedSender<CallEvent>,
    audio_in: Arc<AtomicU64>,
) -> mpsc::UnboundedSender<CallCommand> {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<CallCommand>();
    runtime.spawn(async move {
        while let Some(cmd) = cmd_rx.recv().await {
            if let CallCommand::Dial {
                target: CallTarget::Meeting { url, .. },
                ..
            } = cmd
            {
                let Some(found) = discover(&ports, &url).await else {
                    let _ = events.send(CallEvent::Failed(NOT_JITSI.into()));
                    let _ = events.send(CallEvent::State(CallState::Ended));
                    continue;
                };
                meeting::run(
                    &ports,
                    &options,
                    found,
                    &mut cmd_rx,
                    events.clone(),
                    audio_in.clone(),
                )
                .await;
            }
        }
    });
    cmd_tx
}

async fn discover(ports: &JitsiPorts, url: &str) -> Option<deployment::Deployment> {
    let origin = deployment::origin(url)?;
    let js = ports.config.config_js(origin).await?;
    deployment::from_config_js(url, &js)
}
