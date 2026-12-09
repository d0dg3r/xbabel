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

/// «Sprache der Anfrage»: the language of the consent request the others read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptRequestLanguage {
    /// «Deutsch + English».
    Both,
    German,
    English,
}

/// «Transkript schreiben»: when the speech run of a finished **Call** starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptWriteMode {
    /// «Gleich nach dem Call».
    AfterCall,
    /// «Nur auf Klick»: the audio waits in memory for «Jetzt schreiben».
    OnClick,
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

    /// «Aus», «Eigene Stimme», «Ganzer Call».
    pub fn transcript_start_mode_choices(&self) -> Vec<(TranscriptStartMode, String)> {
        let labels = match self.interface_language {
            InterfaceLanguage::German => ["Aus", "Eigene Stimme", "Ganzer Call"],
            InterfaceLanguage::English => ["Off", "Own voice", "Whole call"],
        };
        [
            TranscriptStartMode::Off,
            TranscriptStartMode::OwnVoice,
            TranscriptStartMode::WholeCall,
        ]
        .into_iter()
        .zip(labels)
        .map(|(mode, label)| (mode, label.to_string()))
        .collect()
    }

    /// «Rückfall auf eigene Stimme»: while *Whole call* is not allowed, the microphone still
    /// counts. A fresh **Hub** reports on.
    pub fn transcript_own_voice_fallback(&self) -> bool {
        self.config.transcription.own_voice_fallback.unwrap_or(true)
    }

    /// Stores «Rückfall auf eigene Stimme» at once.
    pub fn set_transcript_own_voice_fallback(&mut self, on: bool) -> Result<(), StoreError> {
        let stored = (!on).then_some(false);
        if self.config.transcription.own_voice_fallback == stored {
            return Ok(());
        }
        self.config.transcription.own_voice_fallback = stored;
        self.persist_config()
    }

    /// The chosen «Sprache der Anfrage». A fresh **Hub** reports «Deutsch + English».
    pub fn transcript_request_language(&self) -> TranscriptRequestLanguage {
        match self.config.transcription.request_language.as_deref() {
            Some("de") => TranscriptRequestLanguage::German,
            Some("en") => TranscriptRequestLanguage::English,
            _ => TranscriptRequestLanguage::Both,
        }
    }

    /// Stores «Sprache der Anfrage» at once.
    pub fn set_transcript_request_language(
        &mut self,
        language: TranscriptRequestLanguage,
    ) -> Result<(), StoreError> {
        let stored = match language {
            TranscriptRequestLanguage::Both => None,
            TranscriptRequestLanguage::German => Some("de".to_string()),
            TranscriptRequestLanguage::English => Some("en".to_string()),
        };
        if self.config.transcription.request_language == stored {
            return Ok(());
        }
        self.config.transcription.request_language = stored;
        self.persist_config()
    }

    /// «Deutsch + English», «Deutsch», «English»: language names stay in their own language.
    pub fn transcript_request_language_choices(&self) -> Vec<(TranscriptRequestLanguage, String)> {
        vec![
            (TranscriptRequestLanguage::Both, "Deutsch + English".into()),
            (TranscriptRequestLanguage::German, "Deutsch".into()),
            (TranscriptRequestLanguage::English, "English".into()),
        ]
    }

    /// The chosen «Transkript schreiben». A fresh **Hub** reports «Gleich nach dem Call».
    pub fn transcript_write_mode(&self) -> TranscriptWriteMode {
        match self.config.transcription.write_mode.as_deref() {
            Some("on_click") => TranscriptWriteMode::OnClick,
            _ => TranscriptWriteMode::AfterCall,
        }
    }

    /// Stores «Transkript schreiben» at once.
    pub fn set_transcript_write_mode(
        &mut self,
        mode: TranscriptWriteMode,
    ) -> Result<(), StoreError> {
        let stored = (mode == TranscriptWriteMode::OnClick).then(|| "on_click".to_string());
        if self.config.transcription.write_mode == stored {
            return Ok(());
        }
        self.config.transcription.write_mode = stored;
        self.persist_config()
    }

    /// «Gleich nach dem Call», «Nur auf Klick».
    pub fn transcript_write_mode_choices(&self) -> Vec<(TranscriptWriteMode, String)> {
        let (after, on_click) = match self.interface_language {
            InterfaceLanguage::German => ("Gleich nach dem Call", "Nur auf Klick"),
            InterfaceLanguage::English => ("Right after the call", "Only on click"),
        };
        vec![
            (TranscriptWriteMode::AfterCall, after.into()),
            (TranscriptWriteMode::OnClick, on_click.into()),
        ]
    }

    /// The request exactly as the others will read it, with a stand-in for the **Account** name.
    pub fn transcript_request_preview(&self) -> String {
        let name = match self.interface_language {
            InterfaceLanguage::German => "<Account-Name>",
            InterfaceLanguage::English => "<Account name>",
        };
        self.transcript_consent_request(name, self.transcript_request_language())
    }
}

#[cfg(test)]
mod tests;
