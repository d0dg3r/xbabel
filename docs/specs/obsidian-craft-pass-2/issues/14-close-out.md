# 14: Close-out — empty allowlist and screen evidence

**What to build:** The visible-copy allowlist from ticket 02 is empty and deleted, so the guardrail now holds with no exceptions. A screen-by-screen screenshot run over every main screen and state of the audit (**Today**, Calendar day / week / month / agenda / inspector / editor, Chats / Groups / **Channels** list and open, new-chat card, **Personen** list, form, hint and detail, **Calls**, **Drafts**, every **Settings** area, command palette) serves as evidence for the PR; the screenshots stay outside the repository. The spec closes per the issue tracker's Spec Done rule.

**Blocked by:** 01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11, 12, 13

**Status:** ready-for-agent

**Touches:** `scripts/guard-allowlists/` (delete the visible-copy file), `scripts/check-agent-guardrails.sh`, `docs/specs/obsidian-craft-pass-2/spec.md`, `docs/specs/README.md`, `docs/FEATURES.md`

- [ ] The visible-copy allowlist is deleted and `./scripts/check-agent-guardrails.sh` passes with no exception list.
- [ ] The screenshot run covers every screen and state listed above, in German and English, and no screen shows a compound glossary identifier, a raw id, or a sentence in the wrong **InterfaceLanguage**.
- [ ] `docs/specs/obsidian-craft-pass-2/spec.md` is `**Status:** done`, its `docs/specs/README.md` row drops `ready-for-agent`, and `docs/FEATURES.md` marks Obsidian Craft Pass 2 done.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Review sweep (screenshot run after tickets 01–11): blockers that no ticket of this spec owns. They are out of scope for the review fix and must be owned before this ticket can tick «no screen shows … a sentence in the wrong **InterfaceLanguage**»:
  - Raw **Provider** / webview status errors (`shown_status_error`) show in red above the Chats, Groups, **Channels** and **Calls** lists (`ui_calendar/chat_list_column.rs`, `ui_calendar/calls.rs`); the text is English or JavaScript error text in a German **Hub**.
  - `calls_heading` in `controller/catalog.rs` returns «Calls & Meetings» for both languages.
  - **Today** unread card: a nameless **Group** shows a blank title (spec story 16).
  - Command palette: the German title runs into the key hint.
  - The rail unread count and the list-header unread count disagree.
