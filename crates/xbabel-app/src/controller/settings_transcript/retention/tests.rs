//! «Aufbewahren», «Speicher» and «Alle Transkripte löschen» at the `HubController` seam, with a
//! stand-in clock: the tests pass the time the **Hub** tick would.

use super::*;
use xbabel_core::{Transcript, TranscriptSegment, TranscriptSide};
use xbabel_store::{SqliteHubStore, TranscriptStore};

const DAY: i64 = 86_400;
const NOW: i64 = 1_800_000_000;

fn transcript(started: i64, text: &str) -> Transcript {
    Transcript {
        id: 0,
        account_id: AccountId("work".into()),
        conversation_id: "19:ada".into(),
        call_started_epoch_secs: Some(started),
        segments: vec![TranscriptSegment {
            offset_ms: 0,
            side: TranscriptSide::Own,
            speaker: None,
            text: text.into(),
        }],
        consents: Vec::new(),
    }
}

/// A German **Hub** whose store already holds `stored`.
fn hub_with(stored: &[Transcript]) -> HubController {
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    for transcript in stored {
        store.save_transcript(transcript).expect("save");
    }
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub
}

fn stored_texts(hub: &HubController) -> Vec<String> {
    hub.store
        .list_transcripts()
        .expect("list")
        .into_iter()
        .map(|transcript| transcript.segments[0].text.clone())
        .collect()
}

#[test]
fn at_hub_start_transcripts_older_than_the_retention_are_removed() {
    let mut hub = hub_with(&[
        transcript(NOW - 100 * DAY, "alt"),
        transcript(NOW - 10 * DAY, "jung"),
    ]);
    hub.set_transcript_retention(TranscriptRetention::Days(30))
        .expect("retention");
    hub.apply_transcript_retention(NOW).expect("retention pass");
    assert_eq!(stored_texts(&hub), vec!["jung"]);
}

#[test]
fn the_daily_pass_removes_a_transcript_that_aged_past_the_retention() {
    let mut hub = hub_with(&[transcript(NOW - 29 * DAY, "fast alt")]);
    hub.set_transcript_retention(TranscriptRetention::Days(30))
        .expect("retention");
    hub.apply_transcript_retention(NOW).expect("start pass");
    hub.apply_transcript_retention(NOW + 2 * DAY)
        .expect("daily pass");
    assert!(stored_texts(&hub).is_empty());
}

#[test]
fn a_second_pass_less_than_a_day_later_deletes_nothing() {
    let mut hub = hub_with(&[transcript(NOW - 30 * DAY + 10, "gerade noch")]);
    hub.set_transcript_retention(TranscriptRetention::Days(30))
        .expect("retention");
    hub.apply_transcript_retention(NOW).expect("start pass");
    hub.apply_transcript_retention(NOW + 100)
        .expect("a pass the same day");
    assert_eq!(stored_texts(&hub), vec!["gerade noch"]);
}
