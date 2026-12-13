# 03: Cache fallback, one Hub per data directory, busy timeout

**What to build:** When `hub.sqlite` cannot be opened or read at boot, the **Hub** starts on an empty in-memory cache with a **StartNotice** and leaves the file untouched (audit A2). Every file connection waits up to five seconds for another writer, and a second interactive **Hub** on the same data directory exits with a message (audit A4). See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/process_cmd.rs`, `crates/xbabel-app/src/controller/start_notice.rs`

**Status:** done

- [x] `xbabel-store` `SqliteHubStore::open`: while a second connection holds a write transaction on the same file and releases it after 300 ms, a write through the store succeeds instead of failing with «database is locked».
- [x] `xbabel-store` `HubInstanceLock`: the lock on a data directory is refused while another holder keeps it, and granted again once that holder is dropped.
- [x] `xbabel-app` start: a second interactive start on a locked data directory returns an error before the cache is opened, and records an error **DiagnosticEvent** with code `already-running`.
- [x] `HubController` boot path the shell calls: with a cache file that cannot be opened (a directory in its place), boot succeeds on an in-memory store, holds a cache **StartNotice**, and the path on disk is unchanged.

## Comments

- 2026-12-13: Done. The busy-timeout part of audit A4 was already true: rusqlite opens every connection with a 5000 ms busy timeout, so `crates/xbabel-store/tests/sqlite_busy.rs` was green on arrival and stays as a guard. `HubInstanceLock` (`crates/xbabel-store/src/instance_lock.rs`, `File::try_lock` on `<data dir>/hub.lock`) is taken by `process_cmd::start_process_with` for `ProcessCommand::Hub` before the providers start; a refused lock records `code=already-running` and `start_hub_process` prints the reason and exits with status 1 (`--check`/`--mcp` take no lock). Test `a_second_hub_start_on_a_locked_data_directory_fails_before_providers_start` went RED (the providers started) then GREEN. Cache fallback: `boot_from_disk` boots on an in-memory store when `SqliteHubStore::open` or the boot reads fail, records `code=cache-fallback` and a cache **StartNotice**; the file is left as it was (`a_cache_that_cannot_be_opened_boots_on_memory_with_a_start_notice`).
