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
