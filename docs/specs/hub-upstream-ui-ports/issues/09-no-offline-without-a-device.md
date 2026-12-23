# 09: No Offline mark for a person without a device

**What to build:** A person for whom Teams reports «Offline» without any device shows no **Presence** mark. A real «Offline» stays.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_presence.rs`, `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-teams/src/personal_chat/presence.rs`, `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/chats/directory.rs`, `vendor/teams-engine/crates/chatsvc/src/presence.rs`, `docs/specs/teams-personal-presence-and-read/spec.md`

**Status:** claimed

**Upstream:** `d9e31026`

- [ ] Teams **Provider** (`xbabel-teams`), Org lookup: «Offline» without a device type is unknown; with one it is Offline.
- [ ] Teams **Provider**, Org push: the same rule, once the engine passes the device type on. If the push does not carry the field, a push without it never turns a known Offline into unknown; the finding goes under Comments.
- [ ] Teams **Provider**, Personal: the same rule. A value the **Hub** does not know is unknown, no longer Offline.
- [ ] Every other **Presence**, including InCall and Away with «out of office», ignores the device type.
- [ ] **Hub**: an unknown reading shows no dot and no label in the list, the header, and the inspector.
- [ ] **Hub**: an unknown reading after Available removes the old mark.
- [ ] **Hub**: a failed lookup removes nothing.
- [ ] **Hub**: the own **Account**'s **Presence** is unchanged.
- [ ] The decision «unknown values to Offline» in teams-personal-presence-and-read is amended with a link to this ticket.
- [ ] A changed vendor file has its row in the ledger.
- [ ] Headless test at the seam each checkbox names.

## Comments

- 2026-12-23 (agent, `feat/hub-upstream-ui-ports`): `participant_presence_reading` in `org_presence.rs` holds the rule for Org lookup, Org push and Personal. A reading is `Option<PresenceStatus>`; `None` means Teams answered and knows no **Presence**. A failed lookup hands nothing out.
- **Push:** no capture in this repo shows an Org push with a `deviceType`, and upstream never reads one from a push either. So the engine passes the field on, but an «Offline» without it does not count as «no device». The **Hub** shows Offline and asks the lookup on the next tick (`device_unstated`). If the lookup had already said «unknown», that answer stays. After an unknown *push* the lookup is asked (`after_an_unknown_push_an_offline_without_a_device_asks_the_lookup`). A push with a device type, or with any other status, applies at once. Ticket 15 is the place to watch a real push.
- **Out of office:** the Org lookup names it in `calendarData`, not in the activity, and the lookup ignored it until now. An Offline with it reads Away now; otherwise a person out of office without a device would have lost the mark. Every other status stays as it is (`an_out_of_office_calendar_leaves_every_presence_but_offline_alone`). The push still reads Away for anyone out of office, as before this ticket.
- The inspector looked a second time under the e-mail address. Nothing stores a reading under an address, so that step is gone; list, header and inspector share `direct_presence`.
- Red before green: `an_org_offline_without_a_device_is_unknown_and_with_one_stays_offline`, `an_out_of_office_calendar_is_away_even_offline_without_a_device`, `an_org_answer_without_an_availability_is_an_error`, `an_org_push_offline_without_a_device_leaves_the_device_open`, `an_availability_the_hub_does_not_know_is_unknown`, `a_personal_offline_without_a_device_is_unknown_and_with_one_stays_offline`, `a_pushed_offline_without_a_device_stays_until_the_next_lookup_answers`, `a_pushed_offline_without_a_device_brings_no_mark_back_for_an_unknown_person`. Green on the first run because the wider type already carried them, checked by breaking the code: `an_unknown_reading_takes_the_mark_from_list_header_and_inspector`, `an_unknown_push_takes_the_mark_too`, `a_refused_getpresence_leaves_the_mark_of_a_personal_row`, `a_personal_offline_without_a_device_takes_the_mark_and_leaves_the_own_presence`. Kept as they were: `the_own_personal_presence_stays_offline_without_a_device`, `an_org_lookup_reads_every_other_presence_without_asking_for_a_device`.
