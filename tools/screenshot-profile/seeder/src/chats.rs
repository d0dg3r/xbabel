//! **Conversation**s und **Channel**s: nur die Listen-Zusammenfassung (letzte Zeile, Ungelesen),
//! keine Nachrichten. Ein offener Nachrichtenstrom braucht einen live **Provider**.

use xbabel_core::domain::{
    ChannelSummary, ContextKind, ConversationKind, ConversationSummary, PresenceStatus,
};
use xbabel_store::{HubStore, SqliteHubStore};

use crate::fixtures::{MATRIX, TEAMS, account, contact_email};

/// Eine **Conversation**-Zeile; `direct` ist der Kontakt-Slug bei einer Direct.
struct Chat {
    id: &'static str,
    account: &'static str,
    kind: ConversationKind,
    title: &'static str,
    unread: u32,
    latest: &'static str,
    from_self: bool,
    presence: Option<PresenceStatus>,
    direct: Option<&'static str>,
}

const CHATS: &[Chat] = &[
    Chat {
        id: "seed-chat-anna",
        account: TEAMS,
        kind: ConversationKind::Direct,
        title: "Anna Beispiel",
        unread: 2,
        latest: "Hast du die Folien für morgen schon gesehen?",
        from_self: false,
        presence: Some(PresenceStatus::Available),
        direct: Some("anna"),
    },
    Chat {
        id: "seed-chat-ben",
        account: TEAMS,
        kind: ConversationKind::Direct,
        title: "Ben Muster",
        unread: 0,
        latest: "Passt, bis morgen!",
        from_self: true,
        presence: Some(PresenceStatus::Busy),
        direct: Some("ben"),
    },
    Chat {
        id: "seed-chat-clara",
        account: TEAMS,
        kind: ConversationKind::Direct,
        title: "Clara Exempel",
        unread: 0,
        latest: "Ich bin ab 14 Uhr wieder erreichbar.",
        from_self: false,
        presence: Some(PresenceStatus::Away),
        direct: Some("clara"),
    },
    Chat {
        id: "seed-group-nordlicht",
        account: TEAMS,
        kind: ConversationKind::Group,
        title: "Projekt Nordlicht",
        unread: 5,
        latest: "David: Das Protokoll liegt im Ordner.",
        from_self: false,
        presence: None,
        direct: None,
    },
    Chat {
        id: "seed-group-nameless",
        account: TEAMS,
        kind: ConversationKind::Group,
        title: "",
        unread: 1,
        latest: "Ben: Ich bringe Kaffee mit.",
        from_self: false,
        presence: None,
        direct: None,
    },
    Chat {
        id: "seed-meeting-review",
        account: TEAMS,
        kind: ConversationKind::MeetingChat,
        title: "Sprint-Review",
        unread: 0,
        latest: "Danke allen, bis nächste Woche.",
        from_self: true,
        presence: None,
        direct: None,
    },
    Chat {
        id: "seed-chat-eva",
        account: MATRIX,
        kind: ConversationKind::Direct,
        title: "Eva Fiktiv",
        unread: 1,
        latest: "Kommst du am Sonntag zum Brunch?",
        from_self: false,
        presence: Some(PresenceStatus::Available),
        direct: Some("eva"),
    },
    Chat {
        id: "seed-chat-felix",
        account: MATRIX,
        kind: ConversationKind::Direct,
        title: "Felix Platzhalter",
        unread: 0,
        latest: "Foto vom Ausflug geschickt.",
        from_self: false,
        presence: Some(PresenceStatus::Offline),
        direct: Some("felix"),
    },
    Chat {
        id: "seed-group-familie",
        account: MATRIX,
        kind: ConversationKind::Group,
        title: "Familie",
        unread: 3,
        latest: "Greta: Wer bringt den Kuchen?",
        from_self: false,
        presence: None,
        direct: None,
    },
];

pub(crate) fn seed_conversations(store: &mut SqliteHubStore) -> Result<(), String> {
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
                title: chat.title.into(),
                unread_count: chat.unread,
                latest_line: chat.latest.into(),
                latest_from_self: chat.from_self,
                presence: chat.presence,
                direct_participant_email: chat.direct.and_then(contact_email),
                direct_participant_id: chat.direct.map(|slug| format!("seed-participant-{slug}")),
            })
            .map_err(|e| format!("conversation: {e}"))?;
    }
    Ok(())
}

pub(crate) fn seed_channels(store: &mut SqliteHubStore) -> Result<(), String> {
    for (id, title, unread, latest) in [
        (
            "seed-channel-allgemein",
            "Allgemein",
            0,
            "Willkommen im Team!",
        ),
        (
            "seed-channel-entwicklung",
            "Entwicklung",
            4,
            "Build auf main ist wieder grün.",
        ),
        (
            "seed-channel-ankuendigungen",
            "Ankündigungen",
            1,
            "Büro am 24.12. geschlossen.",
        ),
    ] {
        store
            .upsert_channel(&ChannelSummary {
                id: id.into(),
                account_id: account(TEAMS),
                title: title.into(),
                unread_count: unread,
                latest_line: latest.into(),
                team_id: None,
                image: None,
            })
            .map_err(|e| format!("channel: {e}"))?;
    }
    Ok(())
}
