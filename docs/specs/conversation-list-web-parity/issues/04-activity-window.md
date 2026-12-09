# 04: Chats ohne Aktivität seit 183 Tagen verlassen die Liste

**What to build:** Chats und Gruppen listen eine **Conversation** nur, wenn ihre letzte Nachricht laut **Provider** höchstens 183 Tage vor der jüngsten Aktivität im **Hub** liegt. Angeheftete **Conversation**s und solche ohne bekannte Zeit bleiben (ADR-0033).

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** done

- [x] **Hub** (`HubController::chat_list_rows`): Eine Direct-**Conversation** 184 Tage vor der jüngsten Aktivität fehlt; eine 182 Tage davor bleibt.
- [x] **Hub** (`HubController::group_list_rows`): Dieselbe Regel gilt für Gruppen und **MeetingChat**s.
- [x] **Hub** (`HubController::chat_list_rows`): Eine angeheftete **Conversation** vor 184 Tagen bleibt.
- [x] **Hub** (`HubController::chat_list_rows`): Eine **Conversation** ohne bekannte Zeit bleibt.
- [x] `./scripts/quality-gate.sh` und `./scripts/check-agent-guardrails.sh` grün.

## Comments

- 2026-12-07: Hub-Tests in `crates/xbabel-app/src/controller/chats/tests/chat_list_window.rs` gegen den echten `TeamsOrgLibraryChat` (Zeit über `with_conversation_messages`, angeheftet über `with_list_flags`), Uhr über den neuen Test-Hook `set_conversation_clock` (Muster wie `set_call_clock`): `a_direct_without_activity_for_183_days_leaves_the_chats_list` (RED→GREEN), `a_pinned_direct_stays_listed_however_old` (RED→GREEN), `a_group_and_a_meeting_chat_without_activity_for_183_days_leave_the_groups_list` und `a_direct_without_a_known_activity_time_stays_listed` (sofort grün über dieselbe Regel; letzterer per Mutation `None → false` rot geprüft).
- Ort der Regel: `visible_conversations`, neben dem Versteckt-Filter. So folgen Chats, Gruppen, Ungelesen-Zähler und **Today** derselben Liste, und ein uralter ungelesener Chat zählt nicht im Badge, ohne in der Liste zu stehen. Spec entsprechend angepasst.
- 2026-12-07 (Gate-Fix): Die erste Fassung zählte das Fenster ab der Systemuhr (`set_conversation_clock` + `Utc::now()`). Das Quality-Gate fiel mit 16 bestehenden Hub-Tests, deren Fixtures Aktivität um 1970 setzen. Neu zählt das Fenster ab der jüngsten Aktivität im **Hub** (ADR-0033 ergänzt). Die Fenster-Tests stehen auf einer Basiszeit in 2001 mit einer Anker-**Conversation**; gegen die Systemuhr-Fassung liefen drei davon rot, danach grün. Uhr-Feld und Hook sind entfernt.
