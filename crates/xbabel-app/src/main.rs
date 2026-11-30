//! Desktop Hub entrypoint (GPUI shell will attach here after `spikes/wayland-stage`).

use xbabel_calendar::{SourceEventRecord, merge_calendar_events};
use xbabel_core::{AccountId, CalendarSourceKind, ContextKind};
use xbabel_stage::route_meeting;
use xbabel_teams::{TeamsAccountKind, TeamsSessionSpec};

fn main() {
    let org_session = TeamsSessionSpec {
        account_id: AccountId("work-teams".into()),
        context: ContextKind::Work,
        kind: TeamsAccountKind::Org,
        partition_name: "teams-org".into(),
    };
    let personal_session = TeamsSessionSpec {
        account_id: AccountId("personal-teams".into()),
        context: ContextKind::Personal,
        kind: TeamsAccountKind::Personal,
        partition_name: "teams-personal".into(),
    };

    let sample_events = merge_calendar_events(vec![SourceEventRecord {
        source_id: "boot-check".into(),
        account_id: org_session.account_id.clone(),
        source_kind: CalendarSourceKind::OutlookTeams,
        ical_uid: Some("xbabel-boot-check".into()),
        title: "xbabel Workspace Ready".into(),
        start_epoch_secs: 0,
        end_epoch_secs: 1800,
        raw_urls: vec!["https://meet.jit.si/xbabel-demo".into()],
    }]);

    let route = sample_events
        .first()
        .and_then(|ev| ev.meeting_links.first())
        .map(|link| route_meeting(link.platform));

    println!(
        "xbabel workspace ready | org={} | personal={} | events={} | sample_route={route:?}",
        org_session.entry_url(),
        personal_session.entry_url(),
        sample_events.len(),
    );
}
