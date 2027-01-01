# Feature Spec: Upstream Meeting Wave

**Status:** ready-for-human

Four adapted takes from upstream library `main` after `UPSTREAM_CURSOR` (`fd078172`). The engine take is on `feat/upstream-meeting-wave`. `UPSTREAM_CURSOR` stays at `fd078172` because this wave is not a contiguous prefix. The next wave finds these SHAs in the [ledger](../../../vendor/teams-engine/UPSTREAM_LEDGER.md).

## Tickets

- [01: Owner live check](issues/01-owner-live-check.md) (`ready-for-human`)

## Taken

- `71c51d18` Facilitator toggle in meeting options
- `c8373531` see everybody together in one scene with together mode
- `124876c5` together mode shows who speaks, and stays beside shared content
- `543e83b8` change your display name for a meeting

## Follow-up Hub surfaces

The **Hub** meeting options have no Facilitator toggle. The **Call** has no together-mode view, no seat plan, and no wide picture. The **Call** has no control to change the name this meeting shows, and the tiles still use the **Participant** name from before that change. Those surfaces stay follow-up.
