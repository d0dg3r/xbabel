use xbabel_core::{
    AccountId, ChannelSummary, ChatLine, ContextFilter, ContextKind, ConversationKind,
    ConversationSummary, MessagePart,
};

use super::HubSection;
use super::stream_links::FoundLinks;
use super::stream_parts::{PreparedPart, PreparedParts};

struct RememberedOpen {
    id: String,
    title: String,
    context: ContextKind,
    /// The **Account** the row was opened on; ids can repeat across **Account**s.
    account_id: Option<AccountId>,
    lines: Vec<ChatLine>,
}

/// One open **Conversation** or **Channel** ready to paint: title, messages, and each **CodeBlock** on its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PreparedStream {
    pub id: String,
    pub title: String,
    pub header_image: Option<String>,
    pub messages: Vec<PreparedMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PreparedMessage {
    /// The **Provider**'s message id; the stream's actions name the message by it.
    pub id: String,
    pub body: String,
    /// The words of `body` a click opens.
    pub links: std::sync::Arc<[xbabel_core::MessageLink]>,
    pub from_self: bool,
    pub grouped: bool,
    /// The day that starts with this message, painted above it.
    pub divider: Option<String>,
    pub author_label: String,
    /// The sent time of day in the local zone. `None` when the **Provider** gave none.
    pub time_label: Option<String>,
    pub initials: String,
    pub sender_image: Option<String>,
    pub edited: bool,
    pub deleted: bool,
    pub parts: Vec<MessagePart>,
    /// For each of `parts`, what the shell paints of a card or a **CodeBlock**.
    pub prepared: std::sync::Arc<[PreparedPart]>,
    /// The mark of a **PendingMessage**; `None` for a line the **Provider** holds.
    pub pending: Option<crate::controller::chats::PendingMark>,
}

/// The current time and local zone, as the shell last passed them in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StreamClock {
    pub now_epoch_secs: i64,
    pub zone: chrono_tz::Tz,
}

impl StreamClock {
    fn local_day(&self, epoch_secs: i64) -> Option<chrono::NaiveDate> {
        let instant = chrono::DateTime::from_timestamp(epoch_secs, 0)?;
        Some(instant.with_timezone(&self.zone).date_naive())
    }

    fn time_of_day(&self, epoch_secs: i64) -> Option<String> {
        let instant = chrono::DateTime::from_timestamp(epoch_secs, 0)?;
        Some(
            instant
                .with_timezone(&self.zone)
                .format("%H:%M")
                .to_string(),
        )
    }
}

/// The longest pause within one group.
const GROUP_PAUSE_SECS: i64 = 5 * 60;

/// True when `line` follows `previous` after a longer pause. A line without a time never does.
fn paused_between(previous: &ChatLine, line: &ChatLine) -> bool {
    match (previous.sent_epoch_secs, line.sent_epoch_secs) {
        (Some(before), Some(after)) => after.saturating_sub(before) > GROUP_PAUSE_SECS,
        _ => false,
    }
}

/// The three remembered opens and the three filters.
/// The Hub passes the active rail icon and the active **Context**.
pub(crate) struct Stream {
    icon: HubSection,
    context: ContextFilter,
    clock: Option<StreamClock>,
    links: FoundLinks,
    parts: PreparedParts,
    chats_filter: String,
    groups_filter: String,
    channels_filter: String,
    chats_open: Option<RememberedOpen>,
    groups_open: Option<RememberedOpen>,
    channels_open: Option<RememberedOpen>,
    /// True when the focused stream was opened from **Today**.
    from_today: bool,
}

impl Stream {
    pub(crate) fn new() -> Self {
        Self {
            icon: HubSection::Chats,
            context: ContextFilter::All,
            clock: None,
            links: FoundLinks::default(),
            parts: PreparedParts::default(),
            chats_filter: String::new(),
            groups_filter: String::new(),
            channels_filter: String::new(),
            chats_open: None,
            groups_open: None,
            channels_open: None,
            from_today: false,
        }
    }

    pub(crate) fn set_icon(&mut self, icon: HubSection) {
        self.icon = icon;
    }

    pub(crate) fn set_from_today(&mut self, from_today: bool) {
        self.from_today = from_today;
    }

    pub(crate) fn opened_from_today(&self) -> bool {
        self.from_today
    }

    pub(crate) fn set_clock(&mut self, clock: StreamClock) {
        self.clock = Some(clock);
    }

    pub(crate) fn links(&self) -> &FoundLinks {
        &self.links
    }

    pub(crate) fn parts(&self) -> &PreparedParts {
        &self.parts
    }

    pub(crate) fn clock(&self) -> Option<StreamClock> {
        self.clock
    }

    pub(crate) fn set_context(&mut self, context: ContextFilter) {
        self.context = context;
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn assemble(
        id: &str,
        title: &str,
        lines: &[ChatLine],
        peer: &str,
        (own_label, own_name): (&str, &str),
        header_image: Option<String>,
        is_direct: bool,
        clock: Option<StreamClock>,
        resolve_sender_image: impl Fn(&ChatLine) -> Option<String>,
        links_of: impl Fn(&ChatLine) -> std::sync::Arc<[xbabel_core::MessageLink]>,
        parts_of: impl Fn(&ChatLine) -> std::sync::Arc<[PreparedPart]>,
        day_label: impl Fn(chrono::NaiveDate, chrono::NaiveDate) -> String,
    ) -> PreparedStream {
        let peer_initials = crate::surface::monogram(peer);
        let own_initials = crate::surface::monogram(own_name);
        let today = clock.and_then(|clock| clock.local_day(clock.now_epoch_secs));
        // One divider per day: only a day later than every day above gets one.
        let mut latest_day = None;
        // A deleted line is not painted: the next one is grouped with what stands above it.
        let mut previous: Option<(&ChatLine, Option<chrono::NaiveDate>)> = None;
        PreparedStream {
            id: id.to_string(),
            title: title.to_string(),
            header_image: header_image.clone(),
            messages: lines
                .iter()
                .map(|line| {
                    let day = line
                        .sent_epoch_secs
                        // The shell skips a deleted message, and its divider with it.
                        .filter(|_| !line.deleted)
                        .and_then(|sent| clock?.local_day(sent));
                    let divider = day
                        .filter(|day| latest_day.is_none_or(|latest| *day > latest))
                        .and_then(|day| {
                            latest_day = Some(day);
                            Some(day_label(day, today?))
                        });
                    let grouped = previous.is_some_and(|(above, above_day)| {
                        above.from_self == line.from_self
                            && (is_direct || above.sender_id == line.sender_id)
                            && !paused_between(above, line)
                            && (day.is_none() || above_day.is_none() || above_day == day)
                    });
                    if !line.deleted {
                        previous = Some((line, day));
                    }
                    let (author_label, initials, sender_image) = if line.from_self {
                        (
                            own_label.to_string(),
                            own_initials.clone(),
                            resolve_sender_image(line),
                        )
                    } else {
                        let author = line
                            .sender_name
                            .as_deref()
                            .filter(|name| !name.trim().is_empty())
                            .unwrap_or(peer);
                        let author_initials = if author == peer {
                            peer_initials.clone()
                        } else {
                            crate::surface::monogram(author)
                        };
                        let resolved = resolve_sender_image(line).or_else(|| {
                            if is_direct {
                                header_image.clone()
                            } else {
                                None
                            }
                        });
                        (author.to_string(), author_initials, resolved)
                    };
                    PreparedMessage {
                        id: line.id.clone(),
                        body: line.body.clone(),
                        links: links_of(line),
                        from_self: line.from_self,
                        grouped,
                        divider,
                        author_label,
                        time_label: line
                            .sent_epoch_secs
                            .and_then(|sent| clock?.time_of_day(sent)),
                        initials,
                        sender_image,
                        edited: line.edited,
                        deleted: line.deleted,
                        parts: line.parts.clone(),
                        prepared: parts_of(line),
                        pending: None,
                    }
                })
                .collect(),
        }
    }

    pub(crate) fn set_filter(&mut self, query: &str) {
        match self.icon {
            HubSection::Groups => self.groups_filter = query.to_string(),
            HubSection::Channels => self.channels_filter = query.to_string(),
            HubSection::Chats => self.chats_filter = query.to_string(),
            _ => self.chats_filter = query.to_string(),
        }
    }

    pub(crate) fn filter(&self) -> &str {
        self.filter_of(self.icon)
    }

    pub(crate) fn filter_of(&self, icon: HubSection) -> &str {
        match icon {
            HubSection::Groups => self.groups_filter.as_str(),
            HubSection::Channels => self.channels_filter.as_str(),
            _ => self.chats_filter.as_str(),
        }
    }

    pub(crate) fn context(&self) -> ContextFilter {
        self.context
    }

    /// The rail icon that owns a **Conversation**. A Group or a **MeetingChat** opens Groups. A Direct opens Chats.
    pub(crate) fn icon_for(kind: ConversationKind) -> HubSection {
        match kind {
            ConversationKind::Group | ConversationKind::MeetingChat => HubSection::Groups,
            ConversationKind::Direct | ConversationKind::Bot | ConversationKind::Channel => {
                HubSection::Chats
            }
        }
    }

    /// Unread **Conversation**s in the active **Context**. A **Channel** stays off.
    pub(crate) fn unread_conversations<'a>(
        &self,
        conversations: impl IntoIterator<Item = &'a ConversationSummary>,
    ) -> Vec<&'a ConversationSummary> {
        conversations
            .into_iter()
            .filter(|chat| {
                self.context.matches(chat.context)
                    && chat.unread_count > 0
                    && chat.kind != ConversationKind::Channel
            })
            .collect()
    }

    /// Unread **Conversation** rows plus unread **Channel** rows, in every **Context**.
    pub(crate) fn tray_unread_rows(
        &self,
        conversations: &[ConversationSummary],
        channels: &[ChannelSummary],
    ) -> u32 {
        let rows = conversations
            .iter()
            .filter(|chat| chat.unread_count > 0)
            .count()
            + channels
                .iter()
                .filter(|channel| channel.unread_count > 0)
                .count();
        u32::try_from(rows).unwrap_or(u32::MAX)
    }

    pub(crate) fn remember_on(
        &mut self,
        icon: HubSection,
        id: &str,
        title: &str,
        context: ContextKind,
        account_id: Option<AccountId>,
        lines: Vec<ChatLine>,
    ) {
        let stored = RememberedOpen {
            id: id.to_string(),
            title: title.to_string(),
            context,
            account_id,
            lines,
        };
        match icon {
            HubSection::Chats => self.chats_open = Some(stored),
            HubSection::Groups => self.groups_open = Some(stored),
            HubSection::Channels => self.channels_open = Some(stored),
            _ => {}
        }
    }

    pub(crate) fn remembered_on(&self, icon: HubSection) -> Option<(String, Vec<ChatLine>)> {
        let slot = match icon {
            HubSection::Chats => &self.chats_open,
            HubSection::Groups => &self.groups_open,
            HubSection::Channels => &self.channels_open,
            _ => return None,
        };
        slot.as_ref()
            .map(|open| (open.id.clone(), open.lines.clone()))
    }

    pub(crate) fn remembered_account(&self, icon: HubSection) -> Option<&AccountId> {
        let slot = match icon {
            HubSection::Chats => &self.chats_open,
            HubSection::Groups => &self.groups_open,
            HubSection::Channels => &self.channels_open,
            _ => return None,
        };
        slot.as_ref()?.account_id.as_ref()
    }

    pub(crate) fn remembered_title(&self, icon: HubSection, id: &str) -> Option<String> {
        let slot = match icon {
            HubSection::Chats => &self.chats_open,
            HubSection::Groups => &self.groups_open,
            HubSection::Channels => &self.channels_open,
            _ => return None,
        };
        slot.as_ref()
            .filter(|open| {
                open.id == id && !open.title.is_empty() && self.context.matches(open.context)
            })
            .map(|open| open.title.clone())
    }

    /// The open **Conversation** or **Channel** a send goes to. Absent when that row is hidden.
    pub(crate) fn send_target(&self) -> Option<String> {
        let open = self.open_slot()?.as_ref()?;
        self.context.matches(open.context).then(|| open.id.clone())
    }

    #[cfg(test)]
    fn visible(&self) -> Option<&RememberedOpen> {
        let open = self.open_slot()?.as_ref()?;
        self.context.matches(open.context).then_some(open)
    }

    fn open_slot(&self) -> Option<&Option<RememberedOpen>> {
        match self.icon {
            HubSection::Chats => Some(&self.chats_open),
            HubSection::Groups => Some(&self.groups_open),
            HubSection::Channels => Some(&self.channels_open),
            _ => None,
        }
    }

    #[cfg(test)]
    fn open_slot_mut(&mut self) -> Option<&mut Option<RememberedOpen>> {
        match self.icon {
            HubSection::Chats => Some(&mut self.chats_open),
            HubSection::Groups => Some(&mut self.groups_open),
            HubSection::Channels => Some(&mut self.channels_open),
            _ => None,
        }
    }
}

#[cfg(test)]
impl Stream {
    pub(crate) fn remember_open(&mut self, id: &str) {
        self.remember_open_in(id, ContextKind::Work);
    }

    pub(crate) fn remember_open_in(&mut self, id: &str, context: ContextKind) {
        let Some(slot) = self.open_slot_mut() else {
            return;
        };
        *slot = Some(RememberedOpen {
            id: id.to_string(),
            title: String::new(),
            context,
            account_id: None,
            lines: Vec::new(),
        });
    }

    pub(crate) fn remember_lines(
        &mut self,
        id: &str,
        title: &str,
        context: ContextKind,
        lines: Vec<ChatLine>,
    ) {
        let Some(slot) = self.open_slot_mut() else {
            return;
        };
        *slot = Some(RememberedOpen {
            id: id.to_string(),
            title: title.to_string(),
            context,
            account_id: None,
            lines,
        });
    }

    pub(crate) fn prepared(&self) -> Option<PreparedStream> {
        let open = self.visible()?;
        Some(Self::assemble(
            &open.id,
            &open.title,
            &open.lines,
            &open.title,
            (&open.title, &open.title),
            None,
            true,
            self.clock,
            |_| None,
            |line| self.links.of(&open.id, line),
            |line| self.parts.of(&open.id, line, ""),
            |_, _| String::new(),
        ))
    }

    pub(crate) fn open_id(&self) -> Option<&str> {
        self.visible().map(|open| open.id.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::super::HubSection;
    use super::Stream;

    #[test]
    fn each_rail_icon_keeps_its_own_filter() {
        let mut stream = Stream::new();
        stream.set_icon(HubSection::Chats);
        stream.set_filter("ada");
        stream.set_icon(HubSection::Groups);
        stream.set_filter("fam");
        stream.set_icon(HubSection::Channels);
        stream.set_filter("ops");

        stream.set_icon(HubSection::Chats);
        assert_eq!(stream.filter(), "ada");
        stream.set_icon(HubSection::Groups);
        assert_eq!(stream.filter(), "fam");
        stream.set_icon(HubSection::Channels);
        assert_eq!(stream.filter(), "ops");
    }

    #[test]
    fn each_rail_icon_keeps_its_own_open() {
        let mut stream = Stream::new();
        stream.set_icon(HubSection::Chats);
        stream.remember_open("ada");
        stream.set_icon(HubSection::Groups);
        stream.remember_open("fam");
        stream.set_icon(HubSection::Channels);
        stream.remember_open("ops");

        stream.set_icon(HubSection::Chats);
        assert_eq!(stream.open_id(), Some("ada"));
        stream.set_icon(HubSection::Groups);
        assert_eq!(stream.open_id(), Some("fam"));
        stream.set_icon(HubSection::Channels);
        assert_eq!(stream.open_id(), Some("ops"));
    }

    #[test]
    fn a_context_change_hides_the_open_and_keeps_it() {
        use xbabel_core::{ContextFilter, ContextKind};

        let mut stream = Stream::new();
        stream.set_icon(HubSection::Chats);
        stream.set_context(ContextFilter::Work);
        stream.remember_open_in("ada", ContextKind::Work);
        assert_eq!(stream.open_id(), Some("ada"));

        stream.set_context(ContextFilter::Personal);
        assert_eq!(stream.open_id(), None);

        stream.set_context(ContextFilter::Work);
        assert_eq!(stream.open_id(), Some("ada"));
        stream.set_context(ContextFilter::All);
        assert_eq!(stream.open_id(), Some("ada"));
    }

    #[test]
    fn the_prepared_stream_places_the_title_and_the_code_block_on_the_message() {
        use xbabel_core::{ChatLine, ContextKind, MessagePart};

        let mut line = ChatLine::plain("m1", "see");
        line.parts.push(MessagePart::CodeBlock {
            source: "fn main() {}".into(),
            language: Some("rust".into()),
        });

        let mut stream = Stream::new();
        stream.set_icon(HubSection::Chats);
        stream.remember_lines("ada", "Ada", ContextKind::Work, vec![line]);

        let prepared = stream.prepared().expect("open stream");
        assert_eq!(prepared.title, "Ada");
        assert_eq!(prepared.messages.len(), 1);
        assert_eq!(prepared.messages[0].body, "see");
        match &prepared.messages[0].parts[..] {
            [MessagePart::CodeBlock { source, language }] => {
                assert_eq!(source, "fn main() {}");
                assert_eq!(language.as_deref(), Some("rust"));
            }
            other => panic!("code block was not on the message: {other:?}"),
        }
    }

    #[test]
    fn a_send_goes_to_the_open_channel() {
        use xbabel_core::ContextKind;

        let mut stream = Stream::new();
        stream.set_icon(HubSection::Channels);
        stream.remember_lines("ops", "Ops", ContextKind::Work, Vec::new());

        assert_eq!(stream.send_target(), Some("ops".to_string()));
    }

    #[test]
    fn the_chat_stage_paints_one_prepared_stream() {
        let calendar = concat!(
            include_str!("../ui_calendar/mod.rs"),
            include_str!("../ui_calendar/chats.rs"),
            include_str!("../ui_calendar/chat_list_column.rs"),
            include_str!("../ui_calendar/chat_thread.rs"),
            include_str!("../ui_calendar/calls.rs"),
            include_str!("../ui_calendar/today.rs"),
            include_str!("../ui_calendar/today_slot.rs"),
            include_str!("../ui_calendar/grids.rs"),
            include_str!("../ui_calendar/week.rs"),
            include_str!("../ui_calendar/center.rs"),
        );
        let stage = calendar
            .split("let stage_pane")
            .nth(1)
            .expect("stage")
            .split("fn render_chat_context_inspector")
            .next()
            .expect("stage body");
        assert!(stage.contains("prepared_stream()"));
        assert!(stage.contains(".title"));
        assert!(!stage.contains("open_code_blocks()"));
        assert!(!stage.contains("open_pro_stream_messages()"));
        assert!(stage.contains("MessagePart::Image"));
        assert!(stage.contains("MessagePart::Gif"));
        assert!(stage.contains("MessagePart::Reaction"));
        assert!(stage.contains("open_typing_hints"));
        assert!(stage.contains("open_read_receipts"));
        assert!(stage.contains("scheduled_messages()"));
    }

    #[test]
    fn the_composer_sends_once_through_the_stream() {
        let main = include_str!("../main.rs");
        let composer = main
            .split("let _chat_draft_sub")
            .nth(1)
            .expect("composer")
            .split("let _call_chat_draft_sub")
            .next()
            .expect("composer body");
        assert!(composer.contains("submit_open_composer"));
        assert!(!composer.contains("send_conversation_text"));
        assert!(!composer.contains("send_channel_text"));
    }

    #[test]
    fn the_chat_send_control_sends_once() {
        let calendar = concat!(
            include_str!("../ui_calendar/mod.rs"),
            include_str!("../ui_calendar/chats.rs"),
            include_str!("../ui_calendar/chat_list_column.rs"),
            include_str!("../ui_calendar/chat_thread.rs"),
            include_str!("../ui_calendar/calls.rs"),
            include_str!("../ui_calendar/today.rs"),
            include_str!("../ui_calendar/today_slot.rs"),
            include_str!("../ui_calendar/grids.rs"),
            include_str!("../ui_calendar/week.rs"),
            include_str!("../ui_calendar/center.rs"),
        );
        let send = calendar
            .split(".spoken(\"chat-send\"")
            .nth(1)
            .expect("chat send")
            .split("fn render_")
            .next()
            .expect("send body");
        assert!(send.contains("submit_open_composer"));
        assert!(!send.contains("send_conversation_text"));
        assert!(!send.contains("send_channel_text"));
    }
}
