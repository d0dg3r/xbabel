//! SQLite persistence for **Transcript**s of native **Call**s (outside **HubBackup**, ADR-0036).
//!
//! Only text is stored. The audio of a **Call** never reaches this file.

use crate::{SqliteHubStore, StoreError, TranscriptStore};
use rusqlite::params;
use xbabel_core::{
    AccountId, Transcript, TranscriptConsent, TranscriptConsentAnswer, TranscriptConsentWay,
    TranscriptSegment, TranscriptSide,
};

impl SqliteHubStore {
    pub(crate) fn init_transcript_schema(&self) -> Result<(), StoreError> {
        self.conn
            .execute_batch(
                "
                CREATE TABLE IF NOT EXISTS transcripts (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    account_id TEXT NOT NULL,
                    conversation_id TEXT NOT NULL,
                    call_started_epoch_secs INTEGER
                );
                CREATE TABLE IF NOT EXISTS transcript_segments (
                    transcript_id INTEGER NOT NULL
                        REFERENCES transcripts (id) ON DELETE CASCADE,
                    position INTEGER NOT NULL,
                    offset_ms INTEGER NOT NULL,
                    side TEXT NOT NULL,
                    text TEXT NOT NULL,
                    speaker TEXT,
                    PRIMARY KEY (transcript_id, position)
                );
                CREATE TABLE IF NOT EXISTS transcript_consents (
                    transcript_id INTEGER NOT NULL
                        REFERENCES transcripts (id) ON DELETE CASCADE,
                    position INTEGER NOT NULL,
                    participant_id TEXT NOT NULL,
                    display_name TEXT NOT NULL,
                    answer TEXT NOT NULL,
                    way TEXT,
                    answered_epoch_secs INTEGER,
                    PRIMARY KEY (transcript_id, position)
                );
                ",
            )
            .map_err(|err| StoreError::new(format!("init transcript schema failed: {err}")))?;
        // A store from before the dominant speaker label has no `speaker` column yet.
        let has_speaker = self
            .conn
            .prepare("SELECT speaker FROM transcript_segments LIMIT 0")
            .is_ok();
        if !has_speaker {
            self.conn
                .execute(
                    "ALTER TABLE transcript_segments ADD COLUMN speaker TEXT",
                    [],
                )
                .map_err(|err| StoreError::new(format!("add transcript speaker failed: {err}")))?;
        }
        Ok(())
    }
}

fn side_code(side: TranscriptSide) -> &'static str {
    match side {
        TranscriptSide::Own => "own",
        TranscriptSide::Remote => "remote",
    }
}

fn side_from_code(code: &str) -> TranscriptSide {
    match code {
        "own" => TranscriptSide::Own,
        _ => TranscriptSide::Remote,
    }
}

fn answer_code(answer: TranscriptConsentAnswer) -> &'static str {
    match answer {
        TranscriptConsentAnswer::Waiting => "waiting",
        TranscriptConsentAnswer::Agreed => "agreed",
        TranscriptConsentAnswer::Refused => "refused",
    }
}

fn answer_from_code(code: &str) -> TranscriptConsentAnswer {
    match code {
        "agreed" => TranscriptConsentAnswer::Agreed,
        "refused" => TranscriptConsentAnswer::Refused,
        _ => TranscriptConsentAnswer::Waiting,
    }
}

fn way_code(way: TranscriptConsentWay) -> &'static str {
    match way {
        TranscriptConsentWay::Reply => "reply",
        TranscriptConsentWay::Reaction => "reaction",
        TranscriptConsentWay::Spoken => "spoken",
    }
}

fn way_from_code(code: &str) -> Option<TranscriptConsentWay> {
    match code {
        "reply" => Some(TranscriptConsentWay::Reply),
        "reaction" => Some(TranscriptConsentWay::Reaction),
        "spoken" => Some(TranscriptConsentWay::Spoken),
        _ => None,
    }
}

impl TranscriptStore for SqliteHubStore {
    fn save_transcript(&mut self, transcript: &Transcript) -> Result<i64, StoreError> {
        let error =
            |err: rusqlite::Error| StoreError::new(format!("save transcript failed: {err}"));
        let tx = self.conn.transaction().map_err(error)?;
        tx.execute(
            "INSERT INTO transcripts (account_id, conversation_id, call_started_epoch_secs)
             VALUES (?1, ?2, ?3)",
            params![
                transcript.account_id.0,
                transcript.conversation_id,
                transcript.call_started_epoch_secs
            ],
        )
        .map_err(error)?;
        let id = tx.last_insert_rowid();
        for (position, segment) in transcript.segments.iter().enumerate() {
            tx.execute(
                "INSERT INTO transcript_segments
                     (transcript_id, position, offset_ms, side, text, speaker)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    id,
                    position as i64,
                    segment.offset_ms as i64,
                    side_code(segment.side),
                    segment.text,
                    segment.speaker
                ],
            )
            .map_err(error)?;
        }
        for (position, consent) in transcript.consents.iter().enumerate() {
            tx.execute(
                "INSERT INTO transcript_consents (transcript_id, position, participant_id,
                     display_name, answer, way, answered_epoch_secs)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    id,
                    position as i64,
                    consent.participant_id,
                    consent.display_name,
                    answer_code(consent.answer),
                    consent.way.map(way_code),
                    consent.answered_epoch_secs
                ],
            )
            .map_err(error)?;
        }
        tx.commit().map_err(error)?;
        Ok(id)
    }

    fn list_transcripts(&self) -> Result<Vec<Transcript>, StoreError> {
        let error =
            |err: rusqlite::Error| StoreError::new(format!("list transcripts failed: {err}"));
        let mut heads = self
            .conn
            .prepare(
                "SELECT id, account_id, conversation_id, call_started_epoch_secs
                 FROM transcripts ORDER BY id",
            )
            .map_err(error)?;
        let mut transcripts: Vec<Transcript> = heads
            .query_map([], |row| {
                Ok(Transcript {
                    id: row.get(0)?,
                    account_id: AccountId(row.get(1)?),
                    conversation_id: row.get(2)?,
                    call_started_epoch_secs: row.get(3)?,
                    segments: Vec::new(),
                    consents: Vec::new(),
                })
            })
            .map_err(error)?
            .collect::<Result<_, _>>()
            .map_err(error)?;
        let mut lines = self
            .conn
            .prepare(
                "SELECT offset_ms, side, text, speaker FROM transcript_segments
                 WHERE transcript_id = ?1 ORDER BY position",
            )
            .map_err(error)?;
        let mut consents = self
            .conn
            .prepare(
                "SELECT participant_id, display_name, answer, way, answered_epoch_secs
                 FROM transcript_consents WHERE transcript_id = ?1 ORDER BY position",
            )
            .map_err(error)?;
        for transcript in &mut transcripts {
            transcript.segments = lines
                .query_map([transcript.id], |row| {
                    let side: String = row.get(1)?;
                    Ok(TranscriptSegment {
                        offset_ms: row.get::<_, i64>(0)?.max(0) as u64,
                        side: side_from_code(&side),
                        speaker: row.get(3)?,
                        text: row.get(2)?,
                    })
                })
                .map_err(error)?
                .collect::<Result<_, _>>()
                .map_err(error)?;
            transcript.consents = consents
                .query_map([transcript.id], |row| {
                    let answer: String = row.get(2)?;
                    let way: Option<String> = row.get(3)?;
                    Ok(TranscriptConsent {
                        participant_id: row.get(0)?,
                        display_name: row.get(1)?,
                        answer: answer_from_code(&answer),
                        way: way.as_deref().and_then(way_from_code),
                        answered_epoch_secs: row.get(4)?,
                    })
                })
                .map_err(error)?
                .collect::<Result<_, _>>()
                .map_err(error)?;
        }
        Ok(transcripts)
    }

    fn delete_transcript(&mut self, id: i64) -> Result<(), StoreError> {
        let error =
            |err: rusqlite::Error| StoreError::new(format!("delete transcript failed: {err}"));
        let tx = self.conn.transaction().map_err(error)?;
        tx.execute(
            "DELETE FROM transcript_segments WHERE transcript_id = ?1",
            [id],
        )
        .map_err(error)?;
        tx.execute(
            "DELETE FROM transcript_consents WHERE transcript_id = ?1",
            [id],
        )
        .map_err(error)?;
        tx.execute("DELETE FROM transcripts WHERE id = ?1", [id])
            .map_err(error)?;
        tx.commit().map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn own_line(offset_ms: u64, text: &str) -> TranscriptSegment {
        TranscriptSegment {
            offset_ms,
            side: TranscriptSide::Own,
            speaker: None,
            text: text.into(),
        }
    }

    #[test]
    fn a_saved_transcript_lists_with_its_lines_in_order() {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        let transcript = Transcript {
            id: 0,
            account_id: AccountId("work".into()),
            conversation_id: "19:ada".into(),
            call_started_epoch_secs: Some(1_700_000_000),
            segments: vec![own_line(0, "Hallo"), own_line(2_500, "Bis morgen")],
            consents: Vec::new(),
        };
        let id = store.save_transcript(&transcript).expect("save");
        let listed = store.list_transcripts().expect("list");
        assert_eq!(listed, vec![Transcript { id, ..transcript }]);
    }

    #[test]
    fn a_deleted_transcript_is_gone_with_its_lines() {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        let id = store
            .save_transcript(&Transcript {
                id: 0,
                account_id: AccountId("work".into()),
                conversation_id: "19:ada".into(),
                call_started_epoch_secs: None,
                segments: vec![own_line(0, "Hallo")],
                consents: Vec::new(),
            })
            .expect("save");
        store.delete_transcript(id).expect("delete");
        assert!(store.list_transcripts().expect("list").is_empty());
    }

    #[test]
    fn a_remote_line_keeps_its_speaker_in_the_store() {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        let line = TranscriptSegment {
            offset_ms: 5_000,
            side: TranscriptSide::Remote,
            speaker: Some("Linus".into()),
            text: "Ton 50".into(),
        };
        store
            .save_transcript(&Transcript {
                id: 0,
                account_id: AccountId("jitsi".into()),
                conversation_id: "jitsi:0".into(),
                call_started_epoch_secs: None,
                segments: vec![line.clone()],
                consents: Vec::new(),
            })
            .expect("save");
        let listed = store.list_transcripts().expect("list");
        assert_eq!(listed[0].segments, vec![line]);
    }
}
