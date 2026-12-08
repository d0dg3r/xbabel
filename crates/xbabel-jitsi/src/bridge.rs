//! The async side: takes `CallCommand`s, runs one Jitsi meeting at a time, emits `CallEvent`s.

use std::sync::Arc;

use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, MeetingRefusal};

use crate::deployment;
use crate::media::MediaCounters;
use crate::meeting;
use crate::ports::JitsiPorts;
use crate::provider::JitsiJoinOptions;

/// What the synchronous side asks of the async side.
pub(crate) enum Order {
    /// Join the meeting at `url`; a locked room needs its `password`, held in memory only.
    Join {
        url: String,
        password: Option<String>,
    },
    Command(CallCommand),
    /// Post a message into the meeting's chat.
    Chat(String),
}

pub(crate) fn spawn(
    runtime: &tokio::runtime::Handle,
    ports: JitsiPorts,
    options: JitsiJoinOptions,
    events: mpsc::UnboundedSender<CallEvent>,
    counters: Arc<MediaCounters>,
) -> mpsc::UnboundedSender<Order> {
    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<Order>();
    runtime.spawn(async move {
        while let Some(order) = cmd_rx.recv().await {
            if let Order::Join { url, password } = order {
                let Some(found) = discover(&ports, &url).await else {
                    // The origin serves no Jitsi `config.js`: not Jitsi.
                    meeting::refuse(&events, MeetingRefusal::Unavailable);
                    continue;
                };
                meeting::run(
                    &ports,
                    &options,
                    found,
                    password.as_deref(),
                    &mut cmd_rx,
                    events.clone(),
                    counters.clone(),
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
