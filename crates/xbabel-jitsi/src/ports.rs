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
