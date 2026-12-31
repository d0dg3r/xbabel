//! Microsoft Teams (Org & Personal) provider boundaries using isolated browser/WebView sessions.

mod activity_mentions;
pub mod chats;
pub mod library_sessions;
pub mod org_call;
pub mod org_chat;
pub mod org_presence;
pub mod org_realtime;
pub mod participant_avatar;
pub mod personal_call;
pub mod personal_chat;
mod personal_page_sounds;
pub mod pipe_transport;
mod send_once;
pub mod session;
pub mod transcript_tap;
mod voice_message;

/// In-tree Teams engine libraries re-exported at the Provider seam.
pub mod teams_engine {
    pub use calling;
    pub use chatsvc;
    pub use session;
}

use xbabel_core::{AccountId, ContextKind, ProviderKind};

/// Distinguishes corporate Microsoft Entra tenants from personal MSA (`teams.live.com`) accounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamsAccountKind {
    Org,
    Personal,
}

/// Configuration for a single concurrent Teams `Session`.
///
/// Per ADR-0004, Teams sessions run in isolated browser/WebView partitions and never
/// serialize bearer or refresh tokens directly to plain files on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamsSessionSpec {
    pub account_id: AccountId,
    pub context: ContextKind,
    pub kind: TeamsAccountKind,
    pub partition_name: String,
}

impl TeamsSessionSpec {
    pub fn provider_kind(&self) -> ProviderKind {
        match self.kind {
            TeamsAccountKind::Org => ProviderKind::TeamsOrg,
            TeamsAccountKind::Personal => ProviderKind::TeamsPersonal,
        }
    }

    pub fn entry_url(&self) -> &'static str {
        match self.kind {
            TeamsAccountKind::Org => "https://teams.cloud.microsoft/",
            TeamsAccountKind::Personal => "https://teams.live.com/v2/",
        }
    }
}
