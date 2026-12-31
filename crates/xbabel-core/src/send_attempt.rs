//! One message on its way out, and every try to get it there (hub-upstream-ui-ports 26).

use std::hash::{BuildHasher, Hasher, RandomState};

/// Teams takes and gives back ids of this length.
const ID_LENGTH: usize = 19;

/// The id the **Hub** gives a message it sends, the same for each try. With it a **Provider**
/// finds out whether an earlier try arrived although its answer got lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendAttempt {
    message_id: String,
    again: bool,
}

impl SendAttempt {
    /// The first try of a new message.
    pub fn first() -> Self {
        // Every `RandomState` has other keys. Two decimal `u32` joined is what Teams web sends.
        let random = || RandomState::new().build_hasher().finish() as u32;
        let mut message_id = format!("{}{}", random(), random());
        message_id.truncate(ID_LENGTH);
        Self {
            message_id,
            again: false,
        }
    }

    /// The next try of the same message.
    pub fn again(&self) -> Self {
        Self {
            message_id: self.message_id.clone(),
            again: true,
        }
    }

    pub fn message_id(&self) -> &str {
        &self.message_id
    }

    /// Whether an earlier try may have arrived.
    pub fn is_retry(&self) -> bool {
        self.again
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_message_has_its_own_id_and_a_retry_keeps_it() {
        let (one, other) = (SendAttempt::first(), SendAttempt::first());
        assert_ne!(one.message_id(), other.message_id());
        assert!(one.message_id().bytes().all(|byte| byte.is_ascii_digit()));
        assert!((2..=ID_LENGTH).contains(&one.message_id().len()));
        assert!(!one.is_retry());

        let retry = one.again();
        assert!(retry.is_retry());
        assert_eq!(retry.message_id(), one.message_id());
        assert_eq!(retry.again(), retry);
    }
}
