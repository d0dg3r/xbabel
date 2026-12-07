# 05: Leere Org-Chats jeder Art verlassen die Liste

**What to build:** Der Org-**Provider** lässt eine Zeile mit `properties.isemptyconversation: "True"` weg, egal ob Direct, Gruppe oder **MeetingChat**. Bisher galt das nur für **MeetingChat**s. Der Webclient zeigt keinen der 9 leeren Gruppen- und 1:1-Chats aus dem Live-Vergleich vom 2026-12-08, auch nicht den vom 2026-11-13 (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/org_message_io.rs`

**Status:** done

- [x] **Provider** (`list_org_conversations`): Eine leere Gruppe und ein leerer Direct erscheinen nicht; ein Direct mit Nachrichten bleibt.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-08: Provider-Test `org_listing_omits_an_empty_group_and_an_empty_direct` in `crates/xbabel-teams/tests/org_conversation_list.rs`, RED→GREEN. Die Bedingung `kind == MeetingChat` vor `conversation_is_empty` ist entfernt; der bestehende Meeting-Test bleibt grün.
- 2026-12-08 Live-Check (App neu gestartet, Differential-Schleife gegen den Org-Webclient): Org-Cache 143 → 134. Anzeige-Modell (Cache minus versteckt/gelöscht minus 183-Tage-Fenster ab jüngster Aktivität): 15 Chats, 0 davon nicht im Webclient. Offen: 1 Web-Favorit (Ordner «Favorites», ohne `properties.favorite`) → Ticket 06. Ausgangslage vor der Spec: 153 Org im **Hub** gegenüber 21 im Webclient.
