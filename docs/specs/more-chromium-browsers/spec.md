# Feature Spec: More Chromium Browsers

**Status:** done

The **Hub** drives its browser over Chromium's DevTools pipe ([cdp-pipe](../cdp-pipe/spec.md)). Every Chromium-family browser has that pipe, but the **Hub** looked only for Chromium, Google Chrome and Brave. Owner request (2026-12-14): also find Microsoft Edge and Vivaldi.

## Solution

`xbabel-core` `cdp::CHROMIUM_BINARIES` lists, in this order: Chromium, Google Chrome (three paths), Brave, Microsoft Edge (`microsoft-edge-stable`, `microsoft-edge`), Vivaldi (`vivaldi-stable`, `vivaldi`). The first one installed is used for the Teams **Session**s and the **MeetingStage**, as before.

## Tickets

- [01: Look for Edge and Vivaldi](issues/01-edge-and-vivaldi.md) (`done`)

## Testing Decisions

- The list and its order; a machine with only Edge or only Vivaldi finds it; Chromium still wins when several are installed. `first_present_binary` takes the file check as a parameter, so the tests need no browser.

## Out of Scope

- macOS and Windows browser paths, and the DevTools pipe on Windows (audit D5, platform parity).
- Firefox and Safari: they have no Chromium DevTools pipe.
