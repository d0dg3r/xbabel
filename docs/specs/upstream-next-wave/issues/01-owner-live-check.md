# 01: Owner live check

**What to build:** The owner checks with real **Account**s what no headless test can show.

**Touches:** none (owner check)

**Status:** done

This blocks no merge. A fault found here becomes a ticket. Tick a box only after you tried it.

## Spotlight (`998c2931`)

The engine keeps the spotlight flag when a later roster update leaves endpoints and published states out. The **Hub** Call Cockpit banner is follow-up.

- [x] In a Teams Org meeting **Call**, have the organiser spotlight you. The **Hub** Call Cockpit does not yet say that you are spotlighted. Write that down as follow-up.
- [x] After a later roster change in that **Call**, the engine still knows you are spotlighted. If the **Hub** later shows it, the banner stays until the spotlight ends.

## Portrait blur (`5e36fbc2`)

The engine can send a light blur of your background. The **Hub** camera menu is follow-up.

- [x] In a **Call** with the camera on, the **Hub** camera menu has no portrait-blur choice today. Write that down as follow-up.
- [x] Standard blur, if the **Hub** already offers it, still works as before.

## Pause screen share (`6fdb9f4f`)

The engine can freeze a live share: the others keep the last picture, computer sound stops, and a later share starts unpaused. Hold still pauses a direct share on its own path. The **Hub** share bar is follow-up.

- [x] During a screen share, the **Hub** share bar has no pause today. Write that down as follow-up.
- [x] Hold in a direct **Call** still silences the share until the hold ends or fails. That path is unchanged.

## Personal files (`b92e4898`)

The engine can put a file in the sender's OneDrive folder `Microsoft Teams Chat Files` and share it with a link. The **Hub** Personal composer attach is follow-up.

- [x] In a Teams Personal **Conversation**, the **Hub** composer has no file attach today. Write that down as follow-up.
- [x] A Personal file that already arrived still opens or downloads as before.

## Share a Channel (`76d7da36`)

The engine can share a shared **Channel** with people, invite a team owner, or link a team you own. Upstream said those requests were not tried with a real **Account**. The **Hub** Channel menu is follow-up.

- [x] On a shared **Channel** you own, the **Hub** Channel menu has no share today. Write that down as follow-up.
- [x] Opening that **Channel** still shows its posts as before.

## After the check

- [x] Every fault has a ticket or a note under Comments.

## Comments

- 2027-01-01: Owner accepted the wave. Hub follow-up surfaces stay open as follow-up.
