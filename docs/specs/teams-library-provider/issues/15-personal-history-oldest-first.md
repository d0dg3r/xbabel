# 15: Personal-Verlauf steht älteste zuerst

**What to build:** Bug vom 2026-12-10. Im Teams-Personal-Direct von `teams:personal:4` mit joe@example.net steht im **Hub** die neueste Nachricht («hallo», 11:15) oben und die älteste unten. Org-**Conversation**s stehen älteste oben, neueste unten. Ursache: chatsvc liefert die Nachrichtenliste neueste zuerst (`chat_listing.rs`: «Newest arrival first»). Der Org-Pfad dreht sie um (`org_message.rs`, `chat_lines_from_messages` mit `.rev()`), der Personal-Pfad `latest_personal_messages` (`personal_chat.rs`) nicht. Das trifft jede Personal-**Conversation** mit mehr als einer Nachricht, nicht nur den versteckten Chat, der mit einer ungelesenen Nachricht zurückkam (conversation-list-web-parity 07). Neu: Der Personal-Verlauf kommt älteste zuerst, wie Org.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/personal_chat.rs`

**Status:** done

- [x] **Provider** (`TeamsPersonalLibraryChat::latest_messages` mit Live-page-fetch, die Funktion, die die Shell beim Öffnen ruft): Eine chatsvc-Liste neueste zuerst kommt als Zeilen älteste zuerst an.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.
- [x] **Manual:** Den Personal-Direct mit mehreren Nachrichten im **Hub** öffnen; die älteste steht oben, die neueste unten. Ergebnis unter `## Comments`.

## Comments

- 2026-12-10 Diagnose: Der **Hub** zeigt die Zeilen in der Reihenfolge, die `ChatProvider::latest_messages` liefert, und sortiert nicht. Org: `latest_org_messages` → `chat_lines_from_messages` dreht die chatsvc-Seite (`.rev()`). Personal: `latest_personal_messages` mappt `fetch_messages` ohne Umdrehen. Beide Personal-Wege (Library-page-fetch und Cookie-Session) laufen durch diese eine Funktion, also jede Personal-**Conversation**; die Rückkehr des versteckten Chats (conversation-list-web-parity 07) ist nicht beteiligt, sie hat ihn nur sichtbar gemacht. hub.sqlite (lesend) speichert keine Nachrichten, nur die Zeile.
- Provider-Test `personal_history_reads_oldest_first_from_the_newest_first_chatsvc_list` in `crates/xbabel-teams/tests/personal_history_order.rs` (chatsvc-Antwort `hallo, h, hhh`): RED `left: ["hallo", "h", "hhh"]`, `right: ["hhh", "h", "hallo"]`; nach `.rev()` in `latest_personal_messages` GREEN.
- 2026-12-10, manueller Check bestanden mit `3f3b2d63f` (plus Merge von main): Im **Hub** steht im Personal-Direct mit joe@example.net die älteste Nachricht oben und die neueste («hallo») unten; der Nutzer bestätigt die Reihenfolge.
