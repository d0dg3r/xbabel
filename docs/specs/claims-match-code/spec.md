# Feature Spec: Claims Match the Code

**Status:** done

Wave 4 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md): C1, C5, C6, C7, C8, C10 and the README.

## Problem Statement

README, FEATURES.md and the **Hub** promise things the code does not do:

- **SIP** is listed as a working softphone with `rvoip-sip`. The **Hub** wires a fake registrar and a fake **Call** that jumps to «connected» without a network (C1). The owner decided (2026-12-14): SIP is a preview without audio until a real SIP stack is wired.
- **Start at login** in **Settings** only stores a flag. Nothing tells the desktop to start the **Hub** (C5).
- Ten places in the Hub controller build the German «Kein Chat-Provider für dieses Konto» in any **InterfaceLanguage**, and `ProviderError::unsupported` writes German into every **Provider** error (C6).
- A Teams Personal **Call** that is not ready yet still says «erst in Welle 2 verfügbar (teams.live.com noch nicht erfasst)» (C7).
- Declining an Outlook **Invitation** fails with «not implemented», although Graph has the call and the **Hub** already uses it for RSVP (C8).
- `TeamsCdpEndpoint` drives a Teams page over a DevTools port. Since [cdp-pipe](../cdp-pipe/spec.md) there is no such port, and nothing builds it (C10).
- README «Planned» lists the sync interval and the time zone, which exist, and autostart.

## Solution

- SIP says what it is: FEATURES.md and README call it a preview without network and audio, and the **Hub** shows that line on the Call card while a SIP **Account** is set up.
- Switching start at login on writes `~/.config/autostart/xbabel.desktop` (or under `$XDG_CONFIG_HOME`); switching it off removes it.
- The missing chat **Provider** text comes from the catalog in the **InterfaceLanguage**. `ProviderError::unsupported` writes a neutral `unsupported: <operation>`, and the catalog shows it in German or English. A guardrail freezes the German `ProviderError::new("…")` literals that are left in the Hub controller.
- The Personal gate says the Teams Personal **Session** is not ready yet.
- An Outlook **Invitation** is declined over Graph `decline`, like the RSVP.
- `TeamsCdpEndpoint` is deleted.
- README and FEATURES.md match.

## Tickets

- [01: SIP is a preview](issues/01-sip-preview.md) (`done`)
- [02: Start at login writes the desktop autostart entry](issues/02-start-at-login.md) (`done`)
- [03: Error copy follows the InterfaceLanguage](issues/03-error-copy.md) (`done`)
- [04: The Personal gate says the Session is not ready](issues/04-personal-gate-text.md) (`done`)
- [05: Declining an Outlook Invitation](issues/05-outlook-decline.md) (`done`)
- [06: No Teams page bridge over a port](issues/06-no-page-bridge.md) (`done`)
- [07: README and FEATURES.md match the code](issues/07-readme.md) (`done`)

## User Stories

1. As a **Hub** user, I want to know that SIP does not reach a real phone yet, before I rely on it.
2. As a **Hub** user, I want «Start at login» to start the **Hub** at login.
3. As a **Hub** user with English as **InterfaceLanguage**, I want error lines in English.
4. As a **Hub** user, I want to decline an Outlook **Invitation** from the **Hub**.

## Implementation Decisions

- **SIP preview**: `HubController::sip_preview_note` returns the line while one or more SIP endpoints are configured; the Call card draws it. The fakes stay wired; the line names them honestly.
- **Autostart**: `xbabel-core` `platform::autostart_entry(exec)` writes the desktop entry text; `write_autostart_entry(dir, exec)` and `remove_autostart_entry(dir)` touch the file. The **Hub** holds an optional autostart folder that `main.rs` sets from `$XDG_CONFIG_HOME` or `~/.config`; without it (tests) only the flag is stored. The entry runs the current executable.
- **Error copy**: the ten literals call `settings_chat_provider_missing`. `ProviderError::unsupported` keeps `ProviderErrorKind::Unsupported` and writes `unsupported: <operation>`; `catalog_shown_message` maps it to «nicht unterstützt: …» / «not supported: …». Guardrail «German Provider text in the Hub controller», with today's lines frozen in `scripts/guard-allowlists/german-provider-errors.txt`.
- **Outlook decline**: `decline_on_source` for `OutlookTeams` calls `rsvp_outlook_event(…, Declined)` with the runtime Graph token and returns `None` (Graph keeps the event and its answer).

## Testing Decisions

- SIP: the note in German and English with a SIP endpoint, none without one; the Call card reads it.
- Autostart: on writes the entry into a temp folder, off removes it, the entry holds `Exec=` with the given path.
- Error copy: English **InterfaceLanguage** shows «No chat provider for this account»; `unsupported` is neutral and shown in both languages.
- Personal gate: the new text in both languages.
- Outlook decline: a local Graph stand-in receives `POST …/events/<id>/decline`.

## Out of Scope

- Wiring `rvoip-sip` into `xbabel-sip` (a later `sip-live-registrar` spec).
- Every other German literal in the Hub controller and `people.rs`: frozen by the guardrail, moved over time.
- Personal read receipts (C7, second half): the engine has them as researched, but they need a live check.
- `GraphContactsProvider`, `set_call_share_sound`, `sip_call_devices` and the person-sheet entries from a **Call** (C10): they belong to Microsoft address books, share sound and SIP, which come with their own specs.
