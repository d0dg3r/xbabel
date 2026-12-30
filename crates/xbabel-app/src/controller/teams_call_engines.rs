//! The **Call** engine of each Teams **Account**: started by the live bridge, handed to the
//! **Hub** as a **Provider**. A Teams Personal **Account** first gets the **Call**s of its page.
//! They stay when the engine does not start, and until a **Call** that runs there has ended.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use xbabel_teams::library_sessions::TeamsLibrarySession;
use xbabel_teams::org_call::TeamsOrgLiveCallProvider;

use super::session_lifecycle::{CallEngineStarter, LiveCallChannel, LiveTeamsEvent};
use super::*;

/// The pauses between the start attempts of a Personal engine. The page may still be loading,
/// and a new **Account** has no chat yet that names it.
pub(super) const PERSONAL_START_PAUSES: [Duration; 3] = [
    Duration::from_secs(5),
    Duration::from_secs(30),
    Duration::from_secs(180),
];

/// Where a started engine leaves its channel for the **Hub**, and how the **Hub** hears of it.
#[derive(Clone)]
pub(super) struct EngineDesk {
    pub(super) account_id: AccountId,
    pub(super) sender: UnboundedSender<LiveTeamsEvent>,
    pub(super) channels: Arc<Mutex<HashMap<AccountId, LiveCallChannel>>>,
}

impl EngineDesk {
    pub(super) async fn start(
        &self,
        starter: &CallEngineStarter,
        session: TeamsLibrarySession,
    ) -> Result<(), ProviderError> {
        let (commands, mut engine_events) = starter(session).await?;
        let (forward, forwarded) = unbounded_channel();
        self.channels
            .lock()
            .expect("call_channels lock")
            .insert(self.account_id.clone(), (commands, forwarded));
        let _ = self.sender.send(LiveTeamsEvent::CallEngineAttached {
            account_id: self.account_id.clone(),
        });
        let (sender, account_id) = (self.sender.clone(), self.account_id.clone());
        tokio::spawn(async move {
            while let Some(event) = engine_events.recv().await {
                let _ = forward.send(event.clone());
                let _ = sender.send(LiveTeamsEvent::Call {
                    account_id: account_id.clone(),
                    event,
                });
            }
        });
        Ok(())
    }

    /// A Personal engine that does not start takes nothing away: the page still has the
    /// **Call**s. So it is tried again and reported to the diagnostics only.
    pub(super) async fn start_personal(
        &self,
        starter: &CallEngineStarter,
        session: TeamsLibrarySession,
        pauses: &[Duration],
    ) {
        let mut pauses = pauses.iter();
        while let Err(err) = self.start(starter, session.clone()).await {
            use xbabel_core::diagnostics as diag;
            diag::record(diag::DiagnosticEvent {
                level: diag::DiagnosticLevel::Warn,
                subsystem: "calling",
                message: err.message,
                provider: Some("teams-personal".into()),
                account: None,
                code: Some("personal_call_engine_not_started".into()),
                host: None,
            });
            let Some(pause) = pauses.next() else {
                return;
            };
            tokio::time::sleep(*pause).await;
        }
    }
}

/// How the live app starts the engine of a Personal **Session**.
pub(super) fn personal_engine_starter() -> CallEngineStarter {
    Arc::new(|session| {
        Box::pin(async move {
            let (events, received) = unbounded_channel();
            let commands = xbabel_teams::personal_call::start_live_personal_call_bridge(
                session.session().clone(),
                events,
            )
            .await?;
            Ok((commands, received))
        })
    })
}

impl HubController {
    /// An engine is up. A Teams Org **Account** takes it at once, a Personal one when idle.
    pub(super) fn call_engine_attached(&mut self, account_id: AccountId) {
        if self.provider_of_account(&account_id) == ProviderKind::TeamsPersonal {
            self.waiting_call_engines.insert(account_id);
            self.take_waiting_call_engines();
            return;
        }
        if self.library_call_accounts.contains(&account_id) {
            return;
        }
        if let Some((commands, events)) = self.take_call_engine(&account_id) {
            self.library_call_accounts.insert(account_id.clone());
            self.attach_call_provider(Box::new(TeamsOrgLiveCallProvider::new(
                account_id, commands, events,
            )));
        }
    }

    /// Hands the **Call**s of an idle Personal **Account** from its page to its engine. During a
    /// page **Call** the swap would leave that **Call** without a way to hang up.
    pub(super) fn take_waiting_call_engines(&mut self) {
        let idle: Vec<AccountId> = self
            .waiting_call_engines
            .iter()
            .filter(|account_id| !self.account_call_busy(account_id))
            .cloned()
            .collect();
        for account_id in idle {
            self.waiting_call_engines.remove(&account_id);
            if let Some((commands, events)) = self.take_call_engine(&account_id) {
                self.library_call_accounts.insert(account_id.clone());
                self.attach_call_provider(Box::new(TeamsOrgLiveCallProvider::new_personal(
                    account_id, commands, events,
                )));
            }
        }
    }

    fn take_call_engine(&mut self, account_id: &AccountId) -> Option<LiveCallChannel> {
        self.live_teams_bridge
            .as_mut()
            .and_then(|bridge| bridge.take_call_channel(account_id))
    }

    pub(super) fn call_engine_reports(
        &mut self,
        account_id: AccountId,
        event: xbabel_core::CallEvent,
    ) {
        // Page and engine both hear a ring. The one that has the **Call**s shows it.
        if self.waiting_call_engines.contains(&account_id) {
            return;
        }
        if let Some(provider) = self
            .call_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &account_id)
        {
            let _ = provider.drain_call_events();
        }
        self.apply_call_event(account_id, event);
    }
}
