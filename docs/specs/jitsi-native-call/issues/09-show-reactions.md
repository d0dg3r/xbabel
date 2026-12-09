# 09: Show reactions

**What to build:** Reactions that others send in a Jitsi meeting (raised hand, applause, and the rest of the jitsi-meet set) appear briefly in the cockpit next to the sender. The **Hub** does not send reactions.

**Blocked by:** 07

**Touches:** `crates/xbabel-jitsi/`, `crates/xbabel-app/src/controller/call_cockpit.rs`, `crates/xbabel-app/src/ui_call_cockpit/media.rs`

**Status:** done

- [x] **Provider** `xbabel-jitsi`: a bridge `EndpointMessage` with `name: "reactions"` yields a reaction event with sender and reaction ids; unknown payloads are ignored.
- [x] **Hub**: the cockpit state shows the reaction next to that **Participant** for a short time, then clears it. There is no send path.
- [x] `ui_call_cockpit/media.rs` renders the reaction the **Hub** returned.

**Note:** `CallEvent::Reactions { participant_id, reactions }` carries `CallReaction`s (the jitsi-meet set plus `RaisedHand`, which comes from `jitsi_participant_raisedHand` in MUC presence when the hand goes up). The **Hub** keeps the last reaction per **Participant** (`controller/call_reactions.rs`) on `CallParticipantRow::reaction` and `CallRemoteTile::reaction`, and clears it four seconds after `expire_call_reactions` first saw it; the shell ticks that clock in `poll_jitsi_call` (`ui_stage.rs`), so `main.rs` needed no new line. The tile markers moved from `ui_call_cockpit/media.rs` into the sibling `tile_marks.rs`, which renders the reaction as an emoji badge in the tile corner.

## Comments

- Review fix: `CallState::Ended` forgets the reactions of the ending **Account** only (`forget_call_reactions`), so the next Jitsi **Call** starts without the last one's (`the_next_jitsi_call_starts_without_the_last_calls_reactions`).
