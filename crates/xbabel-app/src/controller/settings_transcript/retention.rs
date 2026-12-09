//! What «Transkription» keeps: «Aufbewahren» (always, or 30 / 90 / 365 days, applied at **Hub**
//! start and once a day), «Speicher» (models and **Transcript**s in MB) and «Alle Transkripte
//! löschen» after a confirmation. The time comes from the **Hub** tick, never from a clock here.

use super::*;

const DAY_SECS: i64 = 86_400;

/// «Aufbewahren»: how long a **Transcript** stays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptRetention {
    /// «Immer».
    Forever,
    /// Deleted once its **Call** is older than this many days.
    Days(u16),
}

/// What the **Hub** remembers about keeping **Transcript**s besides the configuration.
#[derive(Default)]
pub(crate) struct TranscriptKeeping {
    /// When the last retention pass ran, from the **Hub** tick; `None` before the first.
    last_pass_epoch_secs: Option<i64>,
    /// «Alle Transkripte löschen» was pressed and waits for the confirmation.
    delete_all_asked: bool,
}

/// «Speicher»: what models and **Transcript**s take on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TranscriptStorage {
    pub models_bytes: u64,
    /// The text of every stored **Transcript**.
    pub transcripts_bytes: u64,
}

impl HubController {
    /// The chosen «Aufbewahren». A fresh **Hub** reports «Immer».
    pub fn transcript_retention(&self) -> TranscriptRetention {
        match self.config.transcription.retention_days {
            Some(days) => TranscriptRetention::Days(days),
            None => TranscriptRetention::Forever,
        }
    }

    /// Stores «Aufbewahren» at once; the next retention pass applies it.
    pub fn set_transcript_retention(
        &mut self,
        retention: TranscriptRetention,
    ) -> Result<(), StoreError> {
        let stored = match retention {
            TranscriptRetention::Forever => None,
            TranscriptRetention::Days(days) => Some(days),
        };
        if self.config.transcription.retention_days == stored {
            return Ok(());
        }
        self.config.transcription.retention_days = stored;
        self.transcript_keeping.last_pass_epoch_secs = None;
        self.persist_config()
    }

    /// The retention pass, called by the **Hub** tick with its time: it runs on the first tick
    /// and then once a day, and deletes **Transcript**s whose **Call** started before the chosen
    /// age. A **Transcript** without a start time stays.
    pub fn apply_transcript_retention(&mut self, now_epoch_secs: i64) -> Result<(), StoreError> {
        if let Some(last) = self.transcript_keeping.last_pass_epoch_secs
            && now_epoch_secs - last < DAY_SECS
        {
            return Ok(());
        }
        self.transcript_keeping.last_pass_epoch_secs = Some(now_epoch_secs);
        let TranscriptRetention::Days(days) = self.transcript_retention() else {
            return Ok(());
        };
        let oldest_kept = now_epoch_secs - i64::from(days) * DAY_SECS;
        let expired: Vec<i64> = self
            .stored_transcripts()
            .iter()
            .filter(|transcript| {
                transcript
                    .call_started_epoch_secs
                    .is_some_and(|started| started < oldest_kept)
            })
            .map(|transcript| transcript.id)
            .collect();
        for id in expired {
            self.delete_transcript(id)?;
        }
        Ok(())
    }

    /// «Speicher» now.
    pub fn transcript_storage(&self) -> TranscriptStorage {
        let transcripts_bytes = self
            .stored_transcripts()
            .iter()
            .flat_map(|transcript| &transcript.segments)
            .map(|line| line.text.len() as u64)
            .sum();
        let models_bytes = TranscriptModel::ALL
            .into_iter()
            .filter(|model| self.transcript_model_status(*model) == ModelStatus::Ready)
            .filter_map(|model| self.transcript_model_file(model))
            .filter_map(|file| std::fs::metadata(file).ok())
            .map(|meta| meta.len())
            .sum();
        TranscriptStorage {
            models_bytes,
            transcripts_bytes,
        }
    }

    /// «Alle Transkripte löschen»: deletes nothing yet, the confirmation follows.
    pub fn ask_delete_all_transcripts(&mut self) {
        self.transcript_keeping.delete_all_asked = true;
    }

    /// The confirmation of «Alle Transkripte löschen»: deletes every stored **Transcript**.
    /// Without «Alle Transkripte löschen» first it deletes nothing.
    pub fn confirm_delete_all_transcripts(&mut self) -> Result<(), StoreError> {
        if !std::mem::take(&mut self.transcript_keeping.delete_all_asked) {
            return Ok(());
        }
        let ids: Vec<i64> = self
            .stored_transcripts()
            .iter()
            .map(|transcript| transcript.id)
            .collect();
        for id in ids {
            self.delete_transcript(id)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
