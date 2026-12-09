# 06: Calls side column

**What to build:** The side column of **Calls** becomes cards. «Anrufen» / «Call»: one field for a **Person**, a number, or an email with a `Phone` icon button, keeping everything the current person search offers. «Meeting beitreten» / «Join meeting»: the link field with a `LogIn` icon button. «Kurzwahl» / «Speed dial»: the **SpeedDial** entries. History: each row is a row card with avatar, a direction icon (`PhoneOutgoing`, `PhoneIncoming`, `PhoneMissed`), duration, and date, with the **Provider** micro-icon instead of the **Account** label.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_calendar/calls.rs`, `crates/xbabel-app/src/surface/calls.rs`, `crates/xbabel-app/src/controller/dial.rs`, the **InterfaceLanguage** catalog

- [ ] **Hub** (call field): one field resolves a directory **Person**, a number, and an email the way the two former fields did.
- [ ] **Hub** (card titles): «Anrufen», «Meeting beitreten», «Kurzwahl» and their English forms.
- [ ] **Hub** (history row): direction (outgoing, incoming, missed), duration, date, and **Provider**; no **Account** label.
- [ ] `crates/xbabel-app/src/ui_calendar/calls.rs` renders the three cards with icon buttons and the history through the row card.
- [ ] The allowlist rows of ticket 02 for **Calls** are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
