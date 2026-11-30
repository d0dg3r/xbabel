//! Native OS-keyring seam (`SecretStore`) with an in-memory test implementation.

use crate::StoreError;
use std::collections::HashMap;

const KEYRING_SERVICE: &str = "xbabel";

pub trait SecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, StoreError>;
    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), StoreError>;
    fn delete_secret(&mut self, key: &str) -> Result<(), StoreError>;
}

/// Deterministic in-memory `SecretStore` for unit and integration tests.
#[derive(Debug, Default)]
pub struct InMemorySecretStore {
    entries: HashMap<String, String>,
}

impl SecretStore for InMemorySecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self.entries.get(key).cloned())
    }

    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), StoreError> {
        self.entries.insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn delete_secret(&mut self, key: &str) -> Result<(), StoreError> {
        self.entries.remove(key);
        Ok(())
    }
}

/// Native OS keyring implementation (`Secret Service` on Linux, Keychain on macOS, Credential Manager on Windows).
#[derive(Debug, Default)]
pub struct OsKeyringSecretStore;

impl SecretStore for OsKeyringSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, StoreError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|err| StoreError::new(format!("keyring entry failed: {err}")))?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(StoreError::new(format!("keyring read failed: {err}"))),
        }
    }

    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), StoreError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|err| StoreError::new(format!("keyring entry failed: {err}")))?;
        entry
            .set_password(value)
            .map_err(|err| StoreError::new(format!("keyring write failed: {err}")))
    }

    fn delete_secret(&mut self, key: &str) -> Result<(), StoreError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|err| StoreError::new(format!("keyring entry failed: {err}")))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(StoreError::new(format!("keyring delete failed: {err}"))),
        }
    }
}
