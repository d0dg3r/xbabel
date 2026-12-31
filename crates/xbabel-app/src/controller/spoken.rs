//! The sentences a screen reader says for a row and for a message. The shell hands them to the
//! control as its name; what is only a colour, a dot or an icon there is a word here.

use super::*;
use chats::{ChannelListRow, ChatListRow, MessageAction, MessageActionKind};
use chrono::NaiveDate;
use stream::PreparedMessage;
use stream_parts::PreparedPart;
use today::{TodayAgendaRow, TodayEventTiming, TodayUnreadRow};
use today_news::TodayNewsRow;
use xbabel_core::MessagePart;

/// The parts that say something, one after the other.
fn sentence(parts: impl IntoIterator<Item = Option<String>>) -> String {
    let said: Vec<String> = parts
        .into_iter()
        .flatten()
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|part| !part.is_empty())
        .collect();
    said.join(", ")
}

impl HubController {
    /// «2 ungelesen»; nothing when everything is read.
    fn unread_spoken(&self, count: u32) -> Option<String> {
        (count > 0).then(|| format!("{count} {}", self.phrase("ungelesen", "unread")))
    }

    /// The name of the drawn **Conversation** or **Channel** list.
    pub fn list_spoken(&self) -> &'static str {
        self.rail_hover_name(self.section)
    }

    /// An area of the **Hub** in the title bar's menu, with what waits there.
    pub fn area_spoken(&self, section: HubSection) -> String {
        let waiting = self
            .area_rail()
            .into_iter()
            .find(|entry| entry.section == section)
            .and_then(|entry| entry.unread_count);
        let waiting = waiting.and_then(|count| match section {
            HubSection::Drafts => Some(format!("{count} {}", self.phrase("offen", "open"))),
            _ => self.unread_spoken(count),
        });
        sentence([Some(self.rail_hover_name(section).to_string()), waiting])
    }

    /// The avatar beside a message; a press opens the card of its author.
    pub fn author_card_spoken(&self, author: &str) -> String {
        format!(
            "{} {author}",
            self.phrase("Personenkarte von", "Person card of")
        )
    }

    pub fn chat_row_spoken(&self, row: &ChatListRow) -> String {
        sentence([
            Some(row.title.clone()),
            self.unread_spoken(row.unread_count),
            row.mentioned
                .then(|| self.phrase("erwähnt dich", "mentions you").to_string()),
            row.presence_label.map(Into::into),
            row.meeting_label.clone(),
            Some(row.preview.clone()),
            Some(row.time.clone()),
            Some(row.account_badge.clone()),
        ])
    }

    pub fn channel_row_spoken(&self, row: &ChannelListRow) -> String {
        sentence([
            Some(row.title.clone()),
            self.unread_spoken(row.unread_count),
            Some(row.latest_line.clone()),
            Some(row.time.clone()),
        ])
    }

    /// One message as one sentence: who, when, the words, and what it carries besides them.
    /// A grouped message shows no author; here it has one.
    pub(crate) fn message_spoken(&self, message: &PreparedMessage) -> String {
        let who = sentence([
            Some(message.author_label.clone()),
            message.time_label.clone(),
            message
                .pending
                .map(|mark| self.chats_pending_mark_label(mark).to_string()),
        ]);
        if message.deleted {
            return format!("{who}: {}", self.phrase("gelöscht", "deleted"));
        }
        let mut reactions: Vec<(String, usize)> = Vec::new();
        let mut said = vec![Some(message.body.clone())];
        for (part, prepared) in message.parts.iter().zip(message.prepared.iter()) {
            said.push(match part {
                MessagePart::Reaction { key, .. } => {
                    let glyph = chats::format_reaction_emoji(key);
                    match reactions.iter_mut().find(|(known, _)| *known == glyph) {
                        Some((_, count)) => *count += 1,
                        None => reactions.push((glyph, 1)),
                    }
                    None
                }
                MessagePart::AdaptiveCard { .. } => Some(self.card_spoken(prepared)),
                MessagePart::Image { alt, .. } => {
                    Some(format!("{} {alt}", self.phrase("Bild", "Picture")))
                }
                MessagePart::Gif { title, .. } => Some(format!("GIF {title}")),
                MessagePart::File { name, .. } => Some(self.file_spoken(name)),
                MessagePart::Voice { seconds, .. } => {
                    let word = self.phrase("Sprachnachricht", "Voice message");
                    Some(match seconds {
                        0 => word.to_string(),
                        _ => format!("{word} {seconds} {}", self.phrase("Sekunden", "seconds")),
                    })
                }
                MessagePart::CodeBlock { source, .. } => {
                    Some(format!("{} {source}", self.phrase("Code", "Code")))
                }
                MessagePart::Policy(mark) => {
                    Some(self.policy_mark_text(*mark, message.from_self).to_string())
                }
            });
        }
        said.extend(reactions.into_iter().map(|(glyph, count)| {
            Some(format!(
                "{} {glyph} {count}",
                self.phrase("Reaktion", "Reaction")
            ))
        }));
        if message.edited {
            said.push(Some(self.phrase("bearbeitet", "edited").to_string()));
        }
        format!("{who}: {}", sentence(said))
    }

    /// The lines of a card, its heading first.
    pub(crate) fn card_spoken(&self, card: &PreparedPart) -> String {
        let word = self.chats_adaptive_card_fallback();
        match card {
            PreparedPart::Card(lines) => format!("{word} {}", lines.join(", ")),
            _ => word.to_string(),
        }
    }

    pub fn file_spoken(&self, name: &str) -> String {
        format!("{} {name}", self.phrase("Datei", "File"))
    }

    /// The name of the stream: the open **Conversation** or **Channel**.
    pub fn stream_spoken(&self, title: &str) -> String {
        format!("{} {title}", self.phrase("Nachrichten in", "Messages in"))
    }

    pub fn composer_spoken(&self, title: &str) -> String {
        format!("{} {title}", self.phrase("Nachricht an", "Message to"))
    }

    /// Who the chat of the **Call Cockpit** writes to.
    pub fn call_chat_name(&self) -> &'static str {
        self.phrase("alle im Call", "everybody in the call")
    }

    pub fn voice_track_label(&self) -> &'static str {
        self.phrase(
            "Position in der Sprachnachricht",
            "Position in the voice message",
        )
    }

    pub fn chats_insert_code_label(&self) -> &'static str {
        self.phrase("Code einfügen", "Insert code")
    }

    pub fn chats_inspector_close_label(&self) -> &'static str {
        self.phrase("Details schliessen", "Close details")
    }

    /// The name of an action under a message; a reaction is only a glyph there.
    pub fn message_action_spoken(&self, action: &MessageAction) -> String {
        match action.kind {
            MessageActionKind::React(_) => {
                format!(
                    "{} {}",
                    self.phrase("Reagieren mit", "React with"),
                    action.label
                )
            }
            _ => action.label.clone(),
        }
    }

    /// Whether the user has set the reaction `key` on an open message. `None` while the open
    /// messages do not show which **Provider** user they are.
    pub fn open_reaction_is_set(&self, message_id: &str, key: &str) -> Option<bool> {
        let lines = &self.open_thread.as_ref()?.lines;
        let own = lines
            .iter()
            .find_map(|line| line.sender_id.as_deref().filter(|_| line.from_self))?;
        let line = lines.iter().find(|line| line.id == message_id)?;
        Some(line.parts.iter().any(|part| {
            matches!(part, MessagePart::Reaction { key: set, user_id: Some(user) }
                if set == key && user == own)
        }))
    }

    /// A tile of the **Call Cockpit**: who it is and the marks on it.
    pub fn call_tile_spoken(&self, tile: &chats::CallRemoteTile) -> String {
        use xbabel_core::CallReaction as R;
        let reaction = tile.reaction.map(|reaction| match reaction {
            R::Like => self.phrase("Daumen hoch", "thumbs up"),
            R::Love => self.phrase("Herz", "heart"),
            R::Clap => self.phrase("Applaus", "applause"),
            R::Laugh => self.phrase("Lachen", "laughing"),
            R::Surprised => self.phrase("Überrascht", "surprised"),
            R::Boo => self.phrase("Buh", "boo"),
            R::Silence => self.phrase("Ruhe", "silence"),
            R::RaisedHand => self.phrase("Hand gehoben", "hand raised"),
        });
        sentence([
            Some(tile.display_name.clone()),
            tile.origin_mark.map(Into::into),
            (tile.muted == Some(true)).then(|| self.phrase("stumm", "muted").to_string()),
            tile.dominant_speaker
                .then(|| self.phrase("spricht", "speaking").to_string()),
            reaction.map(Into::into),
        ])
    }

    pub fn call_camera_menu_name(&self) -> &'static str {
        self.phrase("Kamera wählen", "Choose a camera")
    }

    pub fn today_unread_spoken(&self, row: &TodayUnreadRow) -> String {
        sentence([
            Some(row.title.clone()),
            self.unread_spoken(row.unread_count),
            Some(self.today_reply_needed_kind_mark(row.kind).to_string()),
            Some(row.latest_line.clone()),
            Some(row.account_badge.clone()),
        ])
    }

    pub fn today_news_spoken(&self, row: &TodayNewsRow) -> String {
        sentence([
            Some(row.title.clone()),
            Some(row.source_name.clone()),
            Some(row.relative_time.clone()),
            Some(match row.read {
                true => self.phrase("gelesen", "read").to_string(),
                false => self.phrase("ungelesen", "unread").to_string(),
            }),
            row.excerpt.clone(),
        ])
    }

    pub fn today_reminder_spoken(&self, row: &chats::TodayReminderRow) -> String {
        sentence([Some(row.title.clone()), Some(row.preview.clone())])
    }

    pub fn today_agenda_spoken(&self, row: &TodayAgendaRow) -> String {
        sentence([
            Some(row.title.clone()),
            Some(row.time_label.clone()),
            (row.timing == TodayEventTiming::Now)
                .then(|| self.phrase("läuft jetzt", "running now").to_string()),
            row.platform_label.map(Into::into),
        ])
    }

    /// «Montag, 4. Januar» / «Monday, 4 January» for a day somebody can pick.
    pub fn day_spoken(&self, day: NaiveDate) -> String {
        use chrono::Datelike as _;
        const GERMAN: [&str; 7] = [
            "Montag",
            "Dienstag",
            "Mittwoch",
            "Donnerstag",
            "Freitag",
            "Samstag",
            "Sonntag",
        ];
        const GERMAN_MONTHS: [&str; 12] = [
            "Januar",
            "Februar",
            "März",
            "April",
            "Mai",
            "Juni",
            "Juli",
            "August",
            "September",
            "Oktober",
            "November",
            "Dezember",
        ];
        match self.interface_language {
            InterfaceLanguage::German => format!(
                "{}, {}. {}",
                GERMAN[day.weekday().num_days_from_monday() as usize],
                day.day(),
                GERMAN_MONTHS[day.month0() as usize]
            ),
            InterfaceLanguage::English => day.format("%A, %-d %B").to_string(),
        }
    }

    /// An event of the calendar: title, day, time and whether it can be joined.
    pub fn event_spoken(&self, event: &xbabel_core::UnifiedEvent) -> String {
        let zone = self.hub_tz();
        let local = |epoch: i64| {
            chrono::DateTime::from_timestamp(epoch, 0).map(|at| at.with_timezone(&zone))
        };
        let (day, time) = match &event.all_day_date {
            Some(date) => (
                date.parse::<NaiveDate>().ok(),
                Some(self.calendar_all_day_word().to_string()),
            ),
            None => {
                let start = local(event.start_epoch_secs);
                let time = start.zip(local(event.end_epoch_secs)).map(|(start, end)| {
                    let to = self.phrase("bis", "to");
                    format!("{} {to} {}", start.format("%H:%M"), end.format("%H:%M"))
                });
                (start.map(|start| start.date_naive()), time)
            }
        };
        sentence([
            Some(event.title.clone()),
            day.map(|day| self.day_spoken(day)),
            time,
            (!event.meeting_links.is_empty())
                .then(|| self.phrase("Beitritt möglich", "can be joined").to_string()),
        ])
    }

    pub fn source_color_label(&self, source: &str) -> String {
        format!(
            "{} {source}",
            self.phrase("Farbe ändern von", "Change the colour of")
        )
    }

    pub fn swatch_label(&self, number: usize) -> String {
        format!("{} {number}", self.phrase("Farbe", "Colour"))
    }
}
