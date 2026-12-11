//! **DraftProposal**s von **Babelfish**: zwei Chat-Antworten und ein CalendarCreate.

use chrono::{Datelike, Duration, Local};
use xbabel_core::domain::{ContextKind, DraftProposal, DraftProposalKind};
use xbabel_store::{DraftStore, SqliteHubStore};

use crate::events::local_epoch;
use crate::fixtures::{CALDAV_WORK, MATRIX, TEAMS, account};
use crate::language::{SeedLanguage, tr};

fn chat_reply(id: &str, context: ContextKind, acc: &str, chat: &str, body: &str) -> DraftProposal {
    DraftProposal {
        id: id.into(),
        kind: DraftProposalKind::ChatReply,
        context_id: context,
        account_id: account(acc),
        conversation_id: Some(chat.into()),
        body: body.into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    }
}

/// Kick-off am nächsten Montag, 10–11 Uhr.
fn kick_off(language: SeedLanguage) -> DraftProposal {
    let today = Local::now().date_naive();
    let next_monday = today + Duration::days(7 - i64::from(today.weekday().num_days_from_monday()));
    DraftProposal {
        id: "seed-draft-event-q1".into(),
        kind: DraftProposalKind::CalendarCreate,
        context_id: ContextKind::Work,
        account_id: account(CALDAV_WORK),
        conversation_id: None,
        body: tr(
            "Vorschlag aus dem Chat «Projekt Nordlicht».",
            "Suggested from the chat “Project Northern Lights”.",
        )
        .get(language)
        .into(),
        event_id: None,
        title: Some(
            tr(
                "Kick-off Nordlicht Phase 2",
                "Kick-off Northern Lights phase 2",
            )
            .get(language)
            .into(),
        ),
        start_epoch_secs: Some(local_epoch(next_monday, 10, 0)),
        end_epoch_secs: Some(local_epoch(next_monday, 11, 0)),
        description: Some(
            tr(
                "Ziele und Rollen für Phase 2 klären.",
                "Agree on goals and roles for phase 2.",
            )
            .get(language)
            .into(),
        ),
        location: Some(tr("Raum Eiger", "Room Eiger").get(language).into()),
    }
}

pub(crate) fn seed_drafts(
    store: &mut SqliteHubStore,
    language: SeedLanguage,
) -> Result<(), String> {
    let drafts = [
        chat_reply(
            "seed-draft-reply-anna",
            ContextKind::Work,
            TEAMS,
            "seed-chat-anna",
            tr(
                "Danke Anna, ich schaue mir die Folien bis morgen früh an.",
                "Thanks Anna, I'll go through the slides by tomorrow morning.",
            )
            .get(language),
        ),
        kick_off(language),
        chat_reply(
            "seed-draft-reply-eva",
            ContextKind::Personal,
            MATRIX,
            "seed-chat-eva",
            tr(
                "Sehr gerne, ich bringe Zopf mit!",
                "I'd love to, I'll bring fresh bread!",
            )
            .get(language),
        ),
    ];
    for draft in &drafts {
        store
            .create_draft(draft)
            .map_err(|e| format!("draft {}: {e}", draft.id))?;
    }
    Ok(())
}
