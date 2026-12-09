# 04: Guardrails runs do not share temp files

**What to build:** `scripts/check-agent-guardrails.sh` writes fixed files `/tmp/xbabel-guard-*.txt`. Each run creates its own directory with `mktemp -d`, writes there, and removes it on exit (also on failure).

**Blocked by:** none

**Touches:** `scripts/check-agent-guardrails.sh`

**Status:** ready-for-agent

- [ ] The script contains no fixed `/tmp/xbabel-guard-` path.
- [ ] Two runs started at the same time from two worktrees both end green; the commands and output are quoted under `## Comments`.
- [ ] A run that finds a violation still prints the offending lines and fails.
- [ ] The temp directory is gone after a green and after a red run.
