# 03: Model download and model folder

**What to build:** «Herunterladen», «Abbrechen» and «Löschen» per model, with progress. Before a download the Hub checks that the folder is writable and has room. The download writes a `.part` file off the Hub tick, checks the hash, then renames; cancel deletes the `.part`. The model folder is chosen through the XDG file chooser portal (default: user data dir, subfolder `models`); changing it offers to move existing models. The default model is «Genau» with a GPU, «Schnell» without.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-transcribe/`, `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/main.rs` (net zero lines)

- [ ] `HubController` test with a stand-in downloader: download → «lädt» with progress → hash ok → «bereit»; a bad hash leaves no model file.
- [ ] `HubController` test: cancel removes the `.part` file; no room or no write access refuses the download with a message.
- [ ] `HubController` test: a new folder is stored, and «Modelle mitnehmen» moves ready models.
- [ ] `HubController` test: the default model follows the stand-in GPU probe.
- [ ] `ui_settings/pages.rs` shows the buttons and progress, calling the controller; `main.rs` drives the download without growing.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
