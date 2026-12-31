# 31: Owner decisions from wave 3

**What to build:** A yes or no from the owner for each question. A yes becomes its own ticket or spec; a no is noted here. See [spec](../spec.md).

**Blocked by:** None (can start immediately)

**Touches:** none (owner decision)

**Status:** ready-for-human

**Upstream:** see each question

- [ ] **Remind me about a message** (`a94efbc6`). Teams keeps such reminders for the user, so they are the same on every device. Recommended: yes, as an entry in the reply list of **Today**, once the Today loop is merged.
- [ ] **Unsent text is the same here and in Teams** (`014a1a11`). A half-written message on the phone goes on in the **Hub**. Recommended: later. It needs a rule for which side wins, and it sends unfinished text to Microsoft.
- [ ] **Accept or block a chat from somebody new** (`e1525c49`). Today such a **Conversation** opens like any other. Recommended: yes, small: a line above the composer with «Annehmen» and «Blockieren».
- [ ] **Blocked or possibly harmful messages are marked** (`f4aca01d`, `b87beb8a`). Recommended: the mark yes; «send anyway» and «report to the admin» no.
- [ ] **Screen readers** (`802b37bd`, `00e16897`, `750d3147`, `b242113e`, `57a4faf7`). The **Hub** gives its lists and buttons no names for screen readers. Recommended: yes, as an own spec, because it touches every surface.
- [ ] **Join with the sound of the room** (`c36d04f5`). In a meeting room with its own device, the **Hub** joins without microphone and speaker. Recommended: yes, small, in the join form.
