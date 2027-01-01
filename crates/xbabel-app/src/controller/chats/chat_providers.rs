use super::*;
use crate::controller::LiveTeamsEvent;
use xbabel_core::ResultWaker;

impl HubController {
    pub fn account_display_name(&self, account_id: &AccountId) -> String {
        // The reserved Jitsi account is Hub-owned, not an **Account** in **Settings**.
        if account_id == &jitsi_hub_account_id() {
            return self.jitsi_account_name().into();
        }
        self.config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.display_name.clone())
            .unwrap_or_else(|| account_id.0.clone())
    }

    pub fn note_live_session(&mut self, account_id: AccountId, port: u16) {
        if self.session_use(&account_id) == SessionUse::Down {
            self.call
                .session_use
                .insert(account_id.clone(), SessionUse::TeamsClient);
        }
        self.live_ports.insert(account_id.clone(), port);
        self.attach_live_teams_providers(&account_id, port);
    }

    /// Org Conversation list from the library Provider (page bridge is not a source).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_org_library_chat(
        &mut self,
        provider: xbabel_teams::org_chat::TeamsOrgLibraryChat,
    ) {
        let account_id = provider.account_id().clone();
        self.library_chat_accounts.insert(account_id);
        self.attach_chat_provider(Box::new(provider));
    }

    /// Replace an Offline live-attach stub with library-fetched Org listings (fake transport OK).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn apply_org_library_chat(
        &mut self,
        mut provider: xbabel_teams::org_chat::TeamsOrgLibraryChat,
    ) {
        if let Some(publisher) = provider.take_presence_publisher() {
            self.attach_publishing_org_presence(provider.account_id().clone(), publisher);
        }
        self.attach_org_library_chat(provider);
    }

    /// Replace an Offline live-attach stub with library-fetched Personal listings.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn apply_personal_library_chat(
        &mut self,
        provider: xbabel_teams::personal_chat::TeamsPersonalLibraryChat,
    ) {
        // Rows and the own Account read the same `getpresence` answers.
        self.attach_personal_library_presence(provider.presence());
        self.attach_personal_library_chat(provider);
    }

    /// Org Presence from the library Provider (page bridge is not a source).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_org_library_presence(
        &mut self,
        provider: xbabel_teams::org_presence::TeamsOrgLibraryPresence,
    ) {
        let account_id = provider.account_id().clone();
        self.library_presence_accounts.insert(account_id);
        self.attach_presence_provider(Box::new(provider));
    }

    /// The live Org Session can publish Presence (ADR-0027). Its own value is read in the
    /// background; the tick takes it.
    fn attach_publishing_org_presence(
        &mut self,
        account_id: AccountId,
        publisher: xbabel_teams::org_presence::OrgPresencePublisher,
    ) {
        let mut presence =
            xbabel_teams::org_presence::TeamsOrgLibraryPresence::awaiting_own_presence(account_id)
                .with_publisher(publisher);
        presence.begin_own_presence_read();
        self.attach_org_library_presence(presence);
    }

    /// Every tick: the own **Presence** reads that finished in the background since the last
    /// tick. `true` when one finished. Never waits for Teams.
    pub(crate) fn take_own_presence_reads(&mut self) -> bool {
        let mut finished = false;
        for provider in &mut self.presence_providers {
            finished |= provider.take_own_presence();
        }
        finished
    }

    /// Org Call surface from the library Provider (fake transport in Hub tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_org_library_call<T: xbabel_teams::org_call::OrgCallTransport + 'static>(
        &mut self,
        provider: xbabel_teams::org_call::TeamsOrgLibraryCall<T>,
    ) {
        let account_id = provider.account_id().clone();
        self.library_call_accounts.insert(account_id);
        self.attach_call_provider(Box::new(provider));
    }

    /// Personal Chat from the library Provider (page bridge is not a source).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_personal_library_chat(
        &mut self,
        provider: xbabel_teams::personal_chat::TeamsPersonalLibraryChat,
    ) {
        let account_id = provider.account_id().clone();
        self.library_chat_accounts.insert(account_id);
        self.attach_chat_provider(Box::new(provider));
    }

    /// Personal Presence gate from the library Provider (fails open; no page-bridge substitute).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_personal_library_presence(
        &mut self,
        provider: xbabel_teams::personal_chat::TeamsPersonalLibraryPresence,
    ) {
        let account_id = provider.account_id().clone();
        self.library_presence_accounts.insert(account_id);
        self.attach_presence_provider(Box::new(provider));
    }

    /// Personal Call from the library Provider (gate without a transport, fake transport in Hub tests).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_personal_library_call<
        T: xbabel_teams::personal_call::PersonalCallTransport + 'static,
    >(
        &mut self,
        provider: xbabel_teams::personal_call::TeamsPersonalLibraryCall<T>,
    ) {
        let account_id = provider.account_id().clone();
        self.library_call_accounts.insert(account_id);
        self.attach_call_provider(Box::new(provider));
    }

    /// A running Teams Session attaches the library Provider for owned surfaces.
    /// The page bridge is not a source and not a fallback (ADR-0018).
    fn attach_live_teams_providers(&mut self, account_id: &AccountId, port: u16) {
        if self.teams_runtime.is_none() && self.live_teams_bridge.is_none() {
            return;
        }
        let Some(spec) = self
            .teams_session_specs()
            .into_iter()
            .find(|spec| &spec.account_id == account_id)
        else {
            return;
        };
        match spec.kind {
            TeamsAccountKind::Org => {
                if !self.library_chat_accounts.contains(account_id) {
                    // Offline until Hub applies library-fetched listings (no empty Connected stub).
                    self.attach_org_library_chat(
                        xbabel_teams::org_chat::TeamsOrgLibraryChat::awaiting_listings(
                            account_id.clone(),
                        ),
                    );
                }
                if !self.library_presence_accounts.contains(account_id) {
                    self.attach_org_library_presence(
                        xbabel_teams::org_presence::TeamsOrgLibraryPresence::connected(
                            account_id.clone(),
                            PresenceStatus::Offline,
                        ),
                    );
                }
                // Org Call waits for `attach_org_library_call` with a real transport.
                // UnconnectedOrgCallTransport is not installed as a pretend-live stub.
            }
            TeamsAccountKind::Personal => {
                if !self.library_chat_accounts.contains(account_id) {
                    self.attach_personal_library_chat(
                        xbabel_teams::personal_chat::TeamsPersonalLibraryChat::awaiting_listings(
                            account_id.clone(),
                        ),
                    );
                }
                if !self.library_presence_accounts.contains(account_id) {
                    self.attach_personal_library_presence(
                        xbabel_teams::personal_chat::TeamsPersonalLibraryPresence::new(
                            account_id.clone(),
                        ),
                    );
                }
                if !self.library_call_accounts.contains(account_id) {
                    self.attach_personal_library_call(
                        xbabel_teams::personal_chat::TeamsPersonalLibraryCall::new(
                            account_id.clone(),
                        ),
                    );
                }
            }
        }
        if let Some(bridge) = self.live_teams_bridge.as_mut()
            && port > 0
        {
            bridge.attach_session(&spec, port);
        }
    }

    pub fn teams_session_specs(&self) -> Vec<TeamsSessionSpec> {
        self.config
            .accounts
            .iter()
            .filter_map(|account| {
                let kind = match account.provider {
                    ProviderKind::TeamsOrg => TeamsAccountKind::Org,
                    ProviderKind::TeamsPersonal => TeamsAccountKind::Personal,
                    _ => return None,
                };
                Some(TeamsSessionSpec {
                    account_id: account.id.clone(),
                    context: account.context,
                    kind,
                    partition_name: stage_partition_name(&account.id, account.context),
                })
            })
            .collect()
    }

    /// Attaches a **Provider** that answers on the UI side without blocking (Teams, fixtures).
    pub fn attach_chat_provider(&mut self, mut provider: Box<dyn ChatProvider>) {
        let account_id = provider.account_id().clone();
        self.detach_chat_provider(&account_id);
        provider.set_result_waker(self.chat_result_waker(&account_id));
        self.chat_providers.push(provider);
        self.restart_history_loads(&account_id);
    }

    /// Take the **Account**'s chat **Provider** out of use, replaced or gone with its
    /// **Session**. What it was asked to do still finishes: with actions running it stays,
    /// only to be asked for their results, until all have answered.
    pub(in crate::controller) fn detach_chat_provider(&mut self, account_id: &AccountId) {
        if let Some(at) = self
            .chat_providers
            .iter()
            .position(|existing| existing.account_id() == account_id)
        {
            let detached = self.chat_providers.remove(at);
            // Dropping it would lose the results, and a send would stay «sending» for good.
            if self.has_unfinished_chat_actions(account_id) {
                self.retired_chat_providers.push(detached);
            }
        }
        self.blocking_chat_reads.remove(account_id);
    }

    /// A removed **Account** takes its chat work with it, so no worker of it survives.
    pub(in crate::controller) fn purge_chat_work(&mut self, account_id: &AccountId) {
        self.chat_providers
            .retain(|provider| provider.account_id() != account_id);
        self.retired_chat_providers
            .retain(|provider| provider.account_id() != account_id);
        self.blocking_chat_reads.remove(account_id);
        self.purge_pending_sends(account_id);
        self.purge_open_actions(account_id);
        self.purge_open_history(account_id);
        self.purge_message_actions(account_id);
        self.purge_read_receipts(account_id);
        self.purge_message_reminders(account_id);
        self.opened_unlisted
            .retain(|(account, _)| account != account_id);
        self.live_typing_hints
            .retain(|(account, _), _| account != account_id);
    }

    /// Wakes the **Hub** window through the live event channel once a result of `account_id`
    /// is ready; wakes nobody without a live bridge (the tick still takes results).
    fn chat_result_waker(&self, account_id: &AccountId) -> ResultWaker {
        let Some(sender) = self
            .live_teams_bridge
            .as_ref()
            .and_then(|bridge| bridge.live_event_sender())
        else {
            return ResultWaker::default();
        };
        let account_id = account_id.clone();
        ResultWaker::new(move || {
            let _ = sender.send(LiveTeamsEvent::ChatResultReady {
                account_id: account_id.clone(),
            });
        })
    }

    /// Hand every attached **Provider** a waker on the live bridge just set.
    pub(in crate::controller) fn hand_chat_result_wakers(&mut self) {
        let wakers: Vec<ResultWaker> = self
            .chat_providers
            .iter()
            .map(|provider| self.chat_result_waker(provider.account_id()))
            .collect();
        for (provider, waker) in self.chat_providers.iter_mut().zip(wakers) {
            provider.set_result_waker(waker);
        }
    }

    /// A wake from a chat **Provider**: take every finished action, background load and inbox
    /// refresh now, without waiting for the tick. An inbox refresh applies at the local hour of
    /// the last tick; before the first tick it waits for it. `true` when the **Hub** changed.
    pub(crate) fn take_chat_results(&mut self) -> bool {
        let actions = self.poll_chat_actions();
        let history = self.poll_open_history();
        let inbox = self
            .last_tick_local_hour
            .is_some_and(|hour| self.apply_background_inbox_refresh(hour));
        actions || history || inbox
    }

    /// Attaches a blocking **Provider** (Slack, Matrix, Nextcloud Talk, IPC plugin) behind its
    /// own worker (ADR-0038). Only a **Provider** that can move to another OS worker fits.
    pub fn attach_blocking_chat_provider(&mut self, provider: Box<dyn ChatProvider + Send>) {
        let account_id = provider.account_id().clone();
        let worker = BlockingProviderWorker::start(provider);
        let reads = worker.reads();
        self.attach_chat_provider(Box::new(worker));
        self.blocking_chat_reads.insert(account_id, reads);
    }

    /// A wrapped, enabled **Account** has not brought its first **Conversation** list yet.
    pub(super) fn first_chat_list_loading(&self) -> bool {
        self.blocking_chat_reads.iter().any(|(account_id, reads)| {
            !self.chat_account_disabled(account_id) && reads.list_loading()
        })
    }

    /// `None` without a chat **Provider**, and while a wrapped **Account**'s health is unknown.
    #[allow(dead_code)]
    pub fn chat_provider_health(&self, account_id: &AccountId) -> Option<SessionHealth> {
        if let Some(reads) = self.blocking_chat_reads.get(account_id) {
            return self
                .observed_health
                .get(account_id)
                .copied()
                .or(reads.health());
        }
        self.chat_providers
            .iter()
            .find(|p| p.account_id() == account_id)
            .map(|p| {
                self.observed_health
                    .get(account_id)
                    .copied()
                    .unwrap_or_else(|| p.session_health())
            })
    }

    pub fn has_chat_provider(&self, account_id: &AccountId) -> bool {
        self.chat_providers
            .iter()
            .any(|p| p.account_id() == account_id)
    }

    #[cfg(test)]
    pub fn list_from_chat_provider(
        &self,
        account_id: &AccountId,
    ) -> Result<Vec<ConversationSummary>, String> {
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .ok_or_else(|| {
                crate::controller::interface_language::chat_provider_missing(
                    self.interface_language,
                )
                .to_string()
            })
            .and_then(|provider| provider.list_conversations().map_err(|err| err.message))
    }

    #[cfg(test)]
    pub fn has_call_provider(&self, account_id: &AccountId) -> bool {
        self.call_providers
            .iter()
            .any(|provider| provider.account_id() == account_id)
    }

    #[cfg(test)]
    pub fn has_presence_provider(&self, account_id: &AccountId) -> bool {
        self.presence_providers
            .iter()
            .any(|provider| provider.account_id() == account_id)
    }

    #[cfg(test)]
    pub fn presence_from_provider(
        &self,
        account_id: &AccountId,
    ) -> Result<PresenceStatus, ProviderError> {
        self.presence_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .ok_or_else(|| ProviderError::new("Kein Presence-Provider"))
            .and_then(|provider| provider.current_presence())
    }

    pub fn attach_call_provider(&mut self, provider: Box<dyn CallProvider>) {
        let account_id = provider.account_id().clone();
        self.call_providers
            .retain(|existing| existing.account_id() != &account_id);
        self.call_providers.push(provider);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attach_presence_provider(&mut self, provider: Box<dyn PresenceProvider>) {
        let account_id = provider.account_id().clone();
        self.presence_providers
            .retain(|existing| existing.account_id() != &account_id);
        self.presence_providers.push(provider);
    }
}
