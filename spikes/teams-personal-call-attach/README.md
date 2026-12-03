# Spike — Personal CallEngine attach probe

**PROTOTYPE. Throwaway. Not product code.** Does not place a call and does not change the Hub.

## Question

Can a signed-in `teams.live.com` page obtain TURN without work IC3, given `CallEngine` still posts the hard-coded Org `epconv` URL with the IC3 scope?

## Run

Chromium must already be on `teams.live.com` with a debug port.

```bash
python3 spikes/teams-personal-call-attach/probe.py 9334
```

The script prints HTTP status and JSON key names only. It does not print usernames, passwords, or tokens.

## Verdict

2026-12-03, port 9334. `CallEngine::start` was not called.

A bare page `fetch` of either trap URL returned 401. The same GET with an in-page SkypeToken from `teams.live.com/api/auth/v2.0/authz/consumer` returned 200 for both:

- `https://edge.skype.com/trap/tokens`
- `https://teams.microsoft.com/trap/tokens`

Both answers have `tokens` and `expires`. The first token has `realm`, `username`, and `password`. Values were not printed. Work IC3 is not required for the TURN grant when the SkypeToken stays in the page.

That does not make Org `epconv` a drop-in. Captured Personal call setup used `api.flightproxy.skype.com` `conv` and `cc/v1`, while `CallEngine` posts `EPCONV_URL` through `ic3_scope()`. Product `PersonalCookieTransport` also refuses any URL outside `teams.live.com`, so it cannot fetch trap tokens until that limit changes.

Hub Wave-2 gate stays. Next product step is `/to-spec`: SkypeToken page-fetch for TURN, Skype flightproxy conv/cc for signalling, then one audio 1:1.
