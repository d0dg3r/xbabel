//! «Startmodus», «Rückfall auf eigene Stimme», «Sprache der Anfrage» and «Transkript
//! schreiben» at the `HubController` seam of **Settings**.

use super::*;
use xbabel_store::SqliteHubStore;

fn fresh_hub(language: &str) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub
}

#[test]
fn the_request_preview_shows_the_english_request_when_english_is_chosen() {
    let mut hub = fresh_hub("de");
    hub.set_transcript_request_language(TranscriptRequestLanguage::English)
        .expect("request language");
    assert_eq!(
        hub.transcript_request_preview(),
        "<Account-Name> would like to transcribe this call locally on this computer (no cloud). \
         Please reply «ja» / «yes» to agree, or «nein» / «no» to decline."
    );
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
fn german_settings_search_finds_the_call_fields_of_transkription() {
    let mut hub = fresh_hub("de");
    for query in [
        "Startmodus",
        "Rückfall auf eigene Stimme",
        "Sprache der Anfrage",
        "Transkript schreiben",
    ] {
        let labels = transcript_search_labels(&mut hub, query);
        assert!(
            labels.iter().any(|label| label == query),
            "{query}: {labels:?}"
        );
    }
}

#[test]
fn english_settings_search_finds_the_call_fields_of_transcription() {
    let mut hub = fresh_hub("en");
    for query in [
        "Start mode",
        "Fall back to own voice",
        "Request language",
        "Write transcript",
    ] {
        let labels = transcript_search_labels(&mut hub, query);
        assert!(
            labels.iter().any(|label| label == query),
            "{query}: {labels:?}"
        );
    }
}

fn labels<T>(choices: Vec<(T, String)>) -> Vec<String> {
    choices.into_iter().map(|(_, label)| label).collect()
}

#[test]
fn german_start_mode_choices_are_aus_eigene_stimme_ganzer_call() {
    let hub = fresh_hub("de");
    assert_eq!(
        labels(hub.transcript_start_mode_choices()),
        vec!["Aus", "Eigene Stimme", "Ganzer Call"]
    );
}

#[test]
fn english_request_language_choices_name_both_languages_first() {
    let hub = fresh_hub("en");
    assert_eq!(
        labels(hub.transcript_request_language_choices()),
        vec!["Deutsch + English", "Deutsch", "English"]
    );
}

#[test]
fn german_write_mode_choices_are_gleich_nach_dem_call_and_nur_auf_klick() {
    let hub = fresh_hub("de");
    assert_eq!(
        labels(hub.transcript_write_mode_choices()),
        vec!["Gleich nach dem Call", "Nur auf Klick"]
    );
}

#[test]
fn ui_settings_draws_the_call_fields_and_the_request_preview() {
    let pages = include_str!("../../../ui_settings/pages.rs");
    for call in [
        "hub.set_transcript_start_mode(",
        "hub.set_transcript_own_voice_fallback(",
        "hub.set_transcript_request_language(",
        "hub.transcript_request_preview(",
        "hub.set_transcript_write_mode(",
    ] {
        assert!(pages.contains(call), "pages.rs does not call {call}");
    }
}
