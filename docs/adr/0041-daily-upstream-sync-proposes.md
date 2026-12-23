# Daily upstream sync proposes; it does not mirror

The in-tree Teams Engine still takes upstream library fixes by cherry-pick (ADR-0021). A daily run on the maintainer workstation inventories upstream library `main` and writes a briefing. Cherry-picks start only after the maintainer says yes, and merge stays a review. The run never mirrors `main` into `vendor/teams-engine`.

## Considered Options

- **Keep looking only when a wave is planned:** rejected. Fixes land on upstream `main` most days, and a later wave rediscovers them by hand.
- **Automirror or a scheduled cherry-pick onto `main`:** rejected (ADR-0021). The vendor tree carries Hub-local engine changes; an unreviewed take would drop or fight them.
- **Watch the fork's `main`:** rejected. The ledger and the last sync track the original library `main`.

## Consequences

- The daily clock writes inventory and briefing under XDG state. It does not open a pull request and does not edit the ledger.
- The briefing judges vendored engine commits as take, adapt, or skip, and judges browser sign-in, 1:1 and group Call UI, meeting UI, and Conversation / Channel UI as port, already, or skip against the Hub. A port is later Hub work. The upstream application shell is not copied.
- A take is a draft pull request after a yes, with the last sync's adaptation rule, `Upstream: <sha>` trailer, quality gate and human merge.
- The clone URL stays in the vendor README so living scripts need not carry the banned upstream product name.
