# 05: Settings OAuth / token paste + enable

**What to build:** Settings preset adds Slack **Account** (token paste v1 acceptable if OAuth loopback lands in same ticket or immediately after). Enable/disable persists. No secrets in `config.toml`.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Onboarding stores config non-secrets + keyring token.
- [ ] Enable/disable Slack **Account**.
- [ ] OAuth loopback wired or explicitly staged behind paste with Hub seam ready for PKCE follow-up in-ticket.
