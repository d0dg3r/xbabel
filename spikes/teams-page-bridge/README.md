# Spike C — Teams page bridge

Throwaway probe. Not part of the Cargo workspace. Question: can a signed-in Teams v2 page supply the Hub's `xbabel.*` contract (conversation list, latest lines, plain-text send, presence, Org call control) without Microsoft Graph and without writing tokens to disk?

## Verdict

Yes. On a signed-in Org session (`teams.cloud.microsoft`, `react-web-client`) `window.xbabel` is absent, and the page already holds the services the bridge needs.

`window.msTeamsCalling` is one entry per account. The value is a `WeakRef`. `deref()` returns the live service bag. Nothing from that bag was written to a file. No message was sent and no call was placed.

## What the page exposes

- **Conversation list:** the left rail `[data-tid="simple-collab-dnd-rail"]` had `data-item-type` values `chat` (25) and `muted-chat` (4), plus `channel`, `team`, and folders. Channels stay out of the Hub list. Thread-shaped ids (`19:` or `@thread`) appear on rail attributes, including `data-fui-tree-item-value`. Row `id` attributes on chat rows are a different shape, so the bridge must not assume the element id is the conversation id.
- **Not a list API:** `conversationsStore` is an Apollo client with `getConversation`, not a list-all method. Its cache held calling queries, not the chat list. The rendered rail is the list source this probe could prove. A virtualized rail can omit rows that are scrolled out of view.
- **Open thread:** the open pane exposes `[data-tid="chat-pane-item"]` and a compose box `[data-tid="ckeditor"]` (`role="textbox"`). Send control: `[data-tid="newMessageCommands-send"]`. `messageService.createMessage` and `messageFetchService.getLastMessage` / `getReplyChain` exist. They were not called.
- **Presence:** `presenceService.getPresence`.
- **Org call:** `callingService.startCall`, `callingService.acceptCall`, `callingService.leaveCall`, `activeCallsService.getActiveCalls` / `hasActiveCall`. No function name on `callingService` contained `reject`. `callMuteService` mutes other participants. Local microphone mute was not confirmed on that service.
- **Webpack:** `webpackChunk_msteams_react_web_client` accepts a require callback, but the module cache was empty. Minified constructor names are not a contract. The service bag is the handle.

## How to re-run

Attach to the debug port of a signed-in xbabel Teams session and evaluate read-only probes. Read `/json/list` by `Content-Length`. Do not persist `localStorage`, cookie values, message bodies, or display names.
