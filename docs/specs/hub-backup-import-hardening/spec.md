# Feature Spec: HubBackup Import Hardening

**Status:** ready-for-agent

Wave 3 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md), finding B5.

## Problem Statement

A **HubBackup** is a sealed file a user may get from somewhere else. Importing one trusts it fully:

- Its plugin **Account**s come in enabled, so the **Hub** starts whatever `command` the file names.
- Every `key` in its secrets list is written to the OS keyring, not only the keys of its **Account**s.
- The passphrase is stretched with Argon2 at its minimum (19 MiB, two passes), and any passphrase of one character is accepted.

## Solution

An import brings in no running code and no foreign keys. Imported plugin **Account**s arrive switched off, unless the same command and arguments already run on this **Hub**. Only the secrets that belong to the imported **Account**s reach the keyring. New **HubBackup**s take Argon2 at 64 MiB and three passes, and need a passphrase of at least 12 characters. Older files still open.

## Tickets

- [01: An import brings no running code and no foreign keys](issues/01-import-trusts-nothing.md) (`ready-for-agent`)
- [02: Stronger sealing for new HubBackups](issues/02-stronger-sealing.md) (`ready-for-agent`)

## User Stories

1. As a **Hub** user importing a **HubBackup** I got from someone, I want no program from it to start before I switch it on.
2. As a **Hub** user, I want an import to write only the secrets of the **Account**s it brings.
3. As a **Hub** user, I want a **HubBackup** to be hard to open without the passphrase.
4. As a **Hub** user, I want my existing **HubBackup**s to still open.

## Implementation Decisions

- **Plugins** (`HubController::confirm_hub_backup_import`): each imported `PluginAccountConfig` is set to `enabled = false`, unless the running config has a plugin **Account** with the same `command` and `args` that is enabled. The user turns it on in **Settings**, where the command is shown.
- **Secrets**: after the imported config is in place, `account_secret_keys()` of that config is the allowlist. A secret whose key is not on it is dropped.
- **Sealing**: new files start with `XBHB2` and use Argon2id at 64 MiB, three passes, one lane. `XBHB1` files open with the old parameters. `create_hub_backup` refuses a passphrase under 12 characters (counted as Unicode scalars) with catalog copy.

## Testing Decisions

- Import tests with an in-memory keyring: a disabled plugin, a kept enabled plugin with the same command, a foreign key that stays out.
- Seal tests: a new file starts with `XBHB2`; an `XBHB1` file sealed with the old parameters still opens; a short passphrase is refused.

## Out of Scope

- Leaving the Teams Graph token out of the **HubBackup**: it lives about an hour, is sealed with the rest, and the **Hub** reads a fresh one from the page after an import (ADR-0015). Taking it out would gain little.
- A confirmation dialog listing plugin commands: switching them off on import covers the risk without new UI.
- The other wave 3 findings.
