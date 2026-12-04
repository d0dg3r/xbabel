# 05: Chats list row

**What to build:** A Chats row keeps its **Account** badge and, for a Direct, the other **Participant**'s email when that email is known. It adds an avatar when the **Provider** already supplied an image, and initials from the row title otherwise. The preview is the latest message text. When that message is only a **CodeBlock**, the preview is the language name, or one short catalog label when no language is known, never the raw markup. The row shows the time of that latest message.

**Blocked by:** 03: CodeBlock from Teams

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_calendar.rs`

**Status:** ready-for-agent

- [ ] The **Hub** keeps the **Account** badge on the row, and keeps the Direct **Participant** email when it is known. Adding the preview does not drop either.
- [ ] The **Hub** exposes initials from the row title. It exposes an image only when the **Provider** already supplied one, and no image otherwise.
- [ ] The preview is the latest message text. A latest message that is only a **CodeBlock** previews its language name when known. With no language, the preview is the short catalog label in the active **InterfaceLanguage**, and it is not the raw markup.
- [ ] The row exposes the time of that latest message. Switching **InterfaceLanguage** changes the short label and leaves the badge, the email, and the time.
- [ ] Headless test on `HubController` for each checkbox above.
