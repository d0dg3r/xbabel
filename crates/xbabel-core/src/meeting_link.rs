//! Smart-Join meeting URL detection and normalization.

use crate::domain::MeetingPlatform;

/// Lowercase host from an `http://` or `https://` URL (port stripped); shared with Stage partitions.
pub fn host_from_http_url(raw_url: &str) -> Option<String> {
    let trimmed = raw_url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let after_scheme = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    let host_port = match after_scheme.find('/') {
        Some(idx) => &after_scheme[..idx],
        None => after_scheme,
    };
    let host = host_port.split(':').next().unwrap_or(host_port);
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

/// Detects a known `MeetingPlatform` from a calendar event join URL or SIP URI.
pub fn detect_meeting_platform(raw_url: &str) -> Option<MeetingPlatform> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return None;
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("sip:") || lower.starts_with("sips:") || lower.starts_with("tel:") {
        return Some(MeetingPlatform::Sip);
    }

    let host = host_from_http_url(trimmed)?;
    let after_scheme = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    let path_and_query = match after_scheme.find('/') {
        Some(idx) => &after_scheme[idx..],
        None => "",
    };
    let path = path_and_query
        .split(['?', '#'])
        .next()
        .unwrap_or(path_and_query);

    if (host == "teams.microsoft.com" || host == "teams.cloud.microsoft")
        && path.starts_with("/l/meetup-join")
    {
        return Some(MeetingPlatform::Teams);
    }
    if host == "teams.live.com" && path.starts_with("/meet") {
        return Some(MeetingPlatform::Teams);
    }
    if host == "meet.google.com" && path.len() > 1 {
        return Some(MeetingPlatform::GoogleMeet);
    }
    if host == "meet.jit.si" || host.starts_with("jitsi.") {
        return Some(MeetingPlatform::Jitsi);
    }
    if (host == "zoom.us" || host.ends_with(".zoom.us"))
        && (path.starts_with("/j/") || path.starts_with("/wc/"))
    {
        return Some(MeetingPlatform::Zoom);
    }
    if path.contains("/apps/spreed/") || (host.contains("nextcloud") && path.contains("/call/")) {
        return Some(MeetingPlatform::NextcloudTalk);
    }
    if host.contains("bbb.")
        || host.contains("bigbluebutton")
        || path.starts_with("/rooms/") && path.contains("/join")
    {
        return Some(MeetingPlatform::BigBlueButton);
    }

    None
}

/// Normalizes a join URL for cross-calendar deduplication.
pub fn normalize_join_url(raw_url: &str) -> String {
    let trimmed = raw_url.trim();
    let without_fragment = trimmed.split('#').next().unwrap_or(trimmed);
    let (base, query) = match without_fragment.find('?') {
        Some(idx) => (&without_fragment[..idx], Some(&without_fragment[idx + 1..])),
        None => (without_fragment, None),
    };

    let normalized_base = base.trim_end_matches('/').to_ascii_lowercase();
    let strip_query = normalized_base.starts_with("https://meet.google.com/")
        || normalized_base.starts_with("https://teams.microsoft.com/l/meetup-join/")
        || normalized_base.starts_with("https://teams.cloud.microsoft/l/meetup-join/")
        || normalized_base.starts_with("https://teams.live.com/meet/");
    match query {
        Some(q) if !q.is_empty() && !strip_query => {
            format!("{normalized_base}?{q}")
        }
        _ => normalized_base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_teams_org_and_personal_links() {
        assert_eq!(
            detect_meeting_platform("https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc"),
            Some(MeetingPlatform::Teams)
        );
        assert_eq!(
            detect_meeting_platform("https://teams.live.com/meet/934857234895"),
            Some(MeetingPlatform::Teams)
        );
    }

    #[test]
    fn detects_google_meet_jitsi_zoom_and_sip() {
        assert_eq!(
            detect_meeting_platform("https://meet.google.com/abc-defg-hij?authuser=0"),
            Some(MeetingPlatform::GoogleMeet)
        );
        assert_eq!(
            detect_meeting_platform("https://meet.jit.si/xbabel-sync"),
            Some(MeetingPlatform::Jitsi)
        );
        assert_eq!(
            detect_meeting_platform("https://jitsi.example.org/WeeklyStandup"),
            Some(MeetingPlatform::Jitsi)
        );
        assert_eq!(
            detect_meeting_platform("https://company.zoom.us/j/987654321"),
            Some(MeetingPlatform::Zoom)
        );
        assert_eq!(
            detect_meeting_platform("sip:alice@pbx.example.lan"),
            Some(MeetingPlatform::Sip)
        );
    }

    #[test]
    fn detects_self_hosted_talk_and_bbb() {
        assert_eq!(
            detect_meeting_platform("https://cloud.example.lan/apps/spreed/call/xyz123"),
            Some(MeetingPlatform::NextcloudTalk)
        );
        assert_eq!(
            detect_meeting_platform("https://bbb.example.org/rooms/abc-123/join"),
            Some(MeetingPlatform::BigBlueButton)
        );
    }

    #[test]
    fn ignores_unrelated_or_non_http_urls() {
        assert_eq!(detect_meeting_platform("https://example.com/agenda"), None);
        assert_eq!(detect_meeting_platform("javascript:alert(1)"), None);
        assert_eq!(detect_meeting_platform("   "), None);
    }

    #[test]
    fn normalizes_meet_links_without_authuser_noise() {
        assert_eq!(
            normalize_join_url("https://Meet.Google.com/abc-defg-hij/?authuser=1#frag"),
            "https://meet.google.com/abc-defg-hij"
        );
    }
}
