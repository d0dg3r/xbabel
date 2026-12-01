# 06: Live `matrix-sdk` `ChatProvider`

**What to build:** Live Matrix **Provider** (Spike E / ADR-0009) that Hub attaches after `add_matrix_account` using keyring token + config MXID/device id. CI uses an injectable sync backend (no live homeserver).

**Blocked by:** 01–05 Hub seams done

**Status:** done

## Seams

1. **Session backend** — sync trait over Spike E ops (`whoami`/ping, list rooms, messages, send, mark-read); fake backend in CI; `matrix-sdk` + `block_on` for production restore.
2. **ChatProvider** — map rooms (`is_direct` / non-public → Direct/Group; skip publicish); undecryptable → Element fallback body; health from ping.
3. **Hub attach** — `add_matrix_account` attaches the live provider (tests may still inject Fake).

## Acceptance

- [x] Live provider maps Spike E room policy onto `ChatProvider` (fake backend in CI).
- [x] Hub `add_matrix_account` attaches the live provider (assert via `has_chat_provider`, not network health).
- [x] Publicish lobbies still dropped; undecryptable rooms stay listed with Element fallback.
