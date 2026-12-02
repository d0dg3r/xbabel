# 04: 14-Provider catalog & adaptive onboarding

**What to build:** `+ Connect account or service` (and the empty **Account**s state) switches the right studio pane to a 14-**Provider** catalog grid covering every supported onboarding mode. Choosing a tile adapts the two-column form below it (only that **Provider**'s fields, its OS-keyring / zero-disk-token hint, **Context** selector, and a single filled gold commit button with a **Provider**-specific label), plus `Back to account` when **Account**s already exist. A **Settings** search hit that belongs to existing **Account**s leaves catalog mode and highlights the target field.

**Blocked by:** 02: Settings sub-nav & grouped Account list

**Status:** ready-for-agent

- [ ] **Hub** exposes the 14 onboarding **Provider** entries in deterministic order with badge, localised title, capability summary, security hint, required field flags, and localised primary commit label.
- [ ] **Hub** tracks studio pane mode (`AccountDetail` vs `AddProviderCatalog`), defaults to catalog when no **Account**s exist, and returns to detail after connect or `Back to account`.
- [ ] Choosing a catalog tile adapts the onboarding form to that **Provider** and keeps at most one filled gold commit button on the front surface.
- [ ] A **Settings** search hit on an existing field exits catalog mode, opens the owning area, and highlights the target field.
