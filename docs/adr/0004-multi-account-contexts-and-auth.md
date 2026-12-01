# Concurrent Multi-Account Contexts and Zero-Disk Teams Auth

All configured `Account`s run concurrently in isolated runtime sessions without restarting the app on tenant switch, grouped under `Work`, `Personal`, and `All` `Context`s with per-context quiet hours. Multiple **Account**s of the **same** provider kind are First-Class (e.g. several SIP extensions, several CalDAV/IMAP sources), not only the Teams Org + Personal pair. Microsoft Teams (Org and Personal) reuses the browser/WebView session pattern from `rusty-teams` (no admin consent, no tokens written to disk), while OAuth/CalDAV/SIP/Slack/Matrix credentials use the native OS keyring.

## Considered Options

- **Restart-on-tenant-switch (as in `rusty-teams`)**: rejected because users need Work and Personal Teams plus calendars active side by side.
- **Direct OAuth app registration for Teams**: rejected because corporate tenants routinely block unapproved third-party apps.

## Consequences

Spike B (`spikes/teams-dual-session`) must verify running isolated browser/WebView profiles for a work tenant and a personal Microsoft (`teams.live.com`) account simultaneously.

## Validation

Validated via Spike B (archived on branch `spike/teams-dual-session`, commit `ade17a8`):

- **Concurrent isolation:** Teams Org (`https://teams.cloud.microsoft/`) and Teams Personal (`https://teams.live.com/v2/`) run concurrently in separate Chromium `--user-data-dir` profiles on independent ephemeral CDP ports with zero cross-account leakage.
- **Uniform Teams v2 + MSAL architecture:** Both Org and Personal run the Teams v2 `react-web-client` with MSAL `localStorage` token caches and the `msal.cache.encryption` session cookie, confirming that the in-page token execution and MSAL encryption-cookie persistence pattern applies uniformly to both account kinds.
- **Implementation guardrails:** (1) Chromium's CDP `/json/list` keeps HTTP/1.1 keep-alive open despite `Connection: close`, so CDP HTTP clients must read strictly by `Content-Length`; (2) session readiness checks must wait for MSAL hydration (`msal` keys + `msal.cache.encryption` cookie), not just initial URL navigation.
