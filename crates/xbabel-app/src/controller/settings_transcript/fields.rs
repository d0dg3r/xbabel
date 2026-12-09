//! The fields of the **Settings** area «Transkription» in page order, and their labels in both
//! **InterfaceLanguage**s. The **Settings** search matches these labels.

use super::*;

/// «Transkription» top to bottom.
pub(in crate::controller) fn transcript_settings_fields() -> Vec<SettingsField> {
    vec![
        SettingsField::TranscriptionEnabled,
        SettingsField::TranscriptionModel,
        SettingsField::TranscriptionModelFolder,
        SettingsField::TranscriptionModelFile,
        SettingsField::TranscriptionCompute,
        SettingsField::TranscriptionCpuCores,
        SettingsField::TranscriptionLanguage,
        SettingsField::TranscriptionStartMode,
        SettingsField::TranscriptionFallback,
        SettingsField::TranscriptionRequestLanguage,
        SettingsField::TranscriptionWriteMode,
        SettingsField::TranscriptionRetention,
        SettingsField::TranscriptionAccounts,
        SettingsField::TranscriptionStorage,
    ]
}

/// German and English label of a «Transkription» field; empty for a field of another area.
pub(in crate::controller) fn transcript_field_labels(
    field: SettingsField,
) -> (&'static str, &'static str) {
    match field {
        SettingsField::TranscriptionEnabled => ("Transkription", "Transcription"),
        SettingsField::TranscriptionModel => ("Modell", "Model"),
        SettingsField::TranscriptionModelFolder => ("Modellordner", "Model folder"),
        SettingsField::TranscriptionModelFile => {
            ("Vorhandene Datei wählen…", "Choose existing file…")
        }
        SettingsField::TranscriptionCompute => ("Rechenwerk", "Compute unit"),
        SettingsField::TranscriptionCpuCores => ("CPU-Kerne", "CPU cores"),
        SettingsField::TranscriptionLanguage => ("Sprache", "Language"),
        SettingsField::TranscriptionStartMode => ("Startmodus", "Start mode"),
        SettingsField::TranscriptionFallback => {
            ("Rückfall auf eigene Stimme", "Fall back to own voice")
        }
        SettingsField::TranscriptionRequestLanguage => ("Sprache der Anfrage", "Request language"),
        SettingsField::TranscriptionWriteMode => ("Transkript schreiben", "Write transcript"),
        SettingsField::TranscriptionRetention => ("Aufbewahren", "Keep"),
        SettingsField::TranscriptionAccounts => ("Pro Account", "Per Account"),
        SettingsField::TranscriptionStorage => ("Speicher", "Storage"),
        _ => ("", ""),
    }
}
