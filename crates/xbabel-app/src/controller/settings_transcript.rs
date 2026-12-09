//! **Settings** area «Transkription»: the on/off switch, the model choice and a model file
//! the user already has on disk; compute unit, cores and language in `run_settings`. The model status comes from the file, never from a flag.

use super::*;
use xbabel_store::TranscriptModelFileConfig;
use xbabel_transcribe::{ModelStatus, TranscriptModel};

mod accounts;
mod call_settings;
mod fields;
mod model_files;
mod retention;
mod run_settings;
pub use call_settings::{TranscriptRequestLanguage, TranscriptStartMode, TranscriptWriteMode};
pub(in crate::controller) use fields::{transcript_field_labels, transcript_settings_fields};
pub(crate) use model_files::TranscriptModels;
pub use model_files::TranscriptPick;
pub(crate) use retention::TranscriptKeeping;
pub use retention::{TranscriptRetention, TranscriptStorage};

impl HubController {
    /// The «Transkription» switch. A fresh **Hub** reports off.
    pub fn transcription_enabled(&self) -> bool {
        self.config.transcription.enabled
    }

    /// Stores the «Transkription» switch at once. The saved value writes nothing. Off stops a
    /// running capture and drops its audio.
    pub fn set_transcription_enabled(&mut self, enabled: bool) -> Result<(), StoreError> {
        if self.config.transcription.enabled == enabled {
            return Ok(());
        }
        self.config.transcription.enabled = enabled;
        if !enabled {
            self.drop_call_transcript();
        }
        self.persist_config()
    }

    /// The chosen model. Without a choice: «Genau» with a GPU, «Schnell» without.
    pub fn transcript_model(&self) -> TranscriptModel {
        self.config
            .transcription
            .model
            .as_deref()
            .and_then(TranscriptModel::from_id)
            .unwrap_or_else(|| self.transcript_default_model())
    }

    /// Stores the model choice at once.
    pub fn set_transcript_model(&mut self, model: TranscriptModel) -> Result<(), StoreError> {
        if self.config.transcription.model.as_deref() == Some(model.id()) {
            return Ok(());
        }
        self.config.transcription.model = Some(model.id().into());
        self.persist_config()
    }

    /// «Schnell» and «Genau» with their file size, in **Settings** order.
    pub fn transcript_model_choices(&self) -> Vec<(TranscriptModel, String)> {
        TranscriptModel::ALL
            .into_iter()
            .map(|model| {
                let name = match (model, self.interface_language) {
                    (TranscriptModel::Fast, InterfaceLanguage::German) => "Schnell",
                    (TranscriptModel::Fast, InterfaceLanguage::English) => "Fast",
                    (TranscriptModel::Accurate, InterfaceLanguage::German) => "Genau",
                    (TranscriptModel::Accurate, InterfaceLanguage::English) => "Accurate",
                };
                (model, format!("{name} · {} MB", model.size_mb()))
            })
            .collect()
    }

    /// Where the file of `model` is: a refused or unchecked pick first, then a picked file, then
    /// the folder.
    pub(super) fn transcript_model_file(&self, model: TranscriptModel) -> Option<PathBuf> {
        if let Some(refused) = self.transcript_models.refused_picks.get(&model) {
            return Some(refused.clone());
        }
        if let Some(pending) = self.transcript_models.pending_picks.get(&model) {
            return Some(pending.clone());
        }
        self.config
            .transcription
            .model_files
            .iter()
            .find(|file| file.model == model.id())
            .map(|file| file.path.clone())
            .or_else(|| self.transcript_folder_file(model))
    }

    /// The status of `model`, read from its file now.
    pub fn transcript_model_status(&self, model: TranscriptModel) -> ModelStatus {
        if let Some(percent) = self.transcript_download_percent(model) {
            return ModelStatus::Downloading { percent };
        }
        let file = self.transcript_model_file(model);
        self.transcript_models.shelf.status(model, file.as_deref())
    }

    /// The status of `model` in the active **InterfaceLanguage**.
    pub fn transcript_model_status_label(&self, model: TranscriptModel) -> String {
        let german = self.interface_language == InterfaceLanguage::German;
        let word = |de: &str, en: &str| {
            if german {
                de.to_string()
            } else {
                en.to_string()
            }
        };
        match self.transcript_model_status(model) {
            ModelStatus::Missing => word("nicht vorhanden", "not there"),
            ModelStatus::Ready => word("bereit", "ready"),
            ModelStatus::FileMissing => word("Datei fehlt", "file missing"),
            ModelStatus::WrongHash => word("Prüfsumme falsch", "wrong checksum"),
            ModelStatus::Checking => word("wird geprüft", "checking"),
            ModelStatus::Downloading { percent } => word(
                &format!("lädt {percent} %"),
                &format!("downloading {percent} %"),
            ),
        }
    }

    /// «Vorhandene Datei wählen…»: uses `path` in place for `model` once its hash matches.
    /// The hash is read off the **Hub** tick; until then the status reads «wird geprüft».
    pub fn pick_transcript_model_file(
        &mut self,
        model: TranscriptModel,
        path: &std::path::Path,
    ) -> Result<ModelStatus, StoreError> {
        self.transcript_models.refused_picks.remove(&model);
        self.transcript_models
            .pending_picks
            .insert(model, path.to_path_buf());
        self.settle_transcript_picks()?;
        Ok(self.transcript_model_status(model))
    }

    /// Keeps a pick whose hash is known: a match is stored, anything else is refused.
    pub(super) fn settle_transcript_picks(&mut self) -> Result<(), StoreError> {
        let picks: Vec<(TranscriptModel, PathBuf)> =
            self.transcript_models.pending_picks.drain().collect();
        for (model, path) in picks {
            match self.transcript_models.shelf.status(model, Some(&path)) {
                ModelStatus::Checking => {
                    self.transcript_models.pending_picks.insert(model, path);
                }
                ModelStatus::Ready => {
                    let files = &mut self.config.transcription.model_files;
                    files.retain(|file| file.model != model.id());
                    files.push(TranscriptModelFileConfig {
                        model: model.id().into(),
                        path,
                    });
                    self.persist_config()?;
                }
                _ => {
                    self.transcript_models.refused_picks.insert(model, path);
                }
            }
        }
        Ok(())
    }

    /// Tests swap the real hasher for a stand-in that reads no model, hashing at once.
    #[cfg(test)]
    pub(crate) fn use_transcript_file_hasher(
        &mut self,
        hasher: Box<dyn xbabel_transcribe::FileHasher>,
    ) {
        self.transcript_models.shelf = xbabel_transcribe::ModelShelf::inline(hasher);
    }

    /// The «Transkription» row in the **Settings** navigation.
    pub(super) fn transcript_settings_area_entry(&self) -> SettingsAreaEntry {
        let (name, subtitle) = match self.interface_language {
            InterfaceLanguage::German => ("Transkription", "Lokales Whisper, Modell"),
            InterfaceLanguage::English => ("Transcription", "Local Whisper, model"),
        };
        SettingsAreaEntry {
            area: SettingsArea::Transcription,
            name: name.into(),
            subtitle: subtitle.into(),
            count_badge: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;
    use xbabel_transcribe::TranscriptModel;

    fn fresh_hub(language: &str) -> HubController {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        hub.resolve_interface_language(language);
        hub
    }

    #[test]
    fn settings_list_the_transkription_area_after_babelfish() {
        let hub = fresh_hub("de");
        let names: Vec<String> = hub
            .settings_areas()
            .into_iter()
            .map(|area| area.name)
            .collect();
        let babelfish = names.iter().position(|name| name == "Babelfish");
        let transcript = names.iter().position(|name| name == "Transkription");
        assert_eq!(transcript, babelfish.map(|index| index + 1));
    }

    #[test]
    fn a_fresh_hub_has_transcription_off() {
        let hub = fresh_hub("de");
        assert!(!hub.transcription_enabled());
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
    fn transcription_turned_on_stays_on_after_a_restart() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let mut hub = hub_with_config_at(&path, HubConfig::default());
        hub.set_transcription_enabled(true).expect("turn on");
        let reloaded = xbabel_store::load_config(&path).expect("reload");
        let hub = hub_with_config_at(&path, reloaded);
        assert!(hub.transcription_enabled());
    }

    /// Stand-in hasher: the file holds its own digest as text, so no model is read.
    struct DigestInFile;

    impl xbabel_transcribe::FileHasher for DigestInFile {
        fn sha256_hex(&self, path: &std::path::Path) -> std::io::Result<String> {
            Ok(std::fs::read_to_string(path)?.trim().to_string())
        }
    }

    const SMALL_Q5_1_SHA256: &str =
        "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb";

    #[test]
    fn picking_a_file_with_the_right_hash_reports_bereit() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("ggml-small-q5_1.bin");
        std::fs::write(&file, SMALL_Q5_1_SHA256).expect("write stand-in model");
        let mut hub = fresh_hub("de");
        hub.use_transcript_file_hasher(Box::new(DigestInFile));
        hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
            .expect("pick");
        assert_eq!(
            hub.transcript_model_status_label(TranscriptModel::Fast),
            "bereit"
        );
    }

    #[test]
    fn picking_a_file_with_a_wrong_hash_reports_pruefsumme_falsch() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("ggml-small-q5_1.bin");
        std::fs::write(&file, "0000").expect("write a damaged stand-in model");
        let mut hub = fresh_hub("de");
        hub.use_transcript_file_hasher(Box::new(DigestInFile));
        hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
            .expect("pick");
        assert_eq!(
            hub.transcript_model_status_label(TranscriptModel::Fast),
            "Prüfsumme falsch"
        );
    }

    #[test]
    fn a_picked_model_file_that_was_removed_reports_datei_fehlt() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("ggml-small-q5_1.bin");
        std::fs::write(&file, SMALL_Q5_1_SHA256).expect("write stand-in model");
        let mut hub = fresh_hub("de");
        hub.use_transcript_file_hasher(Box::new(DigestInFile));
        hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
            .expect("pick");
        std::fs::remove_file(&file).expect("remove the model file");
        assert_eq!(
            hub.transcript_model_status_label(TranscriptModel::Fast),
            "Datei fehlt"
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
    fn german_settings_search_finds_every_transkription_field() {
        let mut hub = fresh_hub("de");
        for query in [
            "Transkription",
            "Modell",
            "Vorhandene Datei wählen…",
            "Rechenwerk",
            "CPU-Kerne",
            "Sprache",
        ] {
            let labels = transcript_search_labels(&mut hub, query);
            assert!(
                labels.iter().any(|label| label == query),
                "{query}: {labels:?}"
            );
        }
    }

    #[test]
    fn english_settings_search_finds_every_transcription_field() {
        let mut hub = fresh_hub("en");
        for query in [
            "Transcription",
            "Model",
            "Choose existing file…",
            "Compute unit",
            "CPU cores",
            "Language",
        ] {
            let labels = transcript_search_labels(&mut hub, query);
            assert!(
                labels.iter().any(|label| label == query),
                "{query}: {labels:?}"
            );
        }
    }

    #[test]
    fn the_genau_model_choice_stays_after_a_restart() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let mut hub = hub_with_config_at(&path, HubConfig::default());
        hub.set_transcript_model(TranscriptModel::Accurate)
            .expect("choose Genau");
        let reloaded = xbabel_store::load_config(&path).expect("reload");
        let hub = hub_with_config_at(&path, reloaded);
        assert_eq!(hub.transcript_model(), TranscriptModel::Accurate);
    }

    #[test]
    fn english_model_choices_name_speed_and_size() {
        let hub = fresh_hub("en");
        let labels: Vec<String> = hub
            .transcript_model_choices()
            .into_iter()
            .map(|(_, label)| label)
            .collect();
        assert_eq!(labels, vec!["Fast · 190 MB", "Accurate · 574 MB"]);
    }

    #[test]
    fn ui_settings_draws_transkription_and_main_opens_the_file_chooser() {
        let studio = include_str!("../ui_settings/studio.rs");
        let pages = include_str!("../ui_settings/pages.rs");
        let main = include_str!("../main.rs");
        assert!(studio.contains("self.transcription_page(identified, cx)"));
        for call in [
            "hub.set_transcription_enabled(",
            "hub.set_transcript_model(",
            "hub.transcript_model_status_label(",
            "hub.set_transcript_compute(",
            "hub.transcript_gpu_line(",
            "hub.set_transcript_cpu_cores(",
            "hub.set_transcript_language(",
            "this.pick_transcript_path(TranscriptPick::ModelFile(model), cx)",
        ] {
            assert!(pages.contains(call), "pages.rs does not call {call}");
        }
        assert!(main.contains("cx.prompt_for_paths("));
        assert!(main.contains("view.hub.take_transcript_path(pick, path)"));
    }
}
