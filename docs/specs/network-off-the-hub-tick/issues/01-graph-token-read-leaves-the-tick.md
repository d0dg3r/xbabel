# 01: The Graph access token read leaves the tick

**What to build:** The Teams **Session** manager reads a running **Session**'s page through one replaceable reader. The 15-second round starts a background Graph access token read per running Teams **Session** and takes finished tokens on a later tick. The **Hub** writes a token to the keyring only when it differs from the last one it wrote for that **Account** in this run. The token refresh moves from the view into the **HubController**.

**Blocked by:** none

**Touches:** `crates/xbabel-teams/src/session.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/ui_stage.rs`, `crates/xbabel-app/src/controller/tests/`

**Status:** done

- [x] **Hub**: the 15-second round with a fake page reader that holds its answer returns without waiting for the reader.
- [x] **Hub**: a token the reader finished is in the keyring after the next tick.
- [x] **Hub**: two rounds that read the same token write the keyring once (`CountingSecretStore`).
- [x] **Hub**: a round whose reader finds no token deletes the keyring entry.
- [x] **Hub**: no token is written to a file (zero-token rule, ADR-0004 / ADR-0018).
- [x] `ui_stage.rs` calls the **HubController** token refresh; the view keeps no token logic.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Tests: `controller/tests/teams_graph_tokens.rs` — `the_graph_token_round_returns_while_the_page_reader_holds`, `a_finished_graph_token_is_in_the_keyring_after_the_next_tick`, `two_rounds_reading_the_same_graph_token_write_the_keyring_once`, `a_round_whose_reader_finds_no_graph_token_deletes_the_keyring_entry`, `the_graph_token_round_writes_the_token_to_no_file` (passed on first run; a temporary token-to-file mutation in the background read turned it red, then reverted), `the_shell_leaves_the_graph_token_to_the_hub` (source check of `ui_stage.rs` and `hub_tick.rs`).
- Seam: `TeamsSessionPageReader` in `xbabel-teams` `session.rs` (`DevToolsPageReader` in production) with `begin_graph_token_read` / `graph_token_read_pending` / `take_graph_token_reads`. The Hub's round is `HubController::refresh_teams_graph_tokens`; every tick runs `take_teams_graph_tokens`. The Settings actions call the Hub refresh too.
- Review fix (H1/H2/H7): the tests drive the one round `poll_teams_sessions` the shell calls, with a **Session** started like `open_hub`. A token equal to the last one written is written again when anyone else wrote or deleted that keyring entry since (`PresenceCachedSecrets::writes_to`): `a_backup_import_that_restores_an_older_graph_token_is_overwritten_by_the_next_round`. A read still running when the **Account** is removed never reaches the keyring (`stop_session` drops it): `a_graph_token_read_that_finishes_after_the_account_is_removed_stays_out_of_the_keyring`.
