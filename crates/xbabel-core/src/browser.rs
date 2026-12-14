//! Shared Chromium profile partition used by `MeetingStage` and Teams sessions.

use std::path::{Path, PathBuf};

use crate::{AccountId, ContextKind, MeetingLink, MeetingPlatform, host_from_http_url};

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
    stage_profile_dir_for_partition(profiles_root, &stage_partition_name(account_id, context))
}

/// Returns `<profiles_root>/stage/<partition>` for a pre-resolved partition name.
pub fn stage_profile_dir_for_partition(profiles_root: &Path, partition: &str) -> PathBuf {
    profiles_root.join("stage").join(partition)
}

fn sanitize_partition_token(raw: &str) -> String {
    raw.chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => ch.to_ascii_lowercase(),
            _ => '-',
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

/// Stable partition for a configured Talk **Account** base URL (scheme + host, ADR-0012).
pub fn stage_talk_partition_from_base_url(base_url: &str) -> String {
    let host = host_from_http_url(base_url).unwrap_or_else(|| "unknown".into());
    format!("talk-{}", sanitize_partition_token(&host))
}

/// Resolves the Chromium profile partition for an embedded `MeetingStage` join. A partition
/// belongs to one site (audit B2): only a Teams meeting on a Teams host shares the
/// **Account**'s partition, and a Talk link uses the Talk **Account**'s partition only on its
/// own host. No site partition starts with `teams`.
pub fn meeting_stage_partition(
    account_id: &AccountId,
    context: ContextKind,
    link: &MeetingLink,
    talk_base_url: Option<&str>,
) -> String {
    let host = host_from_http_url(&link.url).unwrap_or_else(|| "unknown".into());
    let site = |prefix: &str| format!("{prefix}-{}", sanitize_partition_token(&host));
    match link.platform {
        MeetingPlatform::Teams
            if crate::detect_meeting_platform(&link.url) == Some(MeetingPlatform::Teams) =>
        {
            stage_partition_name(account_id, context)
        }
        MeetingPlatform::NextcloudTalk => match talk_base_url
            .filter(|url| !url.trim().is_empty())
            .filter(|url| host_from_http_url(url).as_deref() == Some(host.as_str()))
        {
            Some(base) => stage_talk_partition_from_base_url(base),
            None => site("talk"),
        },
        MeetingPlatform::BigBlueButton => site("bbb"),
        MeetingPlatform::Jitsi => site("jitsi"),
        MeetingPlatform::GoogleMeet => site("meet"),
        MeetingPlatform::Zoom => site("zoom"),
        _ => site("web"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MeetingLink, MeetingPlatform};

    #[test]
    fn talk_meeting_partition_uses_stable_host_from_join_url() {
        let partition = meeting_stage_partition(
            &AccountId("talk-1".into()),
            ContextKind::Work,
            &MeetingLink {
                platform: MeetingPlatform::NextcloudTalk,
                url: "https://cloud.work.lan/apps/spreed/?call=abc".into(),
            },
            None,
        );
        assert_eq!(partition, "talk-cloud-work-lan");
    }

    #[test]
    fn talk_meeting_partition_keeps_a_foreign_join_host_out_of_the_talk_login() {
        let partition = meeting_stage_partition(
            &AccountId("talk-1".into()),
            ContextKind::Work,
            &MeetingLink {
                platform: MeetingPlatform::NextcloudTalk,
                url: "https://proxy.example.org/apps/spreed/?call=x".into(),
            },
            Some("https://cloud.work.lan/nextcloud"),
        );
        // Audit B2: another host never gets the configured Talk Account's login.
        assert_eq!(partition, "talk-proxy-example-org");
    }

    #[test]
    fn bbb_meeting_partition_uses_stable_host_from_join_url() {
        let partition = meeting_stage_partition(
            &AccountId("stage:work".into()),
            ContextKind::Work,
            &MeetingLink {
                platform: MeetingPlatform::BigBlueButton,
                url: "https://bbb.meet.example.org/rooms/abc-123/join".into(),
            },
            None,
        );
        assert_eq!(partition, "bbb-bbb-meet-example-org");
    }

    #[test]
    fn talk_base_url_partition_matches_call_join_on_same_host() {
        let base = stage_talk_partition_from_base_url("https://cloud.work.lan/nextcloud");
        let join = meeting_stage_partition(
            &AccountId("talk-1".into()),
            ContextKind::Work,
            &MeetingLink {
                platform: MeetingPlatform::NextcloudTalk,
                url: "https://cloud.work.lan/apps/spreed/?call=token".into(),
            },
            None,
        );
        assert_eq!(base, "talk-cloud-work-lan");
        assert_eq!(join, base);
    }
}
