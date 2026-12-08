//! What the Jitsi **Provider** needs from the outside: the deployment's `config.js` and an
//! XMPP WebSocket. Tests replace both with scripted ones.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use tokio::sync::mpsc;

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

#[derive(Clone)]
pub struct JitsiPorts {
    pub config: Arc<dyn ConfigSource>,
    pub transport: Arc<dyn XmppTransport>,
}
