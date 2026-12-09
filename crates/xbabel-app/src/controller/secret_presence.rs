use std::cell::RefCell;

use super::*;

/// The Hub's keyring, with a memory of which keys hold a non-empty secret.
///
/// The OS keyring answers each read over D-Bus, tens of milliseconds in a debug
/// build. The Settings account detail asks whether an **Account** can sign in
/// again on every frame, so that question must not reach the keyring each time.
/// Every keyring write of the Hub passes through here, so the memory follows it.
/// Only presence is remembered; secret values are read from the keyring each time.
/// It also counts the writes per key, so a caller can tell whether anyone wrote a key since.
pub(crate) struct PresenceCachedSecrets {
    inner: Box<dyn SecretStore>,
    present: RefCell<HashMap<String, bool>>,
    writes: HashMap<String, u64>,
}

impl PresenceCachedSecrets {
    pub(crate) fn new(inner: Box<dyn SecretStore>) -> Self {
        Self {
            inner,
            present: RefCell::new(HashMap::new()),
            writes: HashMap::new(),
        }
    }

    /// How often the **Hub** wrote or deleted `key` in this run, failed attempts included.
    pub(crate) fn writes_to(&self, key: &str) -> u64 {
        self.writes.get(key).copied().unwrap_or(0)
    }

    /// Whether `key` holds a non-empty secret; reads the keyring once per key.
    /// A failed read is not remembered and counts as absent.
    pub(crate) fn is_present(&self, key: &str) -> bool {
        if let Some(present) = self.present.borrow().get(key) {
            return *present;
        }
        let Ok(value) = self.inner.get_secret(key) else {
            return false;
        };
        let present = value.is_some_and(|value| !value.is_empty());
        self.present.borrow_mut().insert(key.to_string(), present);
        present
    }
}

impl SecretStore for PresenceCachedSecrets {
    fn get_secret(&self, key: &str) -> Result<Option<String>, ProviderError> {
        let value = self.inner.get_secret(key)?;
        let present = value.as_ref().is_some_and(|value| !value.is_empty());
        self.present.borrow_mut().insert(key.to_string(), present);
        Ok(value)
    }

    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), ProviderError> {
        *self.writes.entry(key.to_string()).or_default() += 1;
        self.present.get_mut().remove(key);
        self.inner.set_secret(key, value)?;
        self.present
            .get_mut()
            .insert(key.to_string(), !value.is_empty());
        Ok(())
    }

    fn delete_secret(&mut self, key: &str) -> Result<(), ProviderError> {
        *self.writes.entry(key.to_string()).or_default() += 1;
        self.present.get_mut().remove(key);
        self.inner.delete_secret(key)?;
        self.present.get_mut().insert(key.to_string(), false);
        Ok(())
    }
}
