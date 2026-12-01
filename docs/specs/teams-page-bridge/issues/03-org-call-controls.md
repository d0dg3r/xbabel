# 03: Org call controls through the page bridge

**What to build:** Place, answer, reject, hangup, and local microphone mute on a Teams Org 1:1 **Call** drive the signed-in **Session**. The Hub keeps the call states it already shows.

**Blocked by:** 01: Conversation list and presence from the Teams page

**Status:** ready-for-agent

- [ ] Place on a 1:1 conversation id reports dialing until the page reports connected.
- [ ] Answer, reject, and hangup report the call state the Hub already understands.
- [ ] Local mute and unmute toggle the microphone in the page, not another participant.
- [ ] A missing call action fails instead of inventing a connected call.
- [ ] Tests drive a fixture page through the existing call parser, with no browser and no tokens on disk.
