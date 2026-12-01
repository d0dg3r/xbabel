//! `SecretStore` contract and the in-memory test double.
//! OS keyring access stays in `xbabel-store`.

use crate::ProviderError;
use std::collections::HashMap;

pub trait SecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, ProviderError>;
    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), ProviderError>;
    fn delete_secret(&mut self, key: &str) -> Result<(), ProviderError>;
}

/// Deterministic in-memory `SecretStore` for unit and integration tests.
#[derive(Debug, Default)]
pub struct InMemorySecretStore {
    entries: HashMap<String, String>,
}

impl SecretStore for InMemorySecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, ProviderError> {
        Ok(self.entries.get(key).cloned())
    }

    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), ProviderError> {
        self.entries.insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn delete_secret(&mut self, key: &str) -> Result<(), ProviderError> {
        self.entries.remove(key);
        Ok(())
    }
}
