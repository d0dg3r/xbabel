# 26: New-chat card rows look alike

**What to build:** In the new-chat card (ticket 05), a **Person** without a chat route (David Probst, Greta Muster, Hanna Demo in the seed) is drawn in a smaller, dimmer text with less indent than a **Person** who has one. The list looks broken rather than intentional. Every row uses the same size, indent and row height. A **Person** without a route stays recognisable as not chat-able in a deliberate way: dimmed text at the same size, plus a short plain-word reason («kein Chat-Konto» / «no chat account») or a disabled look. Found by ticket 14's second screenshot run.

**Blocked by:** None

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/people/neuer_chat_card.rs`, `crates/xbabel-app/src/ui_people.rs` (or wherever the card rows are drawn), the catalog under `crates/xbabel-app/src/controller/interface_language/` for the reason text

- [x] **Hub** (row model): every new-chat card row carries the same row kind for layout; a **Person** without a chat route is marked unavailable with a localized plain-word reason in German and English.
- [x] The card shell draws every row at the same text step, indent and height, and draws the unavailable mark from the Hub (shell test).
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Tests (`controller/people/neuer_chat_card.rs`): Hub row model `new_chat_card_marks_a_person_without_a_chat_route_as_no_chat_account_in_german` (red: compile), `…_in_english` and `new_chat_card_leaves_a_person_with_a_chat_route_available` (green on first run, covered by the first slice); shell `new_chat_card_draws_every_row_alike_and_the_unavailable_mark_from_the_hub` (red: row helper missing). Every row is one `NeuerChatCardLine` drawn by `neuer_chat_card_row` in `ui_calendar/chats.rs` at the rail copy step, its indent and a 26 px height; a **Person** without a route is dimmed with «kein Chat-Konto» / «no chat account».
