//! In-process rusty-teams `session` Sessions for Org and Personal Accounts.

use std::sync::Arc;

use session::{Session, SessionConfig, Transport};
use xbabel_core::AccountId;

use crate::TeamsAccountKind;

/// One library Session bound to a Teams Account.
#[derive(Clone)]
pub struct TeamsLibrarySession {
    account_id: AccountId,
    kind: TeamsAccountKind,
    session: Session,
}

impl TeamsLibrarySession {
    pub fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    pub fn kind(&self) -> TeamsAccountKind {
        self.kind
    }

    pub fn session(&self) -> &Session {
        &self.session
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
        let org_session =
            Session::with_transport(org_transport, SessionConfig::for_app()).await?;
        let personal_session =
            Session::with_transport(personal_transport, SessionConfig::for_personal()).await?;
        Ok(Self {
            org: TeamsLibrarySession {
                account_id: org_account_id,
                kind: TeamsAccountKind::Org,
                session: org_session,
            },
            personal: TeamsLibrarySession {
                account_id: personal_account_id,
                kind: TeamsAccountKind::Personal,
                session: personal_session,
            },
        })
    }

    pub fn org(&self) -> &TeamsLibrarySession {
        &self.org
    }

    pub fn personal(&self) -> &TeamsLibrarySession {
        &self.personal
    }
}
