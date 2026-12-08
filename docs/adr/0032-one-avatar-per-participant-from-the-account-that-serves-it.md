# One Avatar per Participant, from the Account that Serves It

An **Avatar** belongs to the **Participant**, keyed by its Teams MRI, and is the same in every **Account** and every **Hub** surface where that identity appears. The kind of MRI picks the supplier, not the **Conversation**: `8:live:` comes from a connected Teams Personal **Account** through the Personal MT `profilepicturev2` proxy (with the `imageUri` from `fetchShortProfile`, fetched in the page with its imageauth cookie), and `8:orgid:` comes from the **Conversation**'s Teams Org **Account**, or the first connected Teams Org **Account** when the **Participant** appears elsewhere. Teams Org cannot serve consumer photos: its MT answers with a silhouette or an initials image, and Graph has no mailbox for them ([spike `teams-personal-avatar-fetch`](../../spikes/teams-personal-avatar-fetch/README.md)).

## Considered Options

- **Each Account fetches Avatars only for its own Conversations:** rejected. Dan Sample would be a monogram in the Org chat and a photo in the Personal chat, so the same face would differ across the **Hub**.
- **Show the Provider's initials image or silhouette:** rejected. They are not an **Avatar**. The **Hub** draws its own monogram, so every missing photo looks the same.
- **Fetch substrate `imageUri` directly:** rejected. Outside the browser it answers `The network is busy`; inside the page CORS blocks it.
- **Merge MRIs that belong to one human:** rejected. Two MRIs may cost two fetches of one photo. Deciding they are one human is **Person** merge, not this rule.

## Consequences

- No supplier connected means the **Participant** is not queued and gets no negative marker, so the photo arrives as soon as the matching **Session** connects. A **Participant** without an `imageUri`, and any other MRI kind (bots), stays a monogram without a fetch.
- The cache key is neutral to the **Provider**, because one key serves both Teams **Account** kinds. Freshness stays at seven days for a photo and 24 hours for no photo. Refresh retries at once.
