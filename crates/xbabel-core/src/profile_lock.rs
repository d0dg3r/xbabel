//! One Chromium `--user-data-dir` partition may be held by a single launcher.

use std::collections::HashSet;

use crate::ProviderError;

/// Coordinates `TeamsSessionManager` and `ChromiumStageController` so they do not
/// start two Chromium processes against the same profile partition.
#[derive(Debug, Default)]
pub struct ChromiumProfileLock {
    held: HashSet<String>,
}

impl ChromiumProfileLock {
    pub fn try_acquire(&mut self, partition: &str) -> Result<(), ProviderError> {
        if !self.held.insert(partition.to_string()) {
            return Err(ProviderError::new(format!(
                "Chromium-Profil '{partition}' ist bereits geöffnet"
            )));
        }
        Ok(())
    }

    pub fn release(&mut self, partition: &str) {
        self.held.remove(partition);
    }

    pub fn holds(&self, partition: &str) -> bool {
        self.held.contains(partition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_acquire_of_the_same_partition_fails_until_release() {
        let mut lock = ChromiumProfileLock::default();
        lock.try_acquire("teams-org-1").expect("first");
        let err = lock.try_acquire("teams-org-1").expect_err("busy");
        assert!(err.message.contains("teams-org-1"));
        assert!(err.message.contains("bereits"));
        lock.try_acquire("teams-personal-2")
            .expect("other partition");
        lock.release("teams-org-1");
        lock.try_acquire("teams-org-1").expect("after release");
    }
}
