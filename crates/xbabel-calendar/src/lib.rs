//! Multi-source calendar aggregation, Smart-Join link extraction, and event deduplication.

use xbabel_core::{
    AccountId, CalendarSourceKind, MeetingLink, UnifiedEvent, detect_meeting_platform,
    normalize_join_url,
};

/// Raw event retrieved from a single `CalendarSource`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceEventRecord {
    pub source_id: String,
    pub account_id: AccountId,
    pub source_kind: CalendarSourceKind,
    pub ical_uid: Option<String>,
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub raw_urls: Vec<String>,
}

/// Merges calendar records across multiple `CalendarSource`s into deduplicated `UnifiedEvent`s.
///
/// Records are matched first by normalized `ical_uid`, and otherwise by identical start time
/// combined with a shared normalized Smart-Join URL.
pub fn merge_calendar_events(records: Vec<SourceEventRecord>) -> Vec<UnifiedEvent> {
    let mut merged: Vec<UnifiedEvent> = Vec::new();

    for record in records {
        let detected_links = extract_meeting_links(&record.raw_urls);
        let normalized_uid = record
            .ical_uid
            .as_deref()
            .map(str::trim)
            .filter(|uid| !uid.is_empty())
            .map(str::to_ascii_lowercase);

        let match_idx = merged.iter().position(|existing| {
            if let (Some(uid_a), Some(uid_b)) = (
                normalized_uid.as_deref(),
                existing.ical_uid.as_deref().map(str::to_ascii_lowercase),
            ) && uid_a == uid_b
            {
                return true;
            }

            existing.start_epoch_secs == record.start_epoch_secs
                && share_join_url(&existing.meeting_links, &detected_links)
        });

        match match_idx {
            Some(idx) => {
                let target = &mut merged[idx];
                if !target.source_accounts.contains(&record.account_id) {
                    target.source_accounts.push(record.account_id);
                }
                for link in detected_links {
                    let norm = normalize_join_url(&link.url);
                    let already_present = target
                        .meeting_links
                        .iter()
                        .any(|existing| normalize_join_url(&existing.url) == norm);
                    if !already_present {
                        target.meeting_links.push(link);
                    }
                }
            }
            None => merged.push(UnifiedEvent {
                id: record.source_id,
                ical_uid: record.ical_uid,
                title: record.title,
                start_epoch_secs: record.start_epoch_secs,
                end_epoch_secs: record.end_epoch_secs,
                source_accounts: vec![record.account_id],
                meeting_links: detected_links,
            }),
        }
    }

    merged.sort_by_key(|ev| (ev.start_epoch_secs, ev.title.clone()));
    merged
}

fn extract_meeting_links(raw_urls: &[String]) -> Vec<MeetingLink> {
    let mut links = Vec::new();
    for raw in raw_urls {
        if let Some(platform) = detect_meeting_platform(raw) {
            links.push(MeetingLink {
                platform,
                url: raw.trim().to_string(),
            });
        }
    }
    links
}

fn share_join_url(a: &[MeetingLink], b: &[MeetingLink]) -> bool {
    a.iter().any(|link_a| {
        let norm_a = normalize_join_url(&link_a.url);
        b.iter()
            .any(|link_b| normalize_join_url(&link_b.url) == norm_a)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::MeetingPlatform;

    #[test]
    fn merges_duplicate_events_by_ical_uid() {
        let records = vec![
            SourceEventRecord {
                source_id: "outlook-1".into(),
                account_id: AccountId("work-teams".into()),
                source_kind: CalendarSourceKind::OutlookTeams,
                ical_uid: Some("UID-42@example.com".into()),
                title: "Architecture Sync".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_001_800,
                raw_urls: vec!["https://teams.microsoft.com/l/meetup-join/19%3ameeting_1".into()],
            },
            SourceEventRecord {
                source_id: "google-1".into(),
                account_id: AccountId("personal-google".into()),
                source_kind: CalendarSourceKind::GoogleCalendar,
                ical_uid: Some("uid-42@example.com".into()),
                title: "Architecture Sync".into(),
                start_epoch_secs: 1_700_000_000,
                end_epoch_secs: 1_700_001_800,
                raw_urls: vec![],
            },
        ];

        let unified = merge_calendar_events(records);
        assert_eq!(unified.len(), 1);
        assert_eq!(unified[0].source_accounts.len(), 2);
        assert_eq!(unified[0].meeting_links.len(), 1);
        assert_eq!(unified[0].meeting_links[0].platform, MeetingPlatform::Teams);
    }

    #[test]
    fn merges_duplicate_events_by_normalized_join_url() {
        let records = vec![
            SourceEventRecord {
                source_id: "caldav-1".into(),
                account_id: AccountId("nextcloud".into()),
                source_kind: CalendarSourceKind::CalDav,
                ical_uid: None,
                title: "Daily".into(),
                start_epoch_secs: 1_700_003_600,
                end_epoch_secs: 1_700_004_500,
                raw_urls: vec!["https://meet.google.com/abc-defg-hij?authuser=0".into()],
            },
            SourceEventRecord {
                source_id: "google-2".into(),
                account_id: AccountId("work-google".into()),
                source_kind: CalendarSourceKind::GoogleCalendar,
                ical_uid: Some("gcal-99".into()),
                title: "Daily".into(),
                start_epoch_secs: 1_700_003_600,
                end_epoch_secs: 1_700_004_500,
                raw_urls: vec!["https://meet.google.com/abc-defg-hij/?authuser=1".into()],
            },
        ];

        let unified = merge_calendar_events(records);
        assert_eq!(unified.len(), 1);
        assert_eq!(unified[0].source_accounts.len(), 2);
        assert_eq!(
            unified[0].meeting_links[0].platform,
            MeetingPlatform::GoogleMeet
        );
    }
}
