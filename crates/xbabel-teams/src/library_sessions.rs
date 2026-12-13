//! In-process in-tree Teams Engine `session` Sessions for Org and Personal Accounts.

use std::sync::Arc;

use session::{CdpTransport, Session, SessionConfig, Transport};
use xbabel_core::AccountId;

use crate::TeamsAccountKind;
use crate::personal_page_sounds::SILENCE_PAGE_END_SOUND_JS;

/// One library Session bound to a Teams Account.
#[derive(Clone)]
pub struct TeamsLibrarySession {
    account_id: AccountId,
    kind: TeamsAccountKind,
    session: Session,
    poll_session: Option<Session>,
}

impl TeamsLibrarySession {
    /// Open an Org Session with two `Transport` handles (`session` + `poll_session`).
    pub async fn connect_org_with_transports(
        account_id: AccountId,
        session_transport: Arc<dyn Transport>,
        poll_transport: Arc<dyn Transport>,
    ) -> session::Result<Self> {
        let session = Session::with_transport(session_transport, SessionConfig::for_app()).await?;
        let poll_session =
            Session::with_transport(poll_transport, SessionConfig::for_app()).await?;
        Ok(Self {
            account_id,
            kind: TeamsAccountKind::Org,
            session,
            poll_session: Some(poll_session),
        })
    }

    /// Open a Personal Session with one page-fetch `SessionConfig::for_personal()` handle.
    /// Its page plays no end sound of its own: the **Hub** plays the busy and end tone.
    pub async fn connect_personal_with_transport(
        account_id: AccountId,
        transport: Arc<dyn Transport>,
    ) -> session::Result<Self> {
        let config = SessionConfig {
            document_script: Some(SILENCE_PAGE_END_SOUND_JS),
            ..SessionConfig::for_personal()
        };
        let session = Session::with_transport(transport, config).await?;
        Ok(Self {
            account_id,
            kind: TeamsAccountKind::Personal,
            session,
            poll_session: None,
        })
    }

    /// Connect an Org or Personal Session over Chromium CDP at `http://127.0.0.1:{port}`.
    pub async fn connect_cdp(
        account_id: AccountId,
        kind: TeamsAccountKind,
        port: u16,
    ) -> session::Result<Self> {
        let endpoint = format!("http://127.0.0.1:{port}");
        match kind {
            TeamsAccountKind::Org => {
                Self::connect_org_with_transports(
                    account_id,
                    Arc::new(CdpTransport::new(&endpoint)),
                    Arc::new(CdpTransport::new(&endpoint)),
                )
                .await
            }
            TeamsAccountKind::Personal => {
                Self::connect_personal_with_transport(
                    account_id,
                    Arc::new(CdpTransport::new(&endpoint)),
                )
                .await
            }
        }
    }

    /// Connect an Org or Personal Session over the DevTools pipe of the Chromium the **Hub**
    /// started under `devtools` (audit B1: no DevTools port).
    pub async fn connect_pipe(
        account_id: AccountId,
        kind: TeamsAccountKind,
        devtools: xbabel_core::cdp_pipe::DevtoolsId,
    ) -> session::Result<Self> {
        use crate::pipe_transport::PipeTransport;
        match kind {
            TeamsAccountKind::Org => {
                Self::connect_org_with_transports(
                    account_id,
                    Arc::new(PipeTransport::new(devtools)),
                    Arc::new(PipeTransport::new(devtools)),
                )
                .await
            }
            TeamsAccountKind::Personal => {
                Self::connect_personal_with_transport(
                    account_id,
                    Arc::new(PipeTransport::new(devtools)),
                )
                .await
            }
        }
    }

    pub fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    pub fn kind(&self) -> TeamsAccountKind {
        self.kind
    }

    pub fn session(&self) -> &Session {
        &self.session
    }

    pub fn poll_session(&self) -> Option<&Session> {
        self.poll_session.as_ref()
    }

    /// Persist the browser's MSAL cache key cookie post-sign-in without writing tokens to disk.
    pub async fn persist_msal_key(&self) -> session::Result<bool> {
        if self.kind != TeamsAccountKind::Org || !self.session.can_persist_msal_key() {
            return Ok(false);
        }
        self.session.persist_msal_key().await
    }
}

/// Org and Personal library Sessions held at the same time (ADR-0018).
#[derive(Clone)]
pub struct TeamsLibrarySessions {
    org: TeamsLibrarySession,
    personal: TeamsLibrarySession,
}

impl TeamsLibrarySessions {
    /// Open both Sessions on independent transports (tests use fakes; no browser required).
    pub async fn connect_with_transports(
        org_account_id: AccountId,
        org_transport: Arc<dyn Transport>,
        personal_account_id: AccountId,
        personal_transport: Arc<dyn Transport>,
    ) -> session::Result<Self> {
        let org = TeamsLibrarySession::connect_org_with_transports(
            org_account_id,
            Arc::clone(&org_transport),
            org_transport,
        )
        .await?;
        let personal = TeamsLibrarySession::connect_personal_with_transport(
            personal_account_id,
            personal_transport,
        )
        .await?;
        Ok(Self { org, personal })
    }

    pub fn org(&self) -> &TeamsLibrarySession {
        &self.org
    }

    pub fn personal(&self) -> &TeamsLibrarySession {
        &self.personal
    }
}
