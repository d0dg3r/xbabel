# Teams Engine upstream ledger

Every upstream library commit after the snapshot base that the sync spec
[`teams-engine-upstream-calls`](../../docs/specs/teams-engine-upstream-calls/spec.md) names, with
what happened to it in this tree. A ticket edits only its own rows.

States: `pending` (not yet attempted), `taken` (applied as upstream wrote it), `adapted` (applied
with changes, named in the note), `skipped` (not applied, reason in the note), `base` (the snapshot).
Cherry-picked commits carry an `Upstream: <sha>` trailer.

| SHA | Subject | Ticket | State | Note |
|-----|---------|--------|-------|------|
| `cbff89cc` | fix(webview): take the waker and sleep timer window from the configured apps | — | base | Snapshot base (`IMPORT_SHA`); everything after it is listed below. |
| `112dac3a` | fix(calls): a call asks for a new sign-in instead of blaming the connection (#1160) | 05 | pending |  |
| `f337c39a` | fix(cards): a bot's card can no longer receive your Teams token | 01 | taken | Applied clean on top of `cc4b3e57` and `6b4678a0`; its session, request, cards and Copilot tests were red against our tree first. |
| `cc4b3e57` | fix(session): refuse an anonymous request that carries a body token (#853) | 01 | taken | Applied clean; its session test was red against our tree first. |
| `6b4678a0` | fix(cards): buttons work on cards from a bot installed for you (#932) | 01 | taken | Engine part (`CardActions::user_apps`) applied clean. Upstream also wires it into its app crate, which is not vendored; no **Hub** caller reads card apps yet, so the button effect waits for a follow-up. |
| `bf46995f` | fix(session): ask to sign in again when Teams can no longer renew the session (#355) | 02 | adapted | `fetch.js` merged by hand: our refresh tokens past their cached expiry are still offered (`refresh_past_expiry` test), so the upstream condition on every refresh token being expired is dropped. When Teams web records LoginError and no refresh token renews, the page answers `interaction_required: Teams web asks to sign in again`; a follow-up local commit puts that check after the refresh loop so Microsoft's own refusal (AADSTS700084) keeps its reason, and the **Hub** opens the sign-in window for it. Red test first: `tests/fetch_js.rs` (fetch.js in node). |
| `63e8b10c` | fix(session): treat Teams web's InteractionRequired as a sign-in request (#655) | 02 | adapted | Applied by hand onto the adapted sign-in check of `bf46995f`; InteractionRequired in Teams web's auth state counts too. Red test first in `tests/fetch_js.rs`. |
| `97e1a70c` | fix(sign-in): the app recovers from a failed sign-in window and reconnects at once after sign-in (#369) | 02 | taken | Engine part applied clean (`login_page_wait`, `end_token_cooldowns`); its three `mock_browser` tests were red first. Upstream calls `end_token_cooldowns` from its app crate after sign-in; our Teams **Provider** builds a new **Session** when the **Session** starts again, so no caller is needed. |
| `e736ee6c` | perf(session): one held token lookup per scope, also for live updates (#661) | 02 | taken | Applied clean: `Session::access_token` with one held lookup per scope, also used by the native Trouter. Its session tests were red first (no `access_token`). |
| `2a2d1765` | fix(session): recover expired sessions without stalling on reconnecting (#832) | 02 | adapted | Engine part only: `Error::teams_session_expired` (red test first) and the native Trouter stopping on a refused token, merged by hand into our loop whose `Lost` has no reason. `fetch.js` never says "all refresh tokens expired" because it still offers refresh tokens past their cached expiry; it only gains the keep-in-step note. The renewal wait (`renewal_wait.rs`) lives in upstream's app state, which is not vendored. A Trouter stopped this way comes back when the **Hub** starts the **Session** again. |
| `117bd5e9` | fix(sign-in): retry without OS single sign-on before switching to personal (#374) | 02 | taken | Only the vendored part: `os_sso: true` in the Windows-only `engine_probe` example. The OS single sign-on retry itself lives in upstream's app and WebView2 host crates, not vendored; our Chromium pipe **Session** has no OS single sign-on, so there is nothing to retry before the personal **Account** switch. |
| `4f3fab77` | fix(sign-in): open the sign-in window for the Microsoft passkey step (#949) | 02 | taken | Applied clean; the passkey bridge test was red first. |
| `ab41b13a` | fix(sign-in): a personal Windows account no longer blocks a work sign-in (#1057) | 02 | taken | Engine part applied clean (`Transport::os_sso_took_personal_account`, terms page detection); its tests were red first. Our CDP pipe transport keeps the default `false`: Chromium on our side has no OS single sign-on. The WebView2 host and app parts are not vendored. |
| `6a1d0f7f` | fix(presence): presence works in tenants that use the regional presence proxy (#466) | 02 | adapted | `presence.rs` merged by hand: our `status()` still passes a full MRI through. `endpoint_from_answer` tests red first. Only `PresenceService::new` / `PresenceLookup` discover the regional endpoint; our Teams Org **Provider** builds `PresenceService::with_transport` and its own pubsub URL, so it still calls the default presence host. Switching it to the discovered endpoint is follow-up **Provider** work. The email guardrail allowlists the userinfo URL in the endpoint test. |
| `5520c23e` | fix(presence): register the presence endpoint as Web like every other request | 02 | taken | Applied clean; its changed endpoint test was red first. |
| `8966371f` | fix(calls): turning noise suppression off keeps mic gain and echo cancellation on (#232) | 03 | adapted | `noise_stage.rs` and `software_audio.rs` merged by hand: our **Transcript** tap after the mic chain and the always-on capture hook stay; our tap tests build a pass-through `ApmConfig` by hand. Teams Org and Jitsi **Provider**s map Hub Auto/Low to noise suppression on and Off to off with gain and echo cancellation kept; Hub «Low» now acts like «Auto» (no WebRTC-only level upstream). |
| `31df024b` | fix(calling): reuse an idle presentation line in direct calls (#273) | 04 | pending |  |
| `eef567d7` | fix(calling): share your screen in direct calls from Teams desktop without stopping their camera (#456) | 04 | pending |  |
| `50d734f4` | fix(calling): sharing again after Teams refused a share works in direct calls (#458) | 04 | pending |  |
| `8435748a` | fix(calling): keep one screen share and retry its settings in direct calls (#469) | 04 | pending |  |
| `aac08478` | fix(calling): resume the other person's video after holding a direct call (#470) | 04 | pending |  |
| `06c766d3` | fix(calling): stop requesting video when the other person stops sending on resume (#479) | 04 | pending |  |
| `60906b50` | fix(calling): incoming group calls show the shared screen and cameras (#481) | 04 | pending |  |
| `650c0754` | fix(calling): restore incoming video when hold overlaps a remote offer (#507) | 04 | pending |  |
| `ee2d6e88` | fix(calling): stop a meeting screen share that cannot resume sending (#511) | 04 | pending |  |
| `651cdfaf` | fix(calls): a held call drops a pending screen frame when the sharer changes (#610) | 04 | pending |  |
| `08473cd8` | fix(calls): adding someone while you share no longer ends the call (#783) | 04 | pending |  |
| `f119fa30` | fix(calling): recover an established call after ICE failure (#222) | 05 | pending |  |
| `4f3d4027` | fix(calling): pick the fastest Teams media relay automatically instead of hardcoding Europe (#316) | 05 | pending |  |
| `73a80c66` | fix(calls): ask the encoder for key frames instead of a resolution nudge (#505) | 05 | pending |  |
| `c8cc7489` | fix(calls): joining a meeting no longer stays on Joining when the callback socket died (#364) | 05 | pending |  |
| `ea9deb0b` | fix(calls): the call connection's drops and reconnects show in the diagnostics log (#453) | 05 | pending |  |
| `0615e92f` | fix(calls): hanging up closes the call window at once (#551) | 05 | pending |  |
| `c5f12565` | perf(calls): connect call audio without waiting for the microphone (#681) | 06 | pending |  |
| `77edd2ec` | fix(calls): the microphone opens earlier when you join a meeting unmuted (#796) | 06 | pending |  |
| `1aa5c65f` | fix(calls): a call recovers when the network changes under it, as on a VPN switch (#902) | 06 | pending |  |
| `685af822` | fix(calling): let outgoing camera bitrate recover after a network hiccup (#915) | 06 | pending |  |
| `b5bfca1b` | fix(calls): refresh meeting participants and restore media after a network change (#975) | 06 | pending |  |
| `692e081a` | fix(calling): a channel meeting joins the chat message it is anchored to (#463) | 07 | pending |  |
| `7c4278df` | fix(calls): presenters are asked to admit people waiting in the lobby (#455) | 07 | pending |  |
| `fd828a3c` | fix(calls): a refused "Admit all" says so once, not "admit failed" per guest (#457) | 07 | pending |  |
| `00a05690` | fix(calls): the recording consent prompt shows when you join a meeting that already requires it (#650) | 07 | pending |  |
| `f402c369` | fix(calls): Teams accepts our audio RED, and Opus sends FEC against packet loss (#867) | 06 | pending |  |
| `c729e88a` | feat(calls): call report shows the audio codec, bitrate, loss and dropouts (#907) | 07 | pending |  |
| `86407aa5` | fix(calls): incoming voices keep their pitch on macOS when a Bluetooth headset switches profile (#747) | 06 | pending |  |
| `b7ad265c` | fix(calls): a background picture saved with the wrong extension is applied (#279) | 08 | taken | Applied clean; its background test was red against our tree first. |
| `ed399f37` | fix(calling): open BGRA cameras such as OBS on macOS and stop hung or silent cameras (#205) | 08 | taken | Applied clean; its camera tests were red (compile) first. The macOS BGRA part is taken but not built here. `CameraDevice` keeps `key` and `name`, so the Teams **Provider**'s camera list is unchanged. |
| `26849a7e` | fix(calling): macOS cameras run at the picked frame rate (#328) | 08 | taken (not built here) | macOS-only behaviour; applied clean. Its platform-neutral format-pick tests were red (compile) first and pass here; the autorelease tests are macOS-only. |
| `136d7b46` | fix(calls): on Linux the camera menu shows only usable cameras with whole names (#373) | 08 | taken | Applied clean; its Linux camera node tests were red (compile) first. |
| `5605189c` | fix(calling): cameras on Windows open on the first try instead of after about 10 seconds (#671) | 08 | adapted | Windows Media Foundation part taken (not built here). `vendor/webrtc-sys/PATCH.md` merged by hand: the row of `9cbca026` (ticket 09) is not in this tree yet. Its camera stats tests were red (compile) first. |
| `5bd7df1e` | fix(calls): the yellow capture border on Windows no longer flashes during a call (#451) | 08 | taken (not built here) | Windows-only behaviour (`ListShareSources` without capture); applied clean, no upstream test. |
| `5aa00f8f` | fix(calls): background mask stops flickering where the picture holds still (#517) | 08 | taken | Applied clean; its still-picture mask tests were red (compile) first. |
| `34be020b` | fix(calls): keep camera backgrounds covered at startup and reduce halos (#713) | 08 | adapted | `control.rs` and `call/setup.rs` were written on top of `c5f12565` (ticket 06): here `take_background` drains waiting commands into the deferred queue (no `seen` queue, no `silence_waits`), and its third test drops the two `silence_waits` asserts. Ticket 06 must merge `take_background` with `seen` when it takes `c5f12565`. Its effects tests were red (compile) first. |
| `67e76e12` | perf(calling): camera backgrounds are composed on the GPU on Linux (#371) | 08 | taken | Applied clean; adds `wgpu` 29.0.4 and `pollster` 0.2, the same versions GPUI already pulls in (one `wgpu` in the lockfile). Its GPU-vs-CPU tests were red (compile) first and pass on a real GPU with `CALLING_GPU_REQUIRED=1`. |
| `69e6530f` | feat(calling): accelerate camera background segmentation on Linux GPU and NPU (#903) | 08 | adapted | OpenVINO device override renamed to `XBABEL_OPENVINO_DEVICE` (ADR-0021). `Cargo.toml` edited by hand: upstream context has the `log` dependency of `d61e5885` (ticket 09). Its OpenVINO target test was red (compile) first. |
| `1a7715eb` | fix(calling): camera video is encoded on the GPU through VA-API (#372) | 09 | adapted | Encoder part applied clean (software fallback factory for the simulcast adapter); `PATCH.md` row merged by hand because our table already has the later Media Foundation rows. C++ only, no upstream test; covered by the `video_loopback` tests of `c8d45759`. |
| `9cbca026` | fix(calling): VA-API hardware video encoding handles padded frames and fallback surface uploads (#702) | 09 | adapted | Encoder part applied clean; `PATCH.md` row merged by hand (row order). C++ only, no upstream test. Closes the row ticket 08 left out. |
| `c8d45759` | feat(calling): decode incoming call video on the GPU through VA-API on Linux (#692) | 09 | adapted | Decoder applied clean; `PATCH.md` row merged by hand. The decoder sources build only when pkg-config finds libva (x86_64), like the encoder; without libva the build warns and stays software. Its `video_loopback` tests pass against our tree before and after (they guard the pipeline): with VA-API here AV1 and VP9 decode on `VAAPI … Decoder`; with libva hidden from pkg-config, or `LIBVA_DRIVER_NAME` pointing at no driver, they decode on dav1d, libvpx and FFmpeg. |
| `1433dfaf` | perf(calling): convert incoming I420 and NV12 frames to BGRA without extra copies (#732) | 09 | taken | Applied clean; its `video_frame` NV12/I420 tests were red (compile) first. `VideoPicture` stays BGRA, so the **Hub** tiles and the Teams **Provider** are unchanged. |
| `c6378470` | fix(calling): isolate Linux VA-API DRM probe so broken drivers fall back to software (#894) | 09 | adapted | `crates/calling/src/lib.rs` merged by hand (module list). Its probe tests were red (compile) first. Upstream wires the probe in its app crate (`--probe-vaapi-drm` child entry and `install_subprocess_probe` in `main`), not vendored: our app does not install the hook yet, so webrtc-sys probes in process as before. Wiring it into `xbabel-app` `main` is follow-up **Hub** work. |
| `d61e5885` | fix(calling): avoid blocking Tokio workers during VA-API probing and log failure reasons (#909) | 09 | adapted | `crates/calling/Cargo.toml` merged by hand: `log` 0.4 after `libc` (already in the lockfile, `Cargo.lock` gains only the edge). Its probe outcome tests were red (compile) first. `call::setup` uses `shared_factory_async`; our Jitsi **Provider** still calls `shared_factory()` inside async `media::answer`. |
| `59c06672` | fix(calls): the screen no longer dims or locks during a call on GNOME (#293) | 08 | taken | Applied clean; adds `zbus` 5 (already in the lockfile through other crates, one copy). No upstream test; the GNOME inhibitor is Linux-only. |
| `066eb328` | feat(calls): measure call voice quality against Teams web, headless (#839) | — | skipped | out of scope, own spec |
| `fb790414` | refactor(workspace): remove unused helpers and constants (#577) | — | skipped | out of scope, own spec |
| `dc8333b3` | chore(build): build without compiler warnings (#795) | — | skipped | out of scope, own spec |
| `fbb5c721` | build: cargo test skips the empty doctest pass (#1154) | — | skipped | out of scope, own spec |
