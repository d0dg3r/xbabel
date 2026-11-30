# Concurrent Multi-Account Contexts and Zero-Disk Teams Auth

All configured `Account`s run concurrently in isolated runtime sessions without restarting the app on tenant switch, grouped under `Work`, `Personal`, and `All` `Context`s with per-context quiet hours. Microsoft Teams (Org and Personal) reuses the browser/WebView session pattern from `rusty-teams` (no admin consent, no tokens written to disk), while OAuth/CalDAV/SIP/Slack/Matrix credentials use the native OS keyring.

## Considered Options

- **Restart-on-tenant-switch (as in `rusty-teams`)**: rejected because users need Work and Personal Teams plus calendars active side by side.
- **Direct OAuth app registration for Teams**: rejected because corporate tenants routinely block unapproved third-party apps.

## Consequences

Spike B (`spikes/teams-dual-session`) must verify running isolated browser/WebView profiles for a work tenant and a personal Microsoft (`teams.live.com`) account simultaneously.
