//! Model download, model folder and the default model, with a stand-in computer and a
//! stand-in downloader. No network, no real model.

use super::*;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use xbabel_store::SqliteHubStore;

/// The computer as the test sets it: a GPU or none, free space, a writable or locked folder.
struct StandInComputer {
    gpu: Option<String>,
    free_bytes: u64,
    writable: bool,
}

/// No GPU, 10 GB free, a writable folder.
fn roomy_computer() -> StandInComputer {
    StandInComputer {
        gpu: None,
        free_bytes: 10_000_000_000,
        writable: true,
    }
}

impl xbabel_transcribe::ModelComputer for StandInComputer {
    fn gpu_name(&self) -> Option<String> {
        self.gpu.clone()
    }

    /// A CUDA build: the GPU counts whenever the computer reports one.
    fn cuda_build(&self) -> bool {
        true
    }

    fn free_bytes(&self, _folder: &std::path::Path) -> Option<u64> {
        Some(self.free_bytes)
    }

    fn folder_writable(&self, folder: &std::path::Path) -> bool {
        self.writable && std::fs::create_dir_all(folder).is_ok()
    }
}

fn fresh_hub() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub
}

#[test]
fn a_computer_with_a_gpu_defaults_to_genau() {
    let mut hub = fresh_hub();
    hub.use_transcript_computer(Arc::new(StandInComputer {
        gpu: Some("NVIDIA GeForce RTX 4070".into()),
        ..roomy_computer()
    }));
    assert_eq!(hub.transcript_model(), TranscriptModel::Accurate);
}

#[test]
fn a_computer_without_a_gpu_defaults_to_schnell() {
    let mut hub = fresh_hub();
    hub.use_transcript_computer(Arc::new(roomy_computer()));
    assert_eq!(hub.transcript_model(), TranscriptModel::Fast);
}

/// Stand-in hasher: the file holds its own digest as text, so no model is read.
struct DigestInFile;

impl xbabel_transcribe::FileHasher for DigestInFile {
    fn sha256_hex(&self, path: &std::path::Path) -> std::io::Result<String> {
        Ok(std::fs::read_to_string(path)?.trim().to_string())
    }
}

/// Writes `body` as the model, reports 40 % and waits for the test or for cancel.
struct StandInDownloader {
    body: String,
    gate: Mutex<mpsc::Receiver<()>>,
}

impl xbabel_transcribe::ModelDownloader for StandInDownloader {
    fn download(
        &self,
        _url: &str,
        to: &std::path::Path,
        progress: xbabel_transcribe::ProgressSink,
        cancel: &AtomicBool,
    ) -> Result<(), String> {
        std::fs::write(to, &self.body).map_err(|err| err.to_string())?;
        progress(40);
        let gate = self.gate.lock().unwrap();
        while !cancel.load(Ordering::Relaxed) {
            match gate.recv_timeout(Duration::from_millis(5)) {
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                _ => return Ok(()),
            }
        }
        Err("cancelled".into())
    }
}

/// A **Hub** whose download of «Schnell» into a fresh folder waits at 40 % for `release`.
struct Download {
    hub: HubController,
    folder: tempfile::TempDir,
    release: mpsc::Sender<()>,
}

fn download_of(body: &str, computer: StandInComputer) -> Download {
    let mut hub = fresh_hub();
    let folder = tempfile::tempdir().expect("tempdir");
    let (release, gate) = mpsc::channel();
    hub.use_transcript_file_hasher(Box::new(DigestInFile));
    hub.use_transcript_computer(Arc::new(computer));
    hub.use_transcript_downloader(Arc::new(StandInDownloader {
        body: body.into(),
        gate: Mutex::new(gate),
    }));
    hub.set_transcript_model_folder(folder.path())
        .expect("model folder");
    hub.start_transcript_model_download(TranscriptModel::Fast);
    Download {
        hub,
        folder,
        release,
    }
}

/// Polls the **Hub** like its tick until the status of «Schnell» reads `label`.
fn settle_on(hub: &mut HubController, label: &str) {
    for _ in 0..1000 {
        hub.poll_transcript_models();
        if hub.transcript_model_status_label(TranscriptModel::Fast) == label {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!(
        "status stayed {}",
        hub.transcript_model_status_label(TranscriptModel::Fast)
    );
}

const SMALL_Q5_1_SHA256: &str = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb";

#[test]
fn a_running_download_shows_laedt_with_its_progress() {
    let mut download = download_of(SMALL_Q5_1_SHA256, roomy_computer());
    settle_on(&mut download.hub, "lädt 40 %");
}

#[test]
fn a_download_with_the_right_hash_reports_bereit() {
    let mut download = download_of(SMALL_Q5_1_SHA256, roomy_computer());
    download.release.send(()).expect("release");
    settle_on(&mut download.hub, "bereit");
}

#[test]
fn a_download_with_a_bad_hash_leaves_no_model_file() {
    let mut download = download_of("0000", roomy_computer());
    download.release.send(()).expect("release");
    settle_on(&mut download.hub, "nicht vorhanden");
    let left: Vec<_> = std::fs::read_dir(download.folder.path())
        .expect("folder")
        .flatten()
        .map(|entry| entry.file_name())
        .collect();
    assert!(left.is_empty(), "{left:?}");
}

#[test]
fn cancel_removes_the_part_file() {
    let mut download = download_of(SMALL_Q5_1_SHA256, roomy_computer());
    settle_on(&mut download.hub, "lädt 40 %");
    download
        .hub
        .cancel_transcript_model_download(TranscriptModel::Fast);
    settle_on(&mut download.hub, "nicht vorhanden");
    let part = download.folder.path().join("ggml-small-q5_1.bin.part");
    assert!(!part.exists());
}

#[test]
fn a_folder_without_room_refuses_the_download_with_a_message() {
    let computer = StandInComputer {
        free_bytes: 1_000_000,
        ..roomy_computer()
    };
    let download = download_of(SMALL_Q5_1_SHA256, computer);
    assert_eq!(
        download.hub.transcript_model_notice().as_deref(),
        Some("Zu wenig Platz im Modellordner: 1 MB frei, 190 MB nötig.")
    );
}

#[test]
fn a_locked_folder_refuses_the_download_with_a_message() {
    let computer = StandInComputer {
        writable: false,
        ..roomy_computer()
    };
    let download = download_of(SMALL_Q5_1_SHA256, computer);
    assert_eq!(
        download.hub.transcript_model_notice().as_deref(),
        Some("In den Modellordner kann der Hub nicht schreiben.")
    );
}

#[test]
fn the_download_notice_follows_a_later_switch_of_the_interface_language() {
    let computer = StandInComputer {
        writable: false,
        ..roomy_computer()
    };
    let mut download = download_of(SMALL_Q5_1_SHA256, computer);
    download
        .hub
        .set_interface_language(InterfaceLanguage::English)
        .expect("language");
    assert_eq!(
        download.hub.transcript_model_notice().as_deref(),
        Some("The Hub cannot write to the model folder.")
    );
}

#[test]
fn a_new_model_folder_stays_after_a_restart() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let folder = dir.path().join("Modelle");
    let mut hub = hub_with_config_at(&path, HubConfig::default());
    hub.set_transcript_model_folder(&folder).expect("folder");
    let reloaded = xbabel_store::load_config(&path).expect("reload");
    let hub = hub_with_config_at(&path, reloaded);
    assert_eq!(hub.transcript_model_folder(), folder);
}

fn hub_with_config_at(path: &std::path::Path, config: HubConfig) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot_with_secrets(
        config,
        Some(path.to_path_buf()),
        Box::new(store),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot")
}

#[test]
fn modelle_mitnehmen_moves_a_ready_model_to_the_new_folder() {
    let (old, new) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let ready = old.path().join("ggml-small-q5_1.bin");
    std::fs::write(&ready, SMALL_Q5_1_SHA256).expect("stand-in model");
    let mut hub = fresh_hub();
    hub.use_transcript_file_hasher(Box::new(DigestInFile));
    hub.set_transcript_model_folder(old.path())
        .expect("old folder");
    hub.set_transcript_model_folder(new.path())
        .expect("new folder");
    hub.move_transcript_models();
    settle_on(&mut hub, "bereit");
    assert!(new.path().join("ggml-small-q5_1.bin").is_file() && !ready.exists());
}

#[test]
fn loeschen_removes_a_downloaded_model() {
    let mut download = download_of(SMALL_Q5_1_SHA256, roomy_computer());
    download.release.send(()).expect("release");
    settle_on(&mut download.hub, "bereit");
    download
        .hub
        .delete_transcript_model(TranscriptModel::Fast)
        .expect("delete");
    assert!(!download.folder.path().join("ggml-small-q5_1.bin").exists());
}

/// Answers only when the test lets it, like a large model that takes a while to hash.
struct GatedHasher(Mutex<mpsc::Receiver<()>>);

impl xbabel_transcribe::FileHasher for GatedHasher {
    fn sha256_hex(&self, path: &std::path::Path) -> std::io::Result<String> {
        let _ = self.0.lock().unwrap().recv();
        Ok(std::fs::read_to_string(path)?.trim().to_string())
    }
}

/// A **Hub** that picked a stand-in «Schnell» file whose hash waits for `release`.
fn picked_with_a_slow_hash() -> (HubController, mpsc::Sender<()>, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("ggml-small-q5_1.bin");
    std::fs::write(&file, SMALL_Q5_1_SHA256).expect("stand-in model");
    let (release, gate) = mpsc::channel();
    let mut hub = fresh_hub();
    hub.use_background_transcript_hasher(Box::new(GatedHasher(Mutex::new(gate))));
    hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
        .expect("pick");
    (hub, release, dir)
}

#[test]
fn a_picked_file_reads_wird_geprueft_while_it_is_hashed() {
    let (hub, _release, _dir) = picked_with_a_slow_hash();
    assert_eq!(
        hub.transcript_model_status_label(TranscriptModel::Fast),
        "wird geprüft"
    );
}

#[test]
fn a_pick_checked_off_the_tick_is_stored_for_the_next_start() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let file = dir.path().join("ggml-small-q5_1.bin");
    std::fs::write(&file, SMALL_Q5_1_SHA256).expect("stand-in model");
    let (release, gate) = mpsc::channel();
    let mut hub = hub_with_config_at(&path, HubConfig::default());
    hub.use_background_transcript_hasher(Box::new(GatedHasher(Mutex::new(gate))));
    hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
        .expect("pick");
    release.send(()).expect("release");
    while hub.poll_transcript_models() {
        std::thread::sleep(Duration::from_millis(5));
    }
    let reloaded = xbabel_store::load_config(&path).expect("reload");
    let mut restarted = hub_with_config_at(&path, reloaded);
    restarted.use_transcript_file_hasher(Box::new(DigestInFile));
    restarted
        .set_transcript_model_folder(dir.path().join("elsewhere").as_path())
        .expect("another folder");
    assert_eq!(
        restarted.transcript_model_status_label(TranscriptModel::Fast),
        "bereit"
    );
}

#[test]
fn a_running_download_offers_abbrechen() {
    let mut download = download_of(SMALL_Q5_1_SHA256, roomy_computer());
    settle_on(&mut download.hub, "lädt 40 %");
    let (_, label) = download
        .hub
        .transcript_model_action(TranscriptModel::Fast)
        .expect("an action");
    assert_eq!(label, "Abbrechen");
}

#[test]
fn settings_search_finds_the_modellordner() {
    let mut hub = fresh_hub();
    hub.set_settings_search_query("Modellordner");
    let hits = hub.settings_search_hits();
    assert!(
        hits.iter()
            .any(|hit| hit.area == SettingsArea::Transcription && hit.label == "Modellordner"),
        "{hits:?}"
    );
}

#[test]
fn ui_settings_draws_the_model_buttons_and_the_tick_drives_downloads() {
    let pages = include_str!("../../../ui_settings/pages.rs");
    let main = include_str!("../../../main.rs");
    let tick = include_str!("../../../hub_tick.rs");
    for call in [
        "this.hub.press_transcript_model_action(model)",
        "self.hub.transcript_model_action(model)",
        "self.hub.transcript_model_notice()",
        "self.hub.transcript_model_folder_line()",
        "this.pick_transcript_path(TranscriptPick::Folder, cx)",
        "this.hub.move_transcript_models()",
    ] {
        assert!(pages.contains(call), "pages.rs does not call {call}");
    }
    assert!(main.contains("view.hub.take_transcript_path(pick, path)"));
    assert!(tick.contains("self.hub.poll_transcript_models()"));
}
