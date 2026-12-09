# 03: Conversation and Channel view

**What to build:** The open **Conversation** / **Channel** view reaches the cockpit level. Call, Video, Summarize, Translate, Mails, and the inspector toggle become icon buttons (`Phone`, `Video`, `Sparkles`, `Languages`, `Mail`, `PanelRight`) with the old label as tooltip; Back becomes an `ArrowLeft` icon at the left of the header. The user's own messages show «Du» / «You» and the user's own avatar; the **Account** label stays only in the «Antworten als» / «Reply as» strip. Monograms drop non-letter characters before taking initials. A message longer than twelve rendered lines folds with «Mehr anzeigen» / «Show more», which expands in place and does not persist. An image shows whole at its aspect ratio, at most 480 × 360 px. With nothing selected, the view shows the calm icon empty state with the section's icon. The read receipt («2 gelesen») is English in an English **Hub**.

**Blocked by:** 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/chat_media.rs`, `crates/xbabel-app/src/ui_calendar/chats.rs`, `crates/xbabel-app/src/surface/conversation.rs`, the chats controller and the **InterfaceLanguage** catalog (see `docs/agents/code-matrix.md` for the sibling)

- [ ] **Hub** (own sender): the label of an own message is «Du» / «You»; a **Participant**'s message keeps the **Participant** name.
- [ ] **Hub** (monogram): initials skip dashes, digits, and symbols («TH - Ich» → «TI»).
- [ ] **Hub** (read receipt): the sentence follows the **InterfaceLanguage**.
- [ ] **Hub** (empty view): a localized sentence per section while nothing is selected, `None` once a **Conversation** or **Channel** is open.
- [ ] **`surface`**: fold threshold twelve lines; image bounds 480 × 360 at preserved aspect ratio.
- [ ] `crates/xbabel-app/src/ui_calendar/chat_thread.rs` renders the icon header with tooltips, the left Back icon, the own sender and avatar, the fold control, and the bounded image; `crates/xbabel-app/src/ui_calendar/chats.rs` renders the empty state.
- [ ] The allowlist rows of ticket 02 for this view are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
