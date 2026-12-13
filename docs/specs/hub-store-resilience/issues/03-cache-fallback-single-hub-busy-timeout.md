# 03: Cache fallback, one Hub per data directory, busy timeout

**What to build:** When `hub.sqlite` cannot be opened or read at boot, the **Hub** starts on an empty in-memory cache with a **StartNotice** and leaves the file untouched (audit A2). Every file connection waits up to five seconds for another writer, and a second interactive **Hub** on the same data directory exits with a message (audit A4). See [spec](../spec.md).

**Blocked by:** 02

**Touches:** `crates/xbabel-store/src/sqlite.rs`, `crates/xbabel-app/src/main.rs`, `crates/xbabel-app/src/process_cmd.rs`, `crates/xbabel-app/src/controller/start_notice.rs`

**Status:** ready-for-agent

- [ ] `xbabel-store` `SqliteHubStore::open`: while a second connection holds a write transaction on the same file and releases it after 300 ms, a write through the store succeeds instead of failing with «database is locked».
- [ ] `xbabel-store` `HubInstanceLock`: the lock on a data directory is refused while another holder keeps it, and granted again once that holder is dropped.
- [ ] `xbabel-app` start: a second interactive start on a locked data directory returns an error before the cache is opened, and records an error **DiagnosticEvent** with code `already-running`.
- [ ] `HubController` boot path the shell calls: with a cache file that cannot be opened (a directory in its place), boot succeeds on an in-memory store, holds a cache **StartNotice**, and the path on disk is unchanged.
