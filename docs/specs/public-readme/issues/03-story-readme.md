# 03: Story README with preview hero

**What to build:** A visitor sees the rebuilt social preview as the hero, the locked pitch, the Teams warning, three story chapters with the seven existing pictures, honest status, install, disclaimer, secrets, and a contribute block. The first screen is plain English. Discord is not banned by brand. Windows is not promised. A guardrail keeps that face from rotting. See [spec](../spec.md).

**Blocked by:** 01, 02

**Touches:** `README.md`, `scripts/check-agent-guardrails.sh`, `scripts/test-guardrail-public-readme.sh`

**Status:** ready-for-agent

- [ ] The README hero is `assets/social-preview.png`, not the lockup.
- [ ] The locked pitch stands under the hero, verbatim: «xbabel is a native Linux desktop hub. Calendars, meetings, calls, chat, and mail sit on one screen, so you can see your day at a glance. It takes the useful slice of each original client. Everything else stays in that client, or becomes a feature request.»
- [ ] Directly under the pitch, one line says Teams runs through the visitor's own signed-in session and can break when Microsoft changes that app.
- [ ] Three chapters follow: see the day (**Today**, week calendar); only what you need (open chat, drafts); meet, call, contribute (**Call** cockpit, command palette). People follows. All seven existing screenshots appear, each with alt text or a plain-English caption.
- [ ] The first screen uses plain English. Glossary bold is not required there. **Hub** may appear as the product name.
- [ ] Works / Experimental / Preview / Planned stay honest against `docs/FEATURES.md`. Person-centric mail stays Works. The rudimentary mail client is Planned. macOS is Planned. Windows is not promised.
- [ ] The README does not list Discord, WhatsApp, Telegram, Signal, or iMessage as out of scope. One sentence says further chat **Provider**s can land after the daily-driver and feasibility tests.
- [ ] Folders, labels, mail rules, and signatures are named as staying in the original mail client.
- [ ] Linux today, macOS follows. Arch package install with checksums and build from source stay. Other distributions are told to build from source. No AUR promise.
- [ ] The unofficial-project disclaimer, the secrets sentence, the German-docs note, and the screenshot provenance line stay.
- [ ] A contribute block on the README matches ticket 02 and links to CONTRIBUTING and the code of conduct.
- [ ] Every relative link in README, CONTRIBUTING, and the code of conduct resolves to a file in the repository.
- [ ] A guardrail fails when the README loses the pitch, restores a brand ban, drops the contribute block, or promises Windows. A guardrail test in the style of `scripts/test-guardrail-*.sh` proves the fail and the pass.
- [ ] Headless check at the public-face seam: the README file, the guardrail, and the link check. No **Hub** controller test.

## Comments
