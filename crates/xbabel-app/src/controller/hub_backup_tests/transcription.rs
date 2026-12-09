//! A **HubBackup** carries the «Transkription» settings, but no model and no **Transcript**
//! (ADR-0036).

use super::*;
use crate::controller::call_transcript::fixture::DigestInFile;
use crate::controller::settings_transcript::retention::TranscriptRetention;
use xbabel_core::{Transcript, TranscriptSegment, TranscriptSide};
use xbabel_transcribe::TranscriptModel;

/// Seals `hub` as «Reise» and imports it into a fresh **Hub**.
fn restore_into_a_fresh_hub(hub: &mut HubController, dir: &std::path::Path) -> HubController {
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.join("reise.bin");
    hub.save_hub_backup_aside("Reise", &aside)
        .expect("save aside");
    let restored_dir = tempfile::tempdir().expect("restored dir");
    let mut restored = boot_hub(restored_dir.path());
    restored
        .begin_hub_backup_import_from_file(&aside, "correct horse")
        .expect("unseal");
    restored.confirm_hub_backup_import().expect("confirm");
    restored
}

#[test]
fn a_hub_backup_restores_the_transkription_settings() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.set_transcription_enabled(true).expect("on");
    hub.set_transcript_retention(TranscriptRetention::Days(90))
        .expect("retention");
    hub.set_transcript_account_allowed(&AccountId("work".into()), false)
        .expect("forbid");
    hub.set_transcript_start_mode(TranscriptStartMode::OwnVoice)
        .expect("start mode");
    let restored = restore_into_a_fresh_hub(&mut hub, dir.path());
    assert_eq!(restored.config().transcription, hub.config().transcription);
}

#[test]
fn a_hub_backup_carries_no_transcript() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    hub.store
        .save_transcript(&Transcript {
            id: 0,
            account_id: AccountId("work".into()),
            conversation_id: "19:ada".into(),
            call_started_epoch_secs: Some(1_800_000_000),
            segments: vec![TranscriptSegment {
                offset_ms: 0,
                side: TranscriptSide::Own,
                speaker: None,
                text: "Hallo Ada".into(),
            }],
            consents: Vec::new(),
        })
        .expect("save");
    let restored = restore_into_a_fresh_hub(&mut hub, dir.path());
    assert!(restored.store.list_transcripts().expect("list").is_empty());
}

#[test]
fn a_hub_backup_is_smaller_than_the_model_file_it_names() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut hub = boot_hub(dir.path());
    let model = dir.path().join("ggml-small-q5_1.bin");
    let padding = "\n".repeat(1_000_000);
    std::fs::write(
        &model,
        format!("{}{padding}", TranscriptModel::Fast.sha256()),
    )
    .expect("a one-megabyte stand-in model");
    hub.use_transcript_file_hasher(Box::new(DigestInFile));
    hub.pick_transcript_model_file(TranscriptModel::Fast, &model)
        .expect("pick");
    hub.create_hub_backup("Reise", "correct horse", "correct horse")
        .expect("create");
    let aside = dir.path().join("reise.bin");
    hub.save_hub_backup_aside("Reise", &aside)
        .expect("save aside");
    let sealed = std::fs::metadata(&aside).expect("sealed").len();
    assert!(sealed < 100_000, "sealed {sealed} bytes");
}
