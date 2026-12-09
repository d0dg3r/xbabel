# 03: Model download and model folder

**What to build:** «Herunterladen», «Abbrechen» and «Löschen» per model, with progress. Before a download the Hub checks that the folder is writable and has room. The download writes a `.part` file off the Hub tick, checks the hash, then renames; cancel deletes the `.part`. The model folder is chosen through the XDG file chooser portal (default: user data dir, subfolder `models`); changing it offers to move existing models. The default model is «Genau» with a GPU, «Schnell» without.

**Blocked by:** 01

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-transcribe/`, `crates/xbabel-store/src/config.rs`, `crates/xbabel-app/src/main.rs` (net zero lines)

- [x] `HubController` test with a stand-in downloader: download → «lädt» with progress → hash ok → «bereit»; a bad hash leaves no model file.
- [x] `HubController` test: cancel removes the `.part` file; no room or no write access refuses the download with a message.
- [x] `HubController` test: a new folder is stored, and «Modelle mitnehmen» moves ready models.
- [x] `HubController` test: the default model follows the stand-in GPU probe.
- [x] `ui_settings/pages.rs` shows the buttons and progress, calling the controller; `main.rs` drives the download without growing.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Implemented on `ticket/local-call-transcript-03`. `xbabel-transcribe` gains `ModelComputer` (GPU, free space via `statvfs`, writable folder; `LocalComputer` reports a GPU only in a `cuda` build) and `download.rs` (`ModelDownloader`, `HttpModelDownloader` with blocking `reqwest`, `fetch_model`: `.part` file, hash, rename; cancel, failure and a wrong hash delete the `.part`). `ModelShelf` now hashes in the background and reports «wird geprüft» until the digest is known; tests use `ModelShelf::inline`.
- Hub seam: `controller/settings_transcript/model_files.rs` (`TranscriptModels`), tests in `model_files/tests.rs` with a stand-in computer, downloader and hasher. Ticket 01 follow-ups closed here: a pick is hashed off the Hub tick and stored on a later tick; the default model follows the GPU; a model file in the model folder counts without a pick.
- «Löschen» deletes a downloaded file and forgets a picked one; a file picked from elsewhere stays on disk. «Modelle mitnehmen» moves ready models (rename, or copy and delete across disks) off the tick. `hub_tick.rs` polls `poll_transcript_models`; `main.rs` keeps 2269 lines (the file chooser function now takes a `TranscriptPick`). Settings search gains «Modellordner» / "Model folder".
