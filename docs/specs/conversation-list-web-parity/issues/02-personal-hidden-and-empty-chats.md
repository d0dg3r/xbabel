# 02: Personal lässt versteckte und leere Chats weg

**What to build:** Die Personal-Liste aus dem CSA-Snapshot lässt eine Zeile mit `hidden: true` und eine Zeile mit `isEmptyConversation: true` weg, so wie die Org-Liste leere Besprechungen schon weglässt (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-teams/src/personal_chat/personal_message.rs`

**Status:** done

- [x] **Provider** (Personal-Liste, `list_personal_conversations`): Eine CSA-Zeile mit `hidden: true` erscheint nicht.
- [x] **Provider** (Personal-Liste, `list_personal_conversations`): Eine CSA-**MeetingChat** mit `isEmptyConversation: true` erscheint nicht; eine **MeetingChat** mit Nachrichten bleibt.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-07: Provider-Tests in `crates/xbabel-teams/tests/personal_list_visibility.rs` (neue Datei, `personal_list_and_gate.rs` ist eingefroren): `personal_list_leaves_out_a_chat_teams_marked_hidden`, `personal_list_leaves_out_a_meeting_chat_nobody_wrote_in`, beide RED→GREEN.
- Dateiform: Das CSA-Mapping ist laut `code-matrix.md` nach `personal_chat/personal_message.rs` gezogen (reiner Umzug, Test danach gleich rot). `personal_chat.rs` fällt von 1378 auf 1174 Zeilen, die Zeile in `rust-file-ceilings.txt` ist entfernt.
- 2026-12-10: Die `hidden: true`-Regel dieses Tickets ist durch [Ticket 08](08-personal-list-follows-teams-web-hidden.md) ersetzt. Eine frisch geladene Teams-Webseite (Personal) listet Zeilen mit `hidden: true` unter «Chats», gelesen oder nicht; die Personal-Liste filtert deshalb nicht mehr auf `hidden`. Der Test `personal_list_leaves_out_a_chat_teams_marked_hidden` heißt jetzt `personal_list_keeps_a_chat_teams_marked_hidden` und erwartet beide Zeilen. Die `isEmptyConversation`-Regel bleibt.
