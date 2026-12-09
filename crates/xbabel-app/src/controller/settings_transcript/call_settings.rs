//! How «Transkription» behaves in a **Call**: «Startmodus», «Rückfall auf eigene Stimme»,
//! «Sprache der Anfrage» and «Transkript schreiben». *Whole call* as start mode only prepares
//! the request; the user still sends it (ADR-0013).

use super::*;

/// «Startmodus»: what a **Call** starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptStartMode {
    /// «Aus»: nothing until the user clicks.
    Off,
    /// «Eigene Stimme»: the microphone only.
    OwnVoice,
    /// «Ganzer Call»: the request is prepared, never sent by itself.
    WholeCall,
}

impl HubController {
    /// The chosen «Startmodus». A fresh **Hub** reports «Aus».
    pub fn transcript_start_mode(&self) -> TranscriptStartMode {
        match self.config.transcription.start_mode.as_deref() {
            Some("own") => TranscriptStartMode::OwnVoice,
            Some("whole") => TranscriptStartMode::WholeCall,
            _ => TranscriptStartMode::Off,
        }
    }

    /// Stores «Startmodus» at once.
    pub fn set_transcript_start_mode(
        &mut self,
        mode: TranscriptStartMode,
    ) -> Result<(), StoreError> {
        let stored = match mode {
            TranscriptStartMode::Off => None,
            TranscriptStartMode::OwnVoice => Some("own".to_string()),
            TranscriptStartMode::WholeCall => Some("whole".to_string()),
        };
        if self.config.transcription.start_mode == stored {
            return Ok(());
        }
        self.config.transcription.start_mode = stored;
        self.persist_config()
    }
}
