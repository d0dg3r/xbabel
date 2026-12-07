# 06: «Angeheftet» liest auch den Teams-Favoriten-Ordner

**What to build:** Das neue Teams legt Favoriten im Ordner «Favorites» der Conversation-Folders ab (CSA), nicht mehr in `properties.favorite`. Der Org-**Provider** meldet `conversation_pinned` auch für jede **Conversation** in diesem Ordner. Sonst blendet das Zeitfenster aus Ticket 04 einen alten Favoriten aus, den der Webclient zeigt (Live-Vergleich 2026-12-08: ein Direct vom 2026-05-10). Die Engine liest den Ordner schon (`chatsvc::Pins::pinned_chats`).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_chat/mod.rs`

**Status:** ready-for-agent

- [ ] **Provider** (`TeamsOrgLibraryChat`): Eine **Conversation** im Favoriten-Ordner meldet `conversation_pinned == true`, auch ohne `properties.favorite`.
- [ ] **Hub** (`HubController::chat_list_rows`): Ein Favorit aus dem Ordner, 184 Tage vor der jüngsten Aktivität, bleibt gelistet.
- [ ] Ein fehlgeschlagener Ordner-Abruf lässt die Liste stehen und gilt als «nicht angeheftet» (kein Fehler in der Liste).
- [ ] Live: `./scripts/dev/teams-list-parity.sh` geht grün (vorher rot mit genau diesem Direct). Das Anzeige-Modell in `scripts/dev/teams_list_parity.py` kennt dafür den Favoriten-Ordner; der Org-Probe gibt ihn mit aus ([teams-live-probes](../../../agents/teams-live-probes.md)).
- [ ] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments
