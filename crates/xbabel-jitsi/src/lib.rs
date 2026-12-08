//! Jitsi **Provider**: a Jitsi meeting joined natively as a **Call** (ADR-0031).

mod bridge;
pub mod deployment;
mod login;
mod meeting;
pub mod ns;
mod ports;
mod provider;
pub mod remote_sdp;
pub mod sources;
pub mod xml;

pub use bridge::NOT_JITSI;
pub use calling::audio_io::AudioMode;
pub use ports::{BoxFuture, ConfigSource, FrameLink, JitsiPorts, XmppTransport};
pub use provider::{JitsiCallProvider, JitsiJoinOptions};
