# 04: Guardrails runs do not share temp files

**What to build:** `scripts/check-agent-guardrails.sh` writes fixed files `/tmp/xbabel-guard-*.txt`. Each run creates its own directory with `mktemp -d`, writes there, and removes it on exit (also on failure).

**Blocked by:** none

**Touches:** `scripts/check-agent-guardrails.sh`

**Status:** done

- [x] The script contains no fixed `/tmp/xbabel-guard-` path.
- [x] Two runs started at the same time from two worktrees both end green; the commands and output are quoted under `## Comments`.
- [x] A run that finds a violation still prints the offending lines and fails.
- [x] The temp directory is gone after a green and after a red run.

## Comments

- 2026-12-09: The script now creates `GUARD_TMP="$(mktemp -d "${TMPDIR:-/tmp}/xbabel-guard.XXXXXX")"` with `trap 'rm -rf "$GUARD_TMP"' EXIT` and writes every list there; `grep -c '/tmp/xbabel-guard-' scripts/check-agent-guardrails.sh` prints `0`. Evidence, with a throwaway worktree `review-follow-ups-04b` of the same commit (removed afterwards):
  - Before the fix, the collision shows on the first try:
    ```
    for i in $(seq 1 20); do $A/scripts/check-agent-guardrails.sh >a.log 2>&1 & pa=$!; $B/scripts/check-agent-guardrails.sh >b.log 2>&1 & pb=$!; wait $pa; ra=$?; wait $pb; rb=$?; echo "try $i: A=$ra B=$rb"; [ $ra -ne 0 ] || [ $rb -ne 0 ] && break; done
    try 1: A=1 B=0
    a.log: New wall-clock read in crates/xbabel-app/src/controller (take the time from the data, or pass now in as a parameter):
    a.log: Ceiling row has no source file: crates/xbabel-app/src/controller/call_cockpit.rs
    a.log: Ceiling row has no source file: crates/xbabel-app/src/main.rs
    ...
    ```
  - After the fix (same loop, the fixed script in both worktrees, `TMPDIR` set to an empty directory per worktree): `try 1: A=0 B=0` … `try 20: A=0 B=0`; afterwards `ls -A $TMPDIR | grep -c xbabel-guard` prints `0` for both.
  - Planted violation (throwaway line `fn planted(thread_id: u8) {}` in `crates/xbabel-core/src/browser.rs` of the throwaway worktree, reverted):
    ```
    Banned thread_id in xbabel-core/src (use conversation_or_channel_id / ConversationId):
    crates/xbabel-core/src/browser.rs:144:fn planted(thread_id: u8) {}
    [guardrails] FAIL
    fixed exit=1
    leftover: 0
    orig exit=1
    IDENTICAL-OUTPUT
    ```
    The old script on the same tree prints byte-identical output (`diff old.log new.log`), so behaviour and output are unchanged; the temp directory is gone after the red run too.
