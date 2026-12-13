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
    /// The last pass failed; its error is recorded once, not on every retrying tick.
    pass_failing: bool,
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

    /// «Immer», «30 Tage», «90 Tage», «365 Tage».
    pub fn transcript_retention_choices(&self) -> Vec<(TranscriptRetention, String)> {
        let (forever, days) = match self.interface_language {
            InterfaceLanguage::German => ("Immer", "Tage"),
            InterfaceLanguage::English => ("Forever", "days"),
        };
        let mut choices = vec![(TranscriptRetention::Forever, forever.to_string())];
        choices.extend(
            [30, 90, 365]
                .map(|count| (TranscriptRetention::Days(count), format!("{count} {days}"))),
        );
        choices
    }

    /// The retention pass, called by the **Hub** tick with its time: it runs on the first tick
    /// and then once a day (again on the next tick after a failed delete), and deletes **Transcript**s whose **Call** started before the chosen
    /// age. A **Transcript** without a start time stays.
    pub fn apply_transcript_retention(&mut self, now_epoch_secs: i64) -> Result<(), StoreError> {
        if let Some(last) = self.transcript_keeping.last_pass_epoch_secs
            && now_epoch_secs - last < DAY_SECS
        {
            return Ok(());
        }
        let TranscriptRetention::Days(days) = self.transcript_retention() else {
            self.transcript_keeping.last_pass_epoch_secs = Some(now_epoch_secs);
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
            if let Err(err) = self.delete_transcript(id) {
                if !std::mem::replace(&mut self.transcript_keeping.pass_failing, true) {
                    self.note_failed_write("delete_transcript", &err);
                }
                return Err(err);
            }
        }
        self.transcript_keeping.pass_failing = false;
        // Only a pass whose deletes all went through counts: a failed one runs on the next tick.
        self.transcript_keeping.last_pass_epoch_secs = Some(now_epoch_secs);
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

    /// «Speicher» as one line: `Modelle 190.0 MB · Transkripte 0.1 MB`.
    pub fn transcript_storage_line(&self) -> String {
        let storage = self.transcript_storage();
        let mb = |bytes: u64| bytes as f64 / 1_000_000.0;
        let (models, transcripts) = match self.interface_language {
            InterfaceLanguage::German => ("Modelle", "Transkripte"),
            InterfaceLanguage::English => ("Models", "Transcripts"),
        };
        format!(
            "{models} {:.1} MB · {transcripts} {:.1} MB",
            mb(storage.models_bytes),
            mb(storage.transcripts_bytes)
        )
    }

    /// «Alle Transkripte löschen»: deletes nothing yet, the confirmation follows.
    pub fn ask_delete_all_transcripts(&mut self) {
        self.transcript_keeping.delete_all_asked = true;
    }

    /// The question under «Alle Transkripte löschen» while it waits for the confirmation.
    pub fn transcript_delete_all_question(&self) -> Option<String> {
        let count = self.stored_transcripts().len();
        self.transcript_keeping
            .delete_all_asked
            .then(|| match self.interface_language {
                InterfaceLanguage::German => format!("{count} Transkripte endgültig löschen?"),
                InterfaceLanguage::English => format!("Delete {count} transcripts for good?"),
            })
    }

    /// The button «Alle Transkripte löschen», then «Löschen» and «Abbrechen» of its question.
    pub fn transcript_delete_all_labels(&self) -> [&'static str; 3] {
        match self.interface_language {
            InterfaceLanguage::German => ["Alle Transkripte löschen", "Löschen", "Abbrechen"],
            InterfaceLanguage::English => ["Delete all transcripts", "Delete", "Cancel"],
        }
    }

    /// «Abbrechen» under the question: nothing is deleted.
    pub fn cancel_delete_all_transcripts(&mut self) {
        self.transcript_keeping.delete_all_asked = false;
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
            self.delete_transcript(id)
                .inspect_err(|err| self.note_failed_write("delete_transcript", err))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
