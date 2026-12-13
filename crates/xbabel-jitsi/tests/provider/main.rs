//! Provider seam: the Jitsi `CallProvider` against a scripted XMPP server that replays the
//! stanzas the spike captured. The provider runs on a Tokio runtime handle the test passes in;
//! the test thread itself only uses the synchronous `CallProvider` side.

mod support;

mod controls;
mod discovery;
mod join;
mod meeting_chat;
mod muc;
mod participants;
mod password;
mod reactions;
mod refusals;
mod session;
mod timeouts;
