# Feature Spec: Upstream Fix Wave

**Status:** ready-for-human

Late fixes from upstream library `main` after `UPSTREAM_CURSOR` (`fd078172`). The engine take is on `feat/upstream-fix-wave`. `UPSTREAM_CURSOR` stays at `fd078172` because this wave is not a contiguous prefix. The next wave finds these SHAs in the [ledger](../../../vendor/teams-engine/UPSTREAM_LEDGER.md).

## Tickets

- [01: Owner live check](issues/01-owner-live-check.md) (`ready-for-human`)

## Taken

- `32ef4764` sign-in reason when Microsoft wants the user
- `65e6b6c9` public MSAL key cookie name
- `1beba88c` calendar mailbox without Exchange Online
- `870f19df` personal-account notification sound
- `9d7c5016` file-filter API, prerequisite for the two search SHAs
- `d3596a2d` find files in the open **Conversation** or **Channel**
- `be73b365` file search stays in that **Conversation** or **Channel**

## Follow-up Hub surfaces

The **Hub** still opens the sign-in window at once. Settings has no keyring notice. Notification sound is a local switch. There is no find in the open **Conversation** or **Channel**. Those surfaces stay follow-up.
