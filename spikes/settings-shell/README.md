# Spike — Settings layouts (throwaway)

PROTOTYPE. Three Teams-grade structural variants of **Settings** showing the full 14-provider architecture, real account identities, status badges, capabilities, and all 4 areas (`Accounts`, `Hub`, `Babelfish`, `HubBackup`). Not production.

**Verdict:** **Variant A · Teams Studio (Master-Detail)** won. Full window stage without the right-hand calendar inspector; top app command bar (`Ctrl+K`) + Context switcher; rail without `(soon)` placeholders; left Settings area nav, middle Work/Personal grouped **Account** list with unmistakable provider kind, identity, status, and capabilities, and right detail / 14-provider onboarding studio. B and C remain here for comparison.

```bash
xdg-open spikes/settings-shell/index.html
```

Switch with the compact bottom pill, `←` `→`, or `?variant=A|B|C`.

| Key | Name | Structure |
| --- | --- | --- |
| A | Teams Studio (Master-Detail) | Full stage without the calendar inspector: sub-navigation on the left, Work/Personal grouped account list in the middle, rich account detail / 14-provider onboarding studio on the right. |
| B | Teams Dialog + Katalog | Centered modal window over the dimmed Hub (like Microsoft Teams desktop settings), 2-column account cards, detail drawer, and expandable 14-provider catalog. |
| C | Service-Deck (Breitbild) | Top segmented tabs, quick-add ribbon showing all 14 providers at a glance, and a full-width Bento split (account matrix + live detail pane). |
