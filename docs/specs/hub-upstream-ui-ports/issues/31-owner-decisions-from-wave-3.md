# 31: Owner decisions from wave 3

**What to build:** A yes or no from the owner for each question. A yes becomes its own ticket or spec; a no is noted here. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** none (owner decision)

**Status:** done

**Upstream:** see each question

- [x] **Remind me about a message** (`a94efbc6`). Teams keeps such reminders for the user, so they are the same on every device. Recommended: yes, as an entry in the reply list of **Today**, once the Today loop is merged.
- [x] **Unsent text is the same here and in Teams** (`014a1a11`). A half-written message on the phone goes on in the **Hub**. Recommended: later. It needs a rule for which side wins, and it sends unfinished text to Microsoft.
- [x] **Accept or block a chat from somebody new** (`e1525c49`). Today such a **Conversation** opens like any other. Recommended: yes, small: a line above the composer with «Annehmen» and «Blockieren».
- [x] **Blocked or possibly harmful messages are marked** (`f4aca01d`, `b87beb8a`). Recommended: the mark yes; «send anyway» and «report to the admin» no.
- [x] **Screen readers** (`802b37bd`, `00e16897`, `750d3147`, `b242113e`, `57a4faf7`). The **Hub** gives its lists and buttons no names for screen readers. Recommended: yes, as an own spec, because it touches every surface.
- [x] **Join with the sound of the room** (`c36d04f5`). In a meeting room with its own device, the **Hub** joins without microphone and speaker. Recommended: yes, small, in the join form.

## Decisions

The owner followed every recommendation on 2026-12-31.

- **Remind me about a message:** yes, [ticket 32](32-remind-me-about-a-message.md), after the Today loop.
- **Unsent text the same here and in Teams:** not now. No ticket.
- **Accept or block a chat from somebody new:** yes, [ticket 33](33-accept-or-block-a-new-chat.md).
- **Blocked or possibly harmful messages:** the mark yes, [ticket 34](34-blocked-and-harmful-messages-are-marked.md). «Send anyway» and «report to the admin» no.
- **Screen readers:** yes, as an own spec, [ticket 36](36-spec-for-screen-readers.md).
- **Join with the sound of the room:** yes, [ticket 35](35-join-with-the-sound-of-the-room.md).
