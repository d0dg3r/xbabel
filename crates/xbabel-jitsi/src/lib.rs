//! Jitsi **Provider**: a Jitsi meeting joined natively as a **Call** (ADR-0034).

pub mod answer;
mod bridge;
pub mod caps;
pub mod chat;
pub mod colibri;
pub mod deployment;
mod live_ports;
mod login;
mod media;
mod meeting;
pub mod ns;
mod ports;
mod provider;
pub mod reactions;
pub mod refusal;
pub mod remote_sdp;
pub mod roster;
pub mod sources;
pub mod xml;

pub use calling::audio_io::AudioMode;
pub use live_ports::{HttpConfigSource, PlatformAudioDevices, WebSocketTransport};
pub use ports::{BoxFuture, CallAudioDevices, ConfigSource, FrameLink, JitsiPorts, XmppTransport};
pub use provider::{JitsiCallProvider, JitsiJoinOptions};
