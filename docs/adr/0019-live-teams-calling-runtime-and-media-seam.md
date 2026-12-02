# Live Teams Calling Runtime, Media Seam, and Parity Waves

xbabel wires live Microsoft Teams **Call**s, realtime **Conversation** messaging, and **DirectoryPerson** lookup into the **Hub** over a Tokio background runtime in `xbabel-app` paired with a framework-free Command/Event and raw BGRA buffer seam in `xbabel-core`. **Account** parity between Org and Personal ships in two waves on the same contracts: Wave 1 runs Org **Call**s, realtime chat, and Personal search/chat live, while Wave 2 captures `teams.live.com` signaling, Trouter, and TURN in `xbabel-teams` to plug Personal into the same native `calling` media pipeline.

## Considered Options

- **Share one Trouter `Realtime` socket by forking `calling`**: rejected because modifying `../rusty-teams/crates/calling` creates ongoing merge/pin drift; running two `Realtime` connections with distinct `InstanceNames` keeps `calling` unmodified.
- **Put Tokio or GPUI (`RenderImage`) types inside `xbabel-core`**: rejected to preserve fast, deterministic, headless **Hub** and **Provider** tests without a UI actor or async runtime.
- **Route Personal 1:1 **Call**s through `MeetingStage`**: rejected because it breaks the unified **Hub** split layout (live chat, **Person**-linked **MailMessage**s, and **UnifiedEvent** scheduling beside the **Call**) and omits DeepFilterNet3 audio quality.
- **Enable Linux computer-audio sharing (`SetShareSound`) via `parec @DEFAULT_MONITOR@` in V1**: rejected for V1 because PipeWire/PulseAudio monitor capture includes xbabel's own playout and causes echo; defer until per-app exclusion exists.

## Consequences

- `xbabel-app` owns a background `tokio::runtime::Runtime` and event pump translating `EngineEvent`, `CallUpdate`, and `RealtimeEvent` into **Hub** state updates and GPUI `cx.notify()` calls, plus `CallPictures` (`RenderImage` upload and explicit `cx.drop_image` cleanup on frame replacement or stop).
- `xbabel-core` remains synchronous and framework-agnostic, carrying Commands/Events for **Call** lifecycle, audio/video devices, `MicSettings`, `CallHealth`, and raw BGRA `VideoPicture` frames.
- `TeamsSessionManager` (ADR-0002 / ADR-0015) remains the Chromium launcher; each live **Session** attaches `session::CdpTransport` handles (`session` + `poll_session` for `CallEngine`) and calls `Session::persist_msal_key()` after sign-in so persistence stays inside the browser profile with zero plaintext token files on disk (ADR-0004).
- Org **Call** signaling and Org chat realtime run on two separate `chatsvc::Realtime` instances distinguished by `InstanceNames`.
- V1 Linux media quality enables DeepFilterNet3 (`NoiseSuppression::Auto`, switchable to `Low`/`Off`), triggers explicit `RefreshDevices` (since Linux `device_watch` is a no-op), uses Wayland `SharePicker::Portal` / PipeWire screen sharing, and leaves `BlurStage` and Linux `SetShareSound` out of V1.
- Wave 2 houses the Personal (`teams.live.com`) signaling and realtime adapter inside `xbabel-teams` (reusing `calling`'s WebRTC audio/video/screen-share engine) once the two-account capture spike completes.
