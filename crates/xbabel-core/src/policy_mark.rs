//! What a **Provider** says about a message that a rule stopped or warns about.

/// The rule behind a [`PolicyMark`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PolicyRule {
    /// A rule of the organisation, such as data loss prevention.
    Organization,
    HarmfulContent,
    FileType,
    HarmfulLink,
    Phishing,
}

/// The mark on one message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PolicyMark {
    pub rule: PolicyRule,
    /// Nobody but the sender may read the message. Without it the mark only warns.
    pub blocked: bool,
}
