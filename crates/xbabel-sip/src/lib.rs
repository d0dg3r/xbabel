//! SIP softphone adapter seam (ADR-0008). Live `rvoip-sip` wiring lands in later tickets;
//! this crate owns secret keys, a fake registrar, and a fake `CallProvider` for Hub tests.

use std::collections::HashMap;
use xbabel_core::{
    AccountId, CallProvider, CallState, ProviderError, SessionHealth, SipEndpointConfig,
};

pub fn sip_secret_key(account_id: &AccountId, endpoint_id: &str) -> String {
    format!("sip:{}:{}", account_id.0, endpoint_id)
}

/// Minimal registrar seam so Hub tests never need a live PBX.
pub trait SipRegistrar {
    fn register(
        &mut self,
        endpoint: &SipEndpointConfig,
        password: &str,
    ) -> Result<(), ProviderError>;
    fn unregister(&mut self, endpoint_id: &str) -> Result<(), ProviderError>;
    fn health(&self, endpoint_id: &str) -> Option<SessionHealth>;
}

#[derive(Debug, Default)]
pub struct FakeSipRegistrar {
    health: HashMap<String, SessionHealth>,
    pub last_password: HashMap<String, String>,
}

impl SipRegistrar for FakeSipRegistrar {
    fn register(
        &mut self,
        endpoint: &SipEndpointConfig,
        password: &str,
    ) -> Result<(), ProviderError> {
        if endpoint.registrar.trim().is_empty() || endpoint.username.trim().is_empty() {
            return Err(ProviderError::new(
                "SIP registrar und username sind Pflicht",
            ));
        }
        if password.is_empty() {
            return Err(ProviderError::new("SIP password fehlt"));
        }
        self.last_password
            .insert(endpoint.id.clone(), password.to_string());
        self.health
            .insert(endpoint.id.clone(), SessionHealth::Connected);
        Ok(())
    }

    fn unregister(&mut self, endpoint_id: &str) -> Result<(), ProviderError> {
        self.health
            .insert(endpoint_id.to_string(), SessionHealth::Offline);
        Ok(())
    }

    fn health(&self, endpoint_id: &str) -> Option<SessionHealth> {
        self.health.get(endpoint_id).copied()
    }
}

/// In-memory SIP `CallProvider` for Hub tests (no RTP / no live PBX).
#[derive(Debug)]
pub struct FakeSipCallProvider {
    pub account_id: AccountId,
    pub state: Option<CallState>,
    pub muted: bool,
    pub last_target: Option<String>,
}

impl FakeSipCallProvider {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            state: None,
            muted: false,
            last_target: None,
        }
    }

    pub fn ring_incoming(&mut self) {
        self.state = Some(CallState::RingingIncoming);
    }
}

impl CallProvider for FakeSipCallProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn place_call(&mut self, target: &str) -> Result<(), ProviderError> {
        if target.trim().is_empty() {
            return Err(ProviderError::new("SIP-Ziel fehlt"));
        }
        self.last_target = Some(target.to_string());
        self.state = Some(CallState::Dialing);
        // Fake answers immediately as Connected for Hub place_call flow.
        self.state = Some(CallState::Connected);
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Connected);
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        self.muted = false;
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.muted = muted;
        Ok(())
    }
}
