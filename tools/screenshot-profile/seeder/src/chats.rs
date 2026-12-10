//! **Conversation**s und **Channel**s: nur die Listen-Zusammenfassung (letzte Zeile, Ungelesen),
//! keine Nachrichten. Ein offener Nachrichtenstrom braucht einen live **Provider**.

use xbabel_core::domain::{
    ChannelSummary, ContextKind, ConversationKind, ConversationSummary, PresenceStatus,
};
use xbabel_store::{HubStore, SqliteHubStore};

use crate::fixtures::{MATRIX, TEAMS, account, contact_email};
use crate::language::{SeedLanguage, Tr, tr};

/// Eine **Conversation**-Zeile; `direct` ist der Kontakt-Slug bei einer Direct.
struct Chat {
    id: &'static str,
    account: &'static str,
    kind: ConversationKind,
    title: Tr,
    unread: u32,
    latest: Tr,
    from_self: bool,
    presence: Option<PresenceStatus>,
    direct: Option<&'static str>,
}

const CHATS: &[Chat] = &[
    Chat {
        id: "seed-chat-anna",
        account: TEAMS,
        kind: ConversationKind::Direct,
        title: tr("Anna Beispiel", "Anna Example"),
        unread: 2,
        latest: tr(
            "Hast du die Folien für morgen schon gesehen?",
            "Have you seen the slides for tomorrow yet?",
        ),
        from_self: false,
        presence: Some(PresenceStatus::Available),
        direct: Some("anna"),
    },
    Chat {
        id: "seed-chat-ben",
        account: TEAMS,
        kind: ConversationKind::Direct,
        title: tr("Ben Muster", "Ben Sample"),
        unread: 0,
        latest: tr("Passt, bis morgen!", "Sounds good, see you tomorrow!"),
        from_self: true,
        presence: Some(PresenceStatus::Busy),
        direct: Some("ben"),
    },
    Chat {
        id: "seed-chat-clara",
        account: TEAMS,
        kind: ConversationKind::Direct,
        title: tr("Clara Exempel", "Clara Specimen"),
        unread: 0,
        latest: tr(
            "Ich bin ab 14 Uhr wieder erreichbar.",
            "I'm back from 2 pm.",
        ),
        from_self: false,
        presence: Some(PresenceStatus::Away),
        direct: Some("clara"),
    },
    Chat {
        id: "seed-group-nordlicht",
        account: TEAMS,
        kind: ConversationKind::Group,
        title: tr("Projekt Nordlicht", "Project Northern Lights"),
        unread: 5,
        latest: tr(
            "David: Das Protokoll liegt im Ordner.",
            "David: The minutes are in the folder.",
        ),
        from_self: false,
        presence: None,
        direct: None,
    },
    Chat {
        id: "seed-group-nameless",
        account: TEAMS,
        kind: ConversationKind::Group,
        title: tr("", ""),
        unread: 1,
        latest: tr("Ben: Ich bringe Kaffee mit.", "Ben: I'll bring coffee."),
        from_self: false,
        presence: None,
        direct: None,
    },
    Chat {
        id: "seed-meeting-review",
        account: TEAMS,
        kind: ConversationKind::MeetingChat,
        title: tr("Sprint-Review", "Sprint review"),
        unread: 0,
        latest: tr(
            "Danke allen, bis nächste Woche.",
            "Thanks all, see you next week.",
        ),
        from_self: true,
        presence: None,
        direct: None,
    },
    Chat {
        id: "seed-chat-eva",
        account: MATRIX,
        kind: ConversationKind::Direct,
        title: tr("Eva Fiktiv", "Eva Fiction"),
        unread: 1,
        latest: tr(
            "Kommst du am Sonntag zum Brunch?",
            "Are you coming to brunch on Sunday?",
        ),
        from_self: false,
        presence: Some(PresenceStatus::Available),
        direct: Some("eva"),
    },
    Chat {
        id: "seed-chat-felix",
        account: MATRIX,
        kind: ConversationKind::Direct,
        title: tr("Felix Platzhalter", "Felix Placeholder"),
        unread: 0,
        latest: tr(
            "Foto vom Ausflug geschickt.",
            "Sent the photo from the trip.",
        ),
        from_self: false,
        presence: Some(PresenceStatus::Offline),
        direct: Some("felix"),
    },
    Chat {
        id: "seed-group-familie",
        account: MATRIX,
        kind: ConversationKind::Group,
        title: tr("Familie", "Family"),
        unread: 3,
        latest: tr(
            "Greta: Wer bringt den Kuchen?",
            "Greta: Who is bringing the cake?",
        ),
        from_self: false,
        presence: None,
        direct: None,
    },
];

pub(crate) fn seed_conversations(
    store: &mut SqliteHubStore,
    language: SeedLanguage,
) -> Result<(), String> {
    for chat in CHATS {
        let context = if chat.account == TEAMS {
            ContextKind::Work
        } else {
            ContextKind::Personal
        };
        store
            .upsert_conversation(&ConversationSummary {
                id: chat.id.into(),
                account_id: account(chat.account),
                context,
                kind: chat.kind,
                title: chat.title.get(language).into(),
                unread_count: chat.unread,
                latest_line: chat.latest.get(language).into(),
                latest_from_self: chat.from_self,
                presence: chat.presence,
                direct_participant_email: chat
                    .direct
                    .and_then(|slug| contact_email(slug, language)),
                direct_participant_id: chat.direct.map(|slug| format!("seed-participant-{slug}")),
            })
            .map_err(|e| format!("conversation: {e}"))?;
    }
    Ok(())
}

pub(crate) fn seed_channels(
    store: &mut SqliteHubStore,
    language: SeedLanguage,
) -> Result<(), String> {
    for (id, title, unread, latest) in [
        (
            "seed-channel-allgemein",
            tr("Allgemein", "General"),
            0,
            tr("Willkommen im Team!", "Welcome to the team!"),
        ),
        (
            "seed-channel-entwicklung",
            tr("Entwicklung", "Development"),
            4,
            tr(
                "Build auf main ist wieder grün.",
                "Build on main is green again.",
            ),
        ),
        (
            "seed-channel-ankuendigungen",
            tr("Ankündigungen", "Announcements"),
            1,
            tr(
                "Büro am 24.12. geschlossen.",
                "Office closed on 24 December.",
            ),
        ),
    ] {
        store
            .upsert_channel(&ChannelSummary {
                id: id.into(),
                account_id: account(TEAMS),
                title: title.get(language).into(),
                unread_count: unread,
                latest_line: latest.get(language).into(),
                team_id: None,
                image: None,
            })
            .map_err(|e| format!("channel: {e}"))?;
    }
    Ok(())
}
