# 01: Settings area «Transkription» with on/off and an existing model file

**What to build:** A new Settings area «Transkription». It holds the on/off switch (default off), the model choice «Schnell» / «Genau» and «Vorhandene Datei wählen…». A picked file is hash-checked against the known model list and used in place. The status (missing / ready / file missing / wrong hash) comes from the folder and is never stored. Settings search finds every field in both InterfaceLanguages. A new `xbabel-transcribe` crate owns the model list, hashes and the status check.

**Blocked by:** None (can start immediately)

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/controller/settings_catalog.rs`, new `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-store/src/config.rs`, new `crates/xbabel-transcribe/`, `crates/xbabel-app/src/main.rs` (net zero lines)

- [x] `HubController` test: the area «Transkription» exists, the switch is off by default and its value survives a restart through the config.
- [x] `HubController` test: picking an existing file with the right hash reports «bereit»; a wrong hash reports «Prüfsumme falsch»; a removed file reports «Datei fehlt» (stand-in hasher).
- [x] `HubController` test: Settings search finds «Transkription», «Modell» and «Vorhandene Datei wählen…» in DE and EN.
- [x] `ui_settings/pages.rs` renders the area and calls the controller methods; `main.rs` opens the file chooser portal for «Vorhandene Datei wählen…» without growing.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Implemented on `ticket/local-call-transcript-01`. New crate `xbabel-transcribe` (model list, SHA-256 of `ggml-small-q5_1.bin` and `ggml-large-v3-turbo-q5_0.bin` from the whisper.cpp Hugging Face repository, `ModelShelf` status with a `FileHasher` trait). Tests in `controller/settings_transcript.rs`. A refused pick («Prüfsumme falsch») is held in memory only, never in the configuration. Hashing a picked file still runs in the shell click handler, not in a background job (about a second for «Genau»); the digest is cached per size and modification time. Without a model choice the Hub shows «Schnell» until ticket 03 adds the GPU default.

