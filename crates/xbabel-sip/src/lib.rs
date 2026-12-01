//! SIP softphone adapter seam (ADR-0008). Live `rvoip-sip` wiring lands in later tickets;
//! this crate owns secret keys and a fake registrar for Hub tests.

use std::collections::HashMap;
use xbabel_core::{
    AccountId, ProviderError, SessionHealth, SipEndpointConfig,
};

pub fn sip_secret_key(account_id: &AccountId, endpoint_id: &str) -> String {
    format!("sip:{}:{}", account_id.0, endpoint_id)
}

/// Minimal registrar seam so Hub tests never need a live PBX.
pub trait SipRegistrar {
    fn register(&mut self, endpoint: &SipEndpointConfig, password: &str) -> Result<(), ProviderError>;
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
            return Err(ProviderError::new("SIP registrar und username sind Pflicht"));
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
