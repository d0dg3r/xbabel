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

#[test]
fn speicher_counts_the_stored_transcript_text_in_bytes() {
    let hub = hub_with(&[transcript(NOW, "Hallo Ada"), transcript(NOW, "Tschüss")]);
    assert_eq!(hub.transcript_storage().transcripts_bytes, 17);
}

#[test]
fn speicher_counts_the_ready_model_file_in_bytes() {
    let mut hub = hub_with(&[]);
    let models = tempfile::tempdir().expect("tempdir");
    let file = models.path().join("ggml-small-q5_1.bin");
    std::fs::write(&file, TranscriptModel::Fast.sha256()).expect("stand-in model");
    hub.use_transcript_file_hasher(Box::new(
        crate::controller::call_transcript::fixture::DigestInFile,
    ));
    hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
        .expect("pick");
    assert_eq!(hub.transcript_storage().models_bytes, 64);
}

#[test]
fn alle_transkripte_loeschen_empties_the_store_after_the_confirmation() {
    let mut hub = hub_with(&[transcript(NOW, "Hallo Ada"), transcript(NOW, "Tschüss")]);
    hub.ask_delete_all_transcripts();
    hub.confirm_delete_all_transcripts().expect("delete all");
    assert!(stored_texts(&hub).is_empty());
}

#[test]
fn a_confirmation_without_alle_transkripte_loeschen_deletes_nothing() {
    let mut hub = hub_with(&[transcript(NOW, "Hallo Ada")]);
    hub.confirm_delete_all_transcripts().expect("confirm");
    assert_eq!(stored_texts(&hub), vec!["Hallo Ada"]);
}

fn transcript_search_labels(hub: &mut HubController, query: &str) -> Vec<String> {
    hub.set_settings_search_query(query);
    hub.settings_search_hits()
        .into_iter()
        .filter(|hit| hit.area == SettingsArea::Transcription)
        .map(|hit| hit.label)
        .collect()
}

#[test]
fn german_settings_search_finds_aufbewahren_pro_konto_and_speicher() {
    let mut hub = hub_with(&[]);
    for query in ["Aufbewahren", "Pro Konto", "Speicher"] {
        let labels = transcript_search_labels(&mut hub, query);
        assert!(
            labels.iter().any(|label| label == query),
            "{query}: {labels:?}"
        );
    }
}

#[test]
fn english_settings_search_finds_keep_per_account_and_storage() {
    let mut hub = hub_with(&[]);
    hub.resolve_interface_language("en");
    for query in ["Keep", "Per Account", "Storage"] {
        let labels = transcript_search_labels(&mut hub, query);
        assert!(
            labels.iter().any(|label| label == query),
            "{query}: {labels:?}"
        );
    }
}

#[test]
fn german_retention_choices_are_immer_and_three_ages() {
    let hub = hub_with(&[]);
    let labels: Vec<String> = hub
        .transcript_retention_choices()
        .into_iter()
        .map(|(_, label)| label)
        .collect();
    assert_eq!(labels, vec!["Immer", "30 Tage", "90 Tage", "365 Tage"]);
}

#[test]
fn german_speicher_line_names_models_and_transcripts_in_mb() {
    let hub = hub_with(&[transcript(NOW, &"a".repeat(1_500_000))]);
    assert_eq!(
        hub.transcript_storage_line(),
        "Modelle 0.0 MB · Transkripte 1.5 MB"
    );
}

#[test]
fn alle_transkripte_loeschen_asks_before_it_deletes() {
    let mut hub = hub_with(&[transcript(NOW, "Hallo Ada"), transcript(NOW, "Tschüss")]);
    hub.ask_delete_all_transcripts();
    assert_eq!(
        hub.transcript_delete_all_question().as_deref(),
        Some("2 Transkripte endgültig löschen?")
    );
}

#[test]
fn ui_settings_draws_retention_storage_and_accounts_and_the_tick_runs_retention() {
    let pages = include_str!("../../../ui_settings/pages.rs");
    for call in [
        "hub.set_transcript_retention(",
        "hub.transcript_storage_line(",
        "hub.ask_delete_all_transcripts(",
        "hub.confirm_delete_all_transcripts(",
        "hub.cancel_delete_all_transcripts(",
        "hub.set_transcript_account_allowed(",
    ] {
        assert!(pages.contains(call), "pages.rs does not call {call}");
    }
    let tick = include_str!("../../../hub_tick.rs");
    assert!(tick.contains("hub.apply_transcript_retention(now.timestamp())"));
}

/// A German **Hub** with `stored` saved, on a store whose writes fail while the switch is on.
fn refusing_hub_with(
    stored: &[Transcript],
) -> (HubController, std::sync::Arc<std::sync::atomic::AtomicBool>) {
    use crate::controller::tests::write_refusing_store::WriteRefusingStore;
    let (mut store, refuse) = WriteRefusingStore::new();
    for transcript in stored {
        store.save_transcript(transcript).expect("save");
    }
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    (hub, refuse)
}

#[test]
fn a_retention_pass_whose_delete_fails_runs_again_on_the_next_tick() {
    use std::sync::atomic::Ordering;
    let (mut hub, refuse) = refusing_hub_with(&[transcript(NOW - 40 * DAY, "Alt")]);
    hub.set_transcript_retention(TranscriptRetention::Days(30))
        .expect("retention");
    refuse.store(true, Ordering::SeqCst);

    assert!(hub.apply_transcript_retention(NOW).is_err());

    refuse.store(false, Ordering::SeqCst);
    hub.apply_transcript_retention(NOW + 1)
        .expect("second pass");
    assert!(stored_texts(&hub).is_empty());
}

#[test]
fn alle_transkripte_loeschen_on_a_failing_store_returns_the_error() {
    use std::sync::atomic::Ordering;
    let (mut hub, refuse) = refusing_hub_with(&[transcript(NOW, "Hallo Ada")]);
    refuse.store(true, Ordering::SeqCst);
    hub.ask_delete_all_transcripts();

    assert!(hub.confirm_delete_all_transcripts().is_err());
    assert_eq!(stored_texts(&hub), vec!["Hallo Ada"]);
}
