//! What a latest message without words is. The list of **Conversation**s keeps one text per row,
//! so a **Provider** writes a marker there and the Hub shows it as a word of its language.

use crate::MessagePart;

/// The kind of a latest message that has no words to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatestContent {
    Picture,
    File,
    Deleted,
}

impl LatestContent {
    /// What a message is that has these parts and no words; a picture goes before a file.
    pub fn of_parts(parts: &[MessagePart]) -> Option<Self> {
        let any = |wanted: fn(&MessagePart) -> bool| parts.iter().any(wanted);
        if any(|part| matches!(part, MessagePart::Image { .. } | MessagePart::Gif { .. })) {
            Some(Self::Picture)
        } else if any(|part| matches!(part, MessagePart::File { .. })) {
            Some(Self::File)
        } else {
            None
        }
    }

    /// The latest line that stands for this kind. It starts with a character no message can
    /// hold, so nothing a person types reads as a marker.
    pub const fn latest_line(self) -> &'static str {
        match self {
            Self::Picture => "\u{FDD2}picture",
            Self::File => "\u{FDD2}file",
            Self::Deleted => "\u{FDD2}deleted",
        }
    }

    /// A latest line in English words, for readers outside the Hub's own surface.
    pub fn in_words(latest_line: &str) -> &str {
        match Self::of_latest_line(latest_line) {
            None => latest_line,
            Some(Self::Picture) => "Image",
            Some(Self::File) => "File",
            Some(Self::Deleted) => "Deleted message",
        }
    }

    /// The kind a latest line stands for; `None` for the words of a message.
    pub fn of_latest_line(line: &str) -> Option<Self> {
        [Self::Picture, Self::File, Self::Deleted]
            .into_iter()
            .find(|kind| kind.latest_line() == line)
    }
}
