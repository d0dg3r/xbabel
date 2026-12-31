//! The one chat action pair (ADR-0038): the **Hub** starts a [`ChatAction`] and gets a
//! [`ChatActionTicket`]; later it takes each [`FinishedChatAction`] with its ticket and result.

use crate::contracts::ProviderError;
use crate::domain::{ChatLine, ScheduledMessage};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// The recording of a voice message: the whole file (AAC in an MP4) and its length. A clone
/// shares the bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct VoiceClip {
    pub bytes: Arc<[u8]>,
    pub seconds: u32,
}

impl VoiceClip {
    pub fn new(bytes: impl Into<Arc<[u8]>>, seconds: u32) -> Self {
        Self {
            bytes: bytes.into(),
            seconds,
        }
    }
}

/// Names the size only: what a person said does not belong in a log.
impl std::fmt::Debug for VoiceClip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "VoiceClip({} B, {} s)", self.bytes.len(), self.seconds)
    }
}

/// Every chat action the **Hub** asks a **Provider** for. The list is closed: a new action is a
/// new variant, never a new method pair on `ChatProvider`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatAction {
    /// Plain text into a **Conversation** or **Channel**.
    SendText {
        conversation_id: String,
        text: String,
    },
    /// Text that quotes one earlier message.
    SendReply {
        conversation_id: String,
        text: String,
        quoted_message_id: String,
        quoted_preview: String,
    },
    /// Text that names one person.
    SendMention {
        conversation_id: String,
        text: String,
        mention_mri: String,
        mention_name: String,
    },
    /// A voice message into a **Conversation**.
    SendVoice {
        conversation_id: String,
        clip: VoiceClip,
    },
    MarkRead {
        conversation_id: String,
    },
    EditMessage {
        conversation_id: String,
        message_id: String,
        text: String,
    },
    DeleteMessage {
        conversation_id: String,
        message_id: String,
    },
    UndoDeleteMessage {
        conversation_id: String,
        message_id: String,
    },
    AddReaction {
        conversation_id: String,
        message_id: String,
        reaction: String,
    },
    RemoveReaction {
        conversation_id: String,
        message_id: String,
        reaction: String,
    },
    SendGif {
        conversation_id: String,
        gif_url: String,
        title: String,
    },
    InvokeCardAction {
        conversation_id: String,
        message_id: String,
        action_name: String,
        action_value_json: String,
    },
    CreateScheduledMessage {
        conversation_or_channel_id: String,
        text: String,
        send_at_epoch_secs: i64,
    },
    CancelScheduledMessage {
        scheduled_message_id: String,
    },
    /// Accept a **Conversation** somebody new started, or block that person.
    AnswerChatRequest {
        conversation_id: String,
        accept: bool,
    },
    /// Set, complete or remove the user's own reminder on one message.
    ChangeReminder {
        conversation_id: String,
        /// The first post of a **Channel** exchange; the message itself in a **Conversation**.
        root_id: String,
        message_id: String,
        change: ReminderChange,
    },
    /// The page of messages before the oldest one the **Provider** has seen.
    LoadOlderMessages {
        conversation_id: String,
    },
}

/// What happens to the user's reminder on a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReminderChange {
    /// Set it, or move it to another time (Unix seconds).
    Due {
        due_epoch_secs: i64,
    },
    /// It served its purpose; the service keeps it as completed.
    Done,
    Remove,
}

/// A reminder the user keeps on a message, as the **Provider** holds it in the **Account**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageReminder {
    pub conversation_id: String,
    /// The first post of a **Channel** exchange; the message itself in a **Conversation**.
    pub root_id: String,
    pub message_id: String,
    pub author_name: Option<String>,
    pub preview: String,
    pub due_epoch_secs: i64,
}

impl ChatAction {
    /// Whether the other **Participant**s of the **Conversation** can see that it happened.
    pub fn is_seen_by_others(&self) -> bool {
        !matches!(
            self,
            Self::AnswerChatRequest { .. }
                | Self::ChangeReminder { .. }
                | Self::LoadOlderMessages { .. }
                | Self::CancelScheduledMessage { .. }
        )
    }

    /// The **Conversation** or **Channel** the action is for.
    pub fn conversation_id(&self) -> Option<&str> {
        match self {
            Self::SendText {
                conversation_id, ..
            }
            | Self::SendReply {
                conversation_id, ..
            }
            | Self::SendMention {
                conversation_id, ..
            }
            | Self::SendVoice {
                conversation_id, ..
            }
            | Self::MarkRead { conversation_id }
            | Self::EditMessage {
                conversation_id, ..
            }
            | Self::DeleteMessage {
                conversation_id, ..
            }
            | Self::UndoDeleteMessage {
                conversation_id, ..
            }
            | Self::AddReaction {
                conversation_id, ..
            }
            | Self::RemoveReaction {
                conversation_id, ..
            }
            | Self::SendGif {
                conversation_id, ..
            }
            | Self::InvokeCardAction {
                conversation_id, ..
            }
            | Self::AnswerChatRequest {
                conversation_id, ..
            }
            | Self::ChangeReminder {
                conversation_id, ..
            }
            | Self::LoadOlderMessages { conversation_id } => Some(conversation_id),
            Self::CreateScheduledMessage {
                conversation_or_channel_id,
                ..
            } => Some(conversation_or_channel_id),
            Self::CancelScheduledMessage { .. } => None,
        }
    }
}

/// Names one started [`ChatAction`]. Unique across every **Provider** for the run: a replaced
/// **Provider** may still be finishing actions while its successor starts new ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChatActionTicket(pub u64);

impl ChatActionTicket {
    /// A ticket no other call of this run returned. Every **Provider** takes its tickets here.
    pub fn next() -> Self {
        static LAST: AtomicU64 = AtomicU64::new(0);
        Self(LAST.fetch_add(1, Ordering::Relaxed) + 1)
    }
}

/// What a finished [`ChatAction`] answered when it went through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatActionOutcome {
    /// A send landed under the **Provider**'s server message id.
    Sent { message_id: String },
    /// A **ScheduledMessage** the **Provider** now holds.
    Scheduled(ScheduledMessage),
    /// The older page a `LoadOlderMessages` brought, oldest first.
    Older(Vec<ChatLine>),
    /// Any other action went through.
    Done,
}

/// One finished [`ChatAction`], named by the ticket its start returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishedChatAction {
    pub ticket: ChatActionTicket,
    pub result: Result<ChatActionOutcome, ProviderError>,
}

/// Wakes the **Hub** window when a background result of a **Provider** is ready (ADR-0038).
/// Cheap and safe from any worker; the default wakes nobody, and the tick still takes results.
#[derive(Clone, Default)]
pub struct ResultWaker(Option<std::sync::Arc<dyn Fn() + Send + Sync>>);

impl ResultWaker {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Some(std::sync::Arc::new(wake)))
    }

    /// Tell the **Hub** a result is ready. Never waits.
    pub fn wake(&self) {
        if let Some(wake) = &self.0 {
            wake();
        }
    }
}

impl std::fmt::Debug for ResultWaker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() {
            "ResultWaker(set)"
        } else {
            "ResultWaker(none)"
        })
    }
}

/// The message actions a chat **Provider** offers. The **Hub** draws only these, and narrows
/// them per message (an own message alone is edited or deleted). The default is none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MessageActionSupport {
    pub reply: bool,
    pub edit: bool,
    pub delete: bool,
    /// A delete can be taken back. Without it the **Hub** asks before it deletes.
    pub undo_delete: bool,
    pub react: bool,
    /// «Ältere Nachrichten laden» at the top of the stream.
    pub older_messages: bool,
    /// The microphone of the composer: voice messages into a **Conversation**.
    pub voice_message: bool,
    /// The **Account** keeps reminders on messages.
    pub remind: bool,
}

impl MessageActionSupport {
    /// Every action the **Hub** knows.
    pub const ALL: Self = Self {
        reply: true,
        edit: true,
        delete: true,
        undo_delete: true,
        react: true,
        older_messages: true,
        voice_message: true,
        remind: true,
    };
}
