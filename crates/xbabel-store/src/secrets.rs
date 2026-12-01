//! Native OS-keyring implementation of `SecretStore`.

use xbabel_core::{ProviderError, SecretStore};

const KEYRING_SERVICE: &str = "xbabel";

/// Native OS keyring (`Secret Service` on Linux, Keychain on macOS, Credential Manager on Windows).
#[derive(Debug, Default)]
pub struct OsKeyringSecretStore;

impl SecretStore for OsKeyringSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, ProviderError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|err| ProviderError::new(format!("keyring entry failed: {err}")))?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(err) => Err(ProviderError::new(format!("keyring read failed: {err}"))),
        }
    }

    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), ProviderError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|err| ProviderError::new(format!("keyring entry failed: {err}")))?;
        entry
            .set_password(value)
            .map_err(|err| ProviderError::new(format!("keyring write failed: {err}")))
    }

    fn delete_secret(&mut self, key: &str) -> Result<(), ProviderError> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, key)
            .map_err(|err| ProviderError::new(format!("keyring entry failed: {err}")))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(err) => Err(ProviderError::new(format!("keyring delete failed: {err}"))),
        }
    }
}
