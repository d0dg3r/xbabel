//! Shared Chromium profile partition used by `MeetingStage` and Teams sessions.

use std::path::{Path, PathBuf};

use crate::{AccountId, ContextKind};

/// Resolves a filesystem-safe profile partition name per Teams account or Work/Personal context.
pub fn stage_partition_name(account_id: &AccountId, context: ContextKind) -> String {
    let raw = account_id.0.trim();
    if raw.starts_with("teams:") {
        let sanitized: String = raw
            .chars()
            .map(|ch| match ch {
                'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => ch.to_ascii_lowercase(),
                _ => '-',
            })
            .collect();
        return sanitized.trim_matches('-').to_string();
    }

    match context {
        ContextKind::Work => String::from("work"),
        ContextKind::Personal => String::from("personal"),
    }
}

/// Returns `<profiles_root>/stage/<partition>` for an isolated Chromium `--user-data-dir`.
pub fn stage_profile_dir(
    profiles_root: &Path,
    account_id: &AccountId,
    context: ContextKind,
) -> PathBuf {
    profiles_root
        .join("stage")
        .join(stage_partition_name(account_id, context))
}
