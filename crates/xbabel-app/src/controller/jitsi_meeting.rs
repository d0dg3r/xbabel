//! A Jitsi meeting joined natively as a **Call** (ADR-0031). The Jitsi `CallProvider`
//! lives under a reserved, Hub-owned `AccountId` that is not an **Account** in **Settings**.

use super::*;

/// A native Jitsi join that is not refused but waits: for a password or for the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JitsiJoinWait {
    /// The room is locked. `wrong` after a submitted password was refused.
    Password { wrong: bool },
    /// The room is not created yet; the **Hub** retries until the host has opened it.
    Host,
}

/// What the cockpit shows while a native Jitsi join waits, in the Hub's interface language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JitsiJoinPrompt {
    pub title: &'static str,
    /// A second line: the wrong password, or that the join starts by itself.
    pub hint: Option<&'static str>,
    /// A locked room: show the password field and the submit button.
    pub password_field: bool,
    pub submit_label: Option<&'static str>,
    pub cancel_label: &'static str,
}

/// Pause between native joins while the room waits for its host.
const HOST_RETRY_SECS: i64 = 5;

/// The reserved, Hub-owned `AccountId` of the Jitsi `CallProvider`.
pub fn jitsi_hub_account_id() -> AccountId {
    AccountId("hub:jitsi".into())
}

impl HubController {
    /// Saved «Jitsi immer in der MeetingStage öffnen». A fresh Hub reports off.
    pub fn hub_jitsi_always_meeting_stage(&self) -> bool {
        self.config.jitsi_always_meeting_stage
    }

    /// Saves «Jitsi immer in der MeetingStage öffnen». The value already saved writes nothing.
    pub fn set_hub_jitsi_always_meeting_stage(&mut self, enabled: bool) -> Result<(), StoreError> {
        if self.config.jitsi_always_meeting_stage == enabled {
            return Ok(());
        }
        self.config.jitsi_always_meeting_stage = enabled;
        self.persist_config()
    }

    /// The Jitsi `CallProvider` is attached, so a Jitsi link joins as a **Call**.
    pub(crate) fn jitsi_call_ready(&self) -> bool {
        let account_id = jitsi_hub_account_id();
        self.call_providers
            .iter()
            .any(|provider| provider.account_id() == &account_id)
    }

    /// Jitsi meeting → native **Call** via `CallProvider::join_meeting`.
    pub(crate) fn join_jitsi_meeting_as_call(
        &mut self,
        meeting_url: &str,
    ) -> Result<(), ProviderError> {
        self.join_jitsi(meeting_url, None)?;
        // A fresh join replaces whatever the last one waited for.
        self.jitsi_wait = None;
        self.jitsi_retry_at = None;
        Ok(())
    }

    /// The native join, with the room password for a locked room.
    fn join_jitsi(
        &mut self,
        meeting_url: &str,
        password: Option<&str>,
    ) -> Result<(), ProviderError> {
        if self.active_call_media() {
            return Err(ProviderError::new(match self.interface_language {
                InterfaceLanguage::German => "Aktiver Call blockiert den MeetingStage-Join",
                InterfaceLanguage::English => "An active Call blocks joining the MeetingStage",
            }));
        }
        let account_id = jitsi_hub_account_id();
        self.join_meeting_as_call_with(&account_id, |provider| match password {
            Some(password) => provider.join_meeting_with_password(meeting_url, password),
            None => provider.join_meeting(meeting_url),
        })?;
        self.jitsi_password_sent = password.is_some();
        Ok(())
    }

    /// The password for the locked room: retry the native join with it. Held in memory only.
    pub fn submit_jitsi_password(&mut self, password: &str) -> Result<(), ProviderError> {
        let Some(url) = self
            .jitsi_fallback
            .as_ref()
            .map(|stage| stage.link.url.clone())
        else {
            return Err(ProviderError::new(
                self.jitsi_password_without_meeting_message(),
            ));
        };
        self.join_jitsi(&url, Some(password))?;
        self.jitsi_wait = None;
        Ok(())
    }

    /// Apply what the Jitsi `CallProvider` reported since the last poll.
    pub fn poll_jitsi_call_events(&mut self) {
        let account_id = jitsi_hub_account_id();
        let Some(provider) = self
            .call_providers
            .iter_mut()
            .find(|provider| provider.account_id() == &account_id)
        else {
            return;
        };
        for event in provider.drain_call_events() {
            if event == xbabel_core::CallEvent::State(CallState::Connected) {
                // The host is there, or the password was right: nothing waits any more.
                self.jitsi_wait = None;
                self.jitsi_retry_at = None;
            }
            self.apply_call_event(account_id.clone(), event);
        }
    }

    /// The native Jitsi join waiting for the password or the host, if any.
    pub fn jitsi_join_wait(&self) -> Option<JitsiJoinWait> {
        self.jitsi_wait.clone()
    }

    /// The cockpit's password field or waiting state, if a native Jitsi join waits.
    pub fn jitsi_join_prompt(&self) -> Option<JitsiJoinPrompt> {
        let cancel_label = self.jitsi_join_cancel_label();
        Some(match self.jitsi_wait.as_ref()? {
            JitsiJoinWait::Password { wrong } => JitsiJoinPrompt {
                title: self.jitsi_password_title(),
                hint: wrong.then(|| self.jitsi_password_wrong_hint()),
                password_field: true,
                submit_label: Some(self.jitsi_password_submit_label()),
                cancel_label,
            },
            JitsiJoinWait::Host => JitsiJoinPrompt {
                title: self.jitsi_waiting_for_host_title(),
                hint: Some(self.jitsi_waiting_for_host_hint()),
                password_field: false,
                submit_label: None,
                cancel_label,
            },
        })
    }

    /// Every shell tick: while the room waits for its host, join again every few seconds.
    /// The first tick after a refusal starts the clock.
    pub fn retry_jitsi_waiting(&mut self, now_epoch_secs: i64) {
        if self.jitsi_wait != Some(JitsiJoinWait::Host) || self.jitsi_join_in_flight() {
            return;
        }
        let Some(retry_at) = self.jitsi_retry_at else {
            self.jitsi_retry_at = Some(now_epoch_secs + HOST_RETRY_SECS);
            return;
        };
        if now_epoch_secs < retry_at {
            return;
        }
        self.jitsi_retry_at = None;
        let url = self
            .jitsi_fallback
            .as_ref()
            .map(|stage| stage.link.url.clone())
            .unwrap_or_default();
        // A failed retry (another **Call** started meanwhile) waits and tries again.
        let _ = self.join_jitsi(&url, None);
    }

    /// The Jitsi provider is dialing or in the **Call**.
    fn jitsi_join_in_flight(&self) -> bool {
        let account_id = jitsi_hub_account_id();
        self.call_providers.iter().any(|provider| {
            provider.account_id() == &account_id
                && matches!(
                    provider.call_state(),
                    Some(CallState::Dialing | CallState::Connected)
                )
        })
    }

    /// The user gives up the waiting join: no live **Call** and no **MeetingStage** remain.
    pub fn cancel_jitsi_join(&mut self) {
        let account_id = jitsi_hub_account_id();
        if self.jitsi_join_in_flight()
            && let Ok(provider) = self.call_provider_mut(&account_id)
        {
            let _ = provider.hangup();
        }
        self.end_call(&account_id);
        self.jitsi_wait = None;
        self.jitsi_retry_at = None;
        self.jitsi_fallback = None;
        self.jitsi_password_sent = false;
    }

    /// A refusal from the Provider: a locked room asks for its password; any other falls back.
    pub(crate) fn on_meeting_refused(
        &mut self,
        account_id: &AccountId,
        refusal: &xbabel_core::MeetingRefusal,
    ) {
        use xbabel_core::MeetingRefusal;
        let wait = match refusal {
            MeetingRefusal::PasswordRequired => JitsiJoinWait::Password {
                wrong: self.jitsi_password_sent,
            },
            MeetingRefusal::WaitingForHost => JitsiJoinWait::Host,
            other => return self.fall_back_to_meeting_stage(account_id, other),
        };
        self.end_call(account_id);
        // The cockpit shows the wait; open Calls once, not again on every retry.
        if self.jitsi_wait.replace(wait).is_none() && self.section != HubSection::Calls {
            self.set_section(HubSection::Calls);
        }
    }

    /// The native **Call** was refused: end it and open the same meeting in the **MeetingStage**.
    pub(crate) fn fall_back_to_meeting_stage(
        &mut self,
        account_id: &AccountId,
        refusal: &xbabel_core::MeetingRefusal,
    ) {
        self.end_call(account_id);
        let Some(stage) = self.jitsi_fallback.take() else {
            return;
        };
        let opened =
            self.stage
                .open_stage_in_context(&stage.account_id, stage.context, &stage.link, None);
        self.meeting_notice = Some(match opened {
            Ok(()) => {
                self.active_stage = Some(stage);
                self.meeting_fallback_notice(refusal)
            }
            // The **MeetingStage** stays inactive; the shell shows why.
            Err(err) => err.message,
        });
    }

    /// The fallback notice for the shell, once.
    pub fn take_meeting_notice(&mut self) -> Option<String> {
        self.meeting_notice.take()
    }
}
