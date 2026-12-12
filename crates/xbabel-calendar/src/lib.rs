//! Multi-source calendar aggregation, Smart-Join link extraction, and event deduplication.

pub mod caldav;
pub mod google;
pub mod ics;
pub mod ics_feed;
pub mod invitation_reply;
pub mod invitation_write;
pub mod layout;
pub mod outlook;
pub mod sync;

use xbabel_core::{
    AccountId, CalendarSourceKind, MeetingLink, RsvpStatus, UnifiedEvent, detect_meeting_platform,
    normalize_join_url,
};

/// Raw event retrieved from a single `CalendarSource`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceEventRecord {
    pub source_id: String,
    pub source_calendar_id: String,
    pub account_id: AccountId,
    pub source_kind: CalendarSourceKind,
    pub ical_uid: Option<String>,
    pub title: String,
    pub start_epoch_secs: i64,
    pub end_epoch_secs: i64,
    pub all_day_date: Option<String>,
    pub all_day_end_date: Option<String>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub read_only: bool,
    pub rsvp_status: Option<RsvpStatus>,
    pub remote_href: Option<String>,
    pub etag: Option<String>,
    pub raw_urls: Vec<String>,
    /// `ORGANIZER` address of the stored event, without `mailto:`.
    pub organizer_address: Option<String>,
    /// Every `ATTENDEE` address of the stored event, without `mailto:`.
    pub attendee_addresses: Vec<String>,
}

impl Default for SourceEventRecord {
    fn default() -> Self {
        Self {
            source_id: String::new(),
            source_calendar_id: String::new(),
            account_id: AccountId(String::new()),
            source_kind: CalendarSourceKind::CalDav,
            ical_uid: None,
            title: String::new(),
            start_epoch_secs: 0,
            end_epoch_secs: 0,
            all_day_date: None,
            all_day_end_date: None,
            description: None,
            location: None,
            read_only: false,
            rsvp_status: None,
            remote_href: None,
            etag: None,
            raw_urls: Vec::new(),
            organizer_address: None,
            attendee_addresses: Vec::new(),
        }
    }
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
                if !record.source_calendar_id.is_empty()
                    && !target.source_ids.contains(&record.source_calendar_id)
                {
                    target.source_ids.push(record.source_calendar_id);
                }
                if target.read_only && !record.read_only {
                    target.read_only = false;
                }
                if target.description.is_none() {
                    target.description = record.description;
                }
                if target.location.is_none() {
                    target.location = record.location;
                }
                if target.rsvp_status.is_none() {
                    target.rsvp_status = record.rsvp_status;
                }
                if target.remote_href.is_none() {
                    target.remote_href = record.remote_href;
                    target.etag = record.etag;
                }
                if target.organizer_address.is_none() {
                    target.organizer_address = record.organizer_address;
                }
                for address in record.attendee_addresses {
                    if !target
                        .attendee_addresses
                        .iter()
                        .any(|known| known.eq_ignore_ascii_case(&address))
                    {
                        target.attendee_addresses.push(address);
                    }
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
                all_day_date: record.all_day_date,
                all_day_end_date: record.all_day_end_date,
                description: record.description,
                location: record.location,
                source_accounts: vec![record.account_id],
                source_ids: if record.source_calendar_id.is_empty() {
                    Vec::new()
                } else {
                    vec![record.source_calendar_id]
                },
                read_only: record.read_only,
                rsvp_status: record.rsvp_status,
                remote_href: record.remote_href,
                etag: record.etag,
                meeting_links: detected_links,
                organizer_address: record.organizer_address,
                attendee_addresses: record.attendee_addresses,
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
            let trimmed = raw.trim();
            let norm = normalize_join_url(trimmed);
            if !links
                .iter()
                .any(|existing: &MeetingLink| normalize_join_url(&existing.url) == norm)
            {
                links.push(MeetingLink {
                    platform,
                    url: trimmed.to_string(),
                });
            }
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
                ..SourceEventRecord::default()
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
                ..SourceEventRecord::default()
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
                ..SourceEventRecord::default()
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
                ..SourceEventRecord::default()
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

    fn invitation_copies() -> Vec<SourceEventRecord> {
        vec![
            SourceEventRecord {
                source_id: "org-1".into(),
                source_calendar_id: "src-org".into(),
                account_id: AccountId("caldav:org:1".into()),
                ical_uid: Some("plan@example.com".into()),
                title: "Planung".into(),
                start_epoch_secs: 1_797_325_200,
                end_epoch_secs: 1_797_327_000,
                attendee_addresses: vec!["bob@example.com".into()],
                ..SourceEventRecord::default()
            },
            SourceEventRecord {
                source_id: "inv-1".into(),
                source_calendar_id: "src-inv".into(),
                account_id: AccountId("caldav:personal:2".into()),
                ical_uid: Some("plan@example.com".into()),
                title: "Planung".into(),
                start_epoch_secs: 1_797_325_200,
                end_epoch_secs: 1_797_327_000,
                organizer_address: Some("organizer@example.com".into()),
                attendee_addresses: vec!["Bob@example.com".into(), "owner@example.com".into()],
                ..SourceEventRecord::default()
            },
        ]
    }

    #[test]
    fn a_merged_event_lists_the_attendee_addresses_of_every_copy_once() {
        let unified = merge_calendar_events(invitation_copies());
        assert_eq!(
            unified[0].attendee_addresses,
            vec![
                "bob@example.com".to_string(),
                "owner@example.com".to_string()
            ]
        );
    }
}
