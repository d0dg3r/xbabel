# Teams Provider from rusty-teams Libraries

The **Hub** is the only window for Teams chat, directory lookup, and native **Call**s. Those behaviours come from the rusty-teams library crates `session`, `chatsvc`, and `calling`, compiled in as one **Provider** behind the existing capability contracts. The rusty-teams application shell stays in that repository.

## Considered Options

- **Fork rusty-teams**: rejected in ADR-0002. Its tenant switch restarts the process, and the **Hub** keeps several **Account**s live at once.
- **A second window or an embedded rusty-teams shell**: rejected so chat, search, and **Call**s stay on the **Hub** surface.
- **Out-of-process IPC plugin**: rejected for this **Provider**. Video frames and call controls belong in the **Hub** window, and ADR-0005 already keeps core providers in-process.

## Consequences

- xbabel builds against `../rusty-teams` `main` at `e7a358ae`, including the vendored WebRTC and GPUI patches that `calling` needs (`session`, `chatsvc` including `personal/`, and `calling` plus calling fixes). Org and Personal come from that same revision.
- A **Call** is the 1:1, the call started from a group **Conversation**, and the scheduled Teams meeting, including audio, video, and screen share, all through `calling`. That replaces the meeting-borrow rule in ADR-0006. Meet, Zoom, Jitsi, Nextcloud Talk, and BigBlueButton stay on the **MeetingStage** (ADR-0003).
- On a Teams Org **Account** the **Provider** covers **Conversation**s, **Channel**s, **Presence**, and message behaviour taken from `chatsvc`: files, adaptive cards, reactions, GIFs, edit, soft-delete and its undo, typing, read receipts, and **ScheduledMessage**s. **Channel**s are their own list beside **Conversation**s and are empty in the Personal **Context**. The page bridge is not the source for that surface. ADR-0006's bridge remains the description of today's code until this **Provider** lands.
- Sign-in still uses the headless Chromium **Session** from ADR-0015. The `session` crate speaks to that browser. It does not replace it with a second client window.
- A Personal **Account** is in this **Provider** too, on its own **Session** at `teams.live.com`, keeping full contract and **Hub** parity shape with Org **Account**s. Work IC3 refuses a personal Microsoft account (`AADSTS9002332`). Wave 1 runs Org **Call**s plus realtime chat and Personal **DirectoryPerson** search, list, history, and send live while keeping Personal **Presence**, reactions, files, cards, GIFs, edit, delete, typing, read receipts, **ScheduledMessage**s, **Channel**s, and **Call**s gated until captured; Wave 2 runs the `teams.live.com` signaling, Trouter, and TURN capture and plugs Personal into the same native `calling` media pipeline instead of falling back to a **MeetingStage** for 1:1 **Call**s. A Personal scheduled meeting stays a **MeetingStage** until Personal **Call** capture lands.
- An active **Call** is a surface in the **Hub** window: tiles, shared screen, answer (audio or video), reject, hang up, mute, device selection, and noise suppression. Beside the media surface, the **Hub** hosts an in-call companion panel for the **Call**'s **Conversation** (live chat), the **Participant**'s **Person**-linked **MailMessage**s, and **UnifiedEvent**s / scheduling, while other **Conversation**s and **Channel**s stay reachable behind a compact active-**Call** bar. There is no second window.
- Two **Account**s stay live together (ADR-0004). The one-active-account limit in that PR's ADR 0025 belongs to the rusty-teams app and is not copied.
- One **Account** has one active **Call**. The other **Account** is unaffected. Accepting an incoming **Call** on the busy **Account** ends the active one. Rejecting it leaves the active **Call** in place.
- A failure from `chatsvc` or `calling` is shown in the **Hub**. The page bridge is not a fallback. It leaves once this **Provider** owns the surface.
- A **DirectoryPerson** whose email matches a **Person** stays a **DirectoryPerson**. The **Hub** may show the linked **Person**. The hit does not become an **AddressBookSource** entry.
