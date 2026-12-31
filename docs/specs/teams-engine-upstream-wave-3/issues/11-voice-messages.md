# 11: Voice messages

**Status:** done

**Blocked by:** 08

**Touches:** vendor/teams-engine/crates/calling, vendor/teams-engine/crates/chatsvc, crates/xbabel-teams, crates/xbabel-app

## What to build

Record, send and play a voice message. A small prototype of the composer control comes first.

## Commits

- `72eec39b` feat(chat): record and send voice messages
- `34ff028f` feat(chat): play voice messages

## Acceptance criteria

- [x] The engine part is taken or adapted, with its tests
- [x] **Provider**: a voice message is sent to and read from a **Conversation**
- [x] `HubController` records, cancels and sends; nothing is sent without a click
- [x] Record and play controls: `ui_*.rs` and `main.rs` call these methods

## Notes

- The owner chose variant B of the prototype: the recording takes the place of the text field, and «Senden» works straight from the recording.
- The microphone is offered in a Direct, group and meeting **Conversation** of Teams Org and Teams Personal. A **Channel**, an edit and a reply have none.
- Leaving the **Conversation** closes the microphone and drops the recording. A recording that was already sent still goes out.
- A recording ends by itself after ten minutes and then waits for a click.
- A sent voice message is a **PendingMessage** like a text: a refused one keeps its sound and can be sent again.
- Recording and playing run through `pw-cat` on the devices of the **Settings**. A received recording loads on the click, not before.
- Not checked live: ticket 16.
