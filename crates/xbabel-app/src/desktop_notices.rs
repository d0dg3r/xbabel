//! Desktop chat, reminder, and **Call** notices, and the click that the tick takes.

use std::sync::Mutex;

use xbabel_core::AccountId;

/// A desktop notice click the shell applies on a later tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DesktopNoticeClick {
    Chat {
        account_id: AccountId,
        conversation_id: String,
    },
    Reminder {
        event_id: String,
    },
    Call,
}

fn pending_clicks() -> &'static Mutex<Vec<DesktopNoticeClick>> {
    static PENDING: Mutex<Vec<DesktopNoticeClick>> = Mutex::new(Vec::new());
    &PENDING
}

/// Clicks finished since the last tick. Does not wait for a notice.
pub(crate) fn take_desktop_notice_clicks() -> Vec<DesktopNoticeClick> {
    pending_clicks()
        .lock()
        .map(|mut pending| std::mem::take(&mut *pending))
        .unwrap_or_default()
}

fn watch_notice_click(handle: notify_rust::NotificationHandle, click: DesktopNoticeClick) {
    std::thread::spawn(move || {
        let _ = handle.wait_for_action(move |action| {
            if action == "default"
                && let Ok(mut pending) = pending_clicks().lock()
            {
                pending.push(click);
            }
        });
    });
}

fn show_notice(summary: &str, body: &str, sound_name: Option<&str>, click: DesktopNoticeClick) {
    let mut note = notify_rust::Notification::new();
    note.summary(summary).body(body).action("default", "Open");
    if let Some(sound_name) = sound_name {
        note.sound_name(sound_name);
    }
    if let Ok(handle) = note.show() {
        watch_notice_click(handle, click);
    }
}

/// Shows a desktop chat notice. A click opens the focused stream on a later tick.
pub(crate) fn show_desktop_chat_notice(
    summary: &str,
    body: &str,
    sound: bool,
    account_id: Option<AccountId>,
    conversation_id: Option<String>,
) {
    let click = match (account_id, conversation_id) {
        (Some(account_id), Some(conversation_id)) => DesktopNoticeClick::Chat {
            account_id,
            conversation_id,
        },
        _ => DesktopNoticeClick::Call,
    };
    show_notice(summary, body, sound.then_some("message-new-instant"), click);
}

/// Shows a reminder notice. A click opens **Today** and that **UnifiedEvent** on a later tick.
pub(crate) fn show_desktop_reminder_notice(summary: &str, body: &str, event_id: String) {
    show_notice(
        summary,
        body,
        None,
        DesktopNoticeClick::Reminder { event_id },
    );
}

/// Shows a **Call** notice. A click leaves the open section.
pub(crate) fn show_desktop_call_notice(summary: &str, body: &str, sound: bool) {
    show_notice(
        summary,
        body,
        sound.then_some("phone-incoming-call"),
        DesktopNoticeClick::Call,
    );
}
