# Prototype Spikes

Throwaway technical spikes created with `/prototype` before locking down Milestone 1 specs. Excluded from the main Cargo workspace (`exclude = ["spikes/*"]`).

## Milestone 1 Spikes

1. **Spike A — `spikes/wayland-stage` (Validated on `spike/wayland-stage`)**
   Validated hosting an isolated Chromium-based `--app` `MeetingStage` (Jitsi, Google Meet, PipeWire screen sharing, per-partition `--user-data-dir`, and live CDP control) alongside GPUI on Linux/Wayland (Hyprland). See [ADR-0003](../docs/adr/0003-hybrid-calling-and-meeting-stage.md).
2. **Spike B — `spikes/teams-dual-session` (Validated on `spike/teams-dual-session`)**
   Validated concurrent isolated Microsoft Teams sessions (Org `https://teams.cloud.microsoft/` + Personal `https://teams.live.com/v2/`) in a single GPUI controller without restarts or on-disk token persistence; confirmed both use Teams v2 `react-web-client`, MSAL `localStorage`, and `msal.cache.encryption`. See [ADR-0004](../docs/adr/0004-multi-account-contexts-and-auth.md).
3. **Spike C — `spikes/teams-page-bridge` (probed on a signed-in Org session)**
   A signed-in Teams v2 page does not define `window.xbabel`. `window.msTeamsCalling` is a per-account `WeakRef` whose `deref()` exposes presence, message, and calling services. The chat list is the left rail (`chat` and `muted-chat`), not an Apollo list-all. See [the page-bridge spec](../docs/specs/teams-page-bridge/spec.md).
4. **Spike D — `spikes/sip-softphone` (local UDP loopback)**
   `rvoip-sip` `Endpoint` drives a single-process Alice/Bob UDP call with place / answer / mute / hangup — enough to adopt for `xbabel-sip` / Milestone 2 softphone v1. See [sip-softphone README](sip-softphone/README.md).
5. **Spike E — `spikes/matrix-chat` (matrix-sdk dry-run + optional live env)**
   `matrix-sdk` `0.20` restore_session / sync_once / joined_rooms / send maps to `ChatProvider`. Access token in keyring; `user_id` + `device_id` stay in config. See [matrix-chat README](matrix-chat/README.md).
6. **Spike F — `spikes/slack-chat` (Web API dry-run + mock + optional live token)**
   OAuth v2 user_scope URL shape, `auth.test` / `conversations.list` (im+mpim+private) / history / `chat.postMessage` map to `ChatProvider`. Tokens in keyring; `team_id`/`user_id` in config. See [slack-chat README](slack-chat/README.md).
7. **Spike G — `spikes/nextcloud-talk` (Spreed OCS dry-run + mock + optional live app password)**
   Room list / chat history / send / mark-read map to `ChatProvider`; keep type 1+2, drop public+changelog. Calls stay on **MeetingStage**. See [nextcloud-talk README](nextcloud-talk/README.md).
8. **Spike H — `spikes/babelfish-mcp` (draft-only stdio MCP + fake Hub state)**
   Content-Length JSON-RPC, whitelist reads + `create_draft`, no send/call tools; optional Ollama smoke. See [babelfish-mcp README](babelfish-mcp/README.md) and [ADR-0013](../docs/adr/0013-babelfish-draft-only-mcp.md).
9. **Spike — `spikes/today-variants` (throwaway HTML, not validated)**
   Three layouts of the **Today** landing section (ADR-0014), same rules, switchable with `?variant=`. See [today-variants README](today-variants/README.md).
10. **Spike — `spikes/settings-shell` (throwaway HTML, Variant A chosen)**
   Three Teams-grade layouts of **Settings** across all 14 providers. **Variant A (Teams Studio Master-Detail)** chosen. See [settings-shell README](settings-shell/README.md).
11. **Spike — `spikes/call-stage-variants` (throwaway HTML, Variant B chosen)**
   Three structural layouts of the active 1:1 **Call** surface, **Chat** / **Mails** / **Kalender** companion, and **DirectoryPerson** search → 1:1 **Call**, switchable via `?variant=A|B|C`. **Variant B (Modulares Widget-Cockpit)** chosen. See [call-stage-variants README](call-stage-variants/README.md).
12. **Spike — `spikes/hub-shell-layout` (throwaway HTML, Variant B chosen)**
   Three shell geometries (Flex-fill / Max-measure / Dense studio) at narrow/normal/wide for **Drafts** height fill + **Calls** non-overlap; switchable via `?variant=` + width/scene. **Variant B (Fill + Max-Measure)** chosen. See [hub-shell-layout README](hub-shell-layout/README.md) and [ADR-0020](../docs/adr/0020-hub-shell-layout-geometry.md).
13. **Spike — `spikes/teams-personal-calling-capture` (signalling seen, 2026-12-03)**
   Personal 1:1 uses Skype flightproxy conv/cc, Trouter, and `edge.skype.com/trap/tokens`. Org `epconv` URLs are not a drop-in. See [teams-personal-calling-capture README](teams-personal-calling-capture/README.md).
14. **Spike — `spikes/teams-personal-call-attach` (TURN via SkypeToken, 2026-12-03)**
   Page-fetch with an in-page SkypeToken gets a trap/tokens grant. `CallEngine` was not started; Org `epconv` + IC3 stay the wrong signalling path. See [teams-personal-call-attach README](teams-personal-call-attach/README.md).
15. **Spike — `spikes/column-scroll-contract` (throwaway HTML, Variant A chosen)**
   Three scroll contracts for Settings master-detail when the window is smaller than the content. **Variant A (independent pane scrolls)** chosen — master and detail each own a scrollbar; rail/area nav never scroll. See [column-scroll-contract README](column-scroll-contract/README.md) and [ADR-0021](../docs/adr/0021-column-scroll-contract.md).
16. **Spike — `spikes/hub-premium-ui` (throwaway HTML, interactive)**
   Interactive **Obsidian Craft** redesign spike (Inset Workspace, Obsidian/Graphite elevation ladder + Champagne Gold `#D4A84B`, Pro-Stream Chats, Multi-Source micro-badges, persistent Live-Meeting/Call Pill, Context Inspector, `Ctrl+K` Universal Palette), with live A/B toggle against Indigo and legacy ADR-0017 Navy (`?theme=obsidian|indigo|legacy`). See [hub-premium-ui README](hub-premium-ui/README.md).
17. **Spike — `spikes/readme-public-variants` (throwaway HTML, Variant B chosen)**
   Three structural layouts of the public GitHub README (poster / story / sheet), same pitch and screenshots, switchable with `?variant=`. **Variant B (Story) with A's social-preview hero** chosen. See [readme-public-variants README](readme-public-variants/README.md).
18. **Spike — `spikes/teams-personal-avatar-fetch` (validated 2026-12-07)**
   Consumer avatars (`8:live:`) come from the Teams Personal MT proxy `teams.live.com/api/mt/beta/users/{mri}/profilepicturev2?displayname=…&imageUri=…` fetched in-page with the imageauth cookie: a real photo for 4 of 4 contacts. Direct substrate is CORS-blocked in the page and "network busy" via curl. Teams Org itself shows only initials for these people. See [teams-personal-avatar-fetch README](teams-personal-avatar-fetch/README.md).
19. **Spike — `spikes/screen-reader` (validated on X11, 2026-12-31)**
   The published `gpui-kit` 0.7.1 hands roles, names, selection and presses to a screen reader on Linux over AT-SPI. An element without a role does not arrive. See [screen-reader README](screen-reader/README.md).
20. **Spike — `spikes/today-loop` (throwaway HTML, Variant C chosen)**
   Three structural layouts of **Today**, the focused stream, and an optional rail for the day loop in ADR-0043, switchable with `?variant=`. **Variant C (Begleiter)** chosen: no rail, **Today** companion beside the stream. See [today-loop README](today-loop/README.md) and [ADR-0044](../docs/adr/0044-today-loop-layout-is-companion.md).
