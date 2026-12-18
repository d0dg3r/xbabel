//! What the Jitsi **Provider** needs from the outside: the deployment's `config.js`, an
//! XMPP WebSocket, and the computer's audio devices. Tests replace both with scripted ones.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio::sync::mpsc;
use xbabel_core::{DeviceChoice, DeviceLists, MicSettings};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Reads `<origin>/config.js`. `None` when the origin serves none.
pub trait ConfigSource: Send + Sync + 'static {
    fn config_js(&self, origin: String) -> BoxFuture<'_, Option<String>>;
}

/// Both directions of one RFC 7395 XMPP WebSocket: one complete element per frame.
pub struct FrameLink {
    pub outgoing: mpsc::UnboundedSender<String>,
    pub incoming: mpsc::UnboundedReceiver<String>,
}

/// Opens an XMPP WebSocket (subprotocol `xmpp`).
pub trait XmppTransport: Send + Sync + 'static {
    fn open(&self, ws_url: String) -> BoxFuture<'_, Result<FrameLink, String>>;
}

/// Lists and switches the microphone and the speaker the **Call** uses, and the microphone's
/// processing. A device switch returns `false` when it failed.
pub trait CallAudioDevices: Send + Sync + 'static {
    /// Make the devices ready before the **Call** answers its media. The meeting calls it off the
    /// Tokio worker: the platform port builds the shared `libwebrtc` factory here, whose first
    /// build probes VA-API in a child process.
    fn open(&self);
    fn list(&self) -> DeviceLists;
    fn select_input(&self, choice: &DeviceChoice) -> bool;
    fn select_output(&self, choice: &DeviceChoice) -> bool;
    /// Noise suppression and music mode on the outgoing microphone.
    fn set_mic_settings(&self, settings: &MicSettings);
}

#[derive(Clone)]
pub struct JitsiPorts {
    pub config: Arc<dyn ConfigSource>,
    pub transport: Arc<dyn XmppTransport>,
    pub devices: Arc<dyn CallAudioDevices>,
}

/// Run a device port call on a blocking thread: the platform port's first call builds the shared
/// `libwebrtc` factory, which probes VA-API in a child process and must not stall a Tokio worker.
pub(crate) async fn off_worker<T: Send + 'static>(
    devices: &Arc<dyn CallAudioDevices>,
    call: impl FnOnce(&dyn CallAudioDevices) -> T + Send + 'static,
) -> T {
    let devices = devices.clone();
    match tokio::task::spawn_blocking(move || call(devices.as_ref())).await {
        Ok(value) => value,
        Err(error) => std::panic::resume_unwind(error.into_panic()),
    }
}
