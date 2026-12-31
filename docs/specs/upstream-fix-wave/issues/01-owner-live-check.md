# 01: Owner live check

**What to build:** The owner checks with real **Account**s what no headless test can show.

**Touches:** none (owner check)

**Status:** ready-for-human

This blocks no merge. A fault found here becomes a ticket. Tick a box only after you tried it.

## Sign-in (`32ef4764`)

The engine now names `Microsoft wants the user` when Teams web recorded `InteractionRequired` and the Microsoft sign-in host answers. The **Hub** still opens the sign-in window at once. The 30 s wait is follow-up.

- [ ] Teams Org **Session** that Teams web asks to sign in again: the **Hub** still asks you to sign in, and signing in brings chat back.
- [ ] After that sign-in, restart the **Hub**: the **Session** stays signed in without a second prompt.
- [ ] Note whether the sign-in window appeared at once or after a wait. At once is today's **Hub**. A wait of about half a minute is the follow-up.

## Keyring (`65e6b6c9`)

The engine now publishes the MSAL key cookie name. Settings has no notice yet.

- [ ] On this Linux machine, sign in with Chromium, quit the **Hub**, start it again: chat loads without typing the password.
- [ ] Settings shows no keyring notice today. If Chromium saved the sign-in without a keyring, write that down as follow-up.

## Calendar (`1beba88c`)

The **Hub** calendar reads Graph, Outlook, and `xbabel-calendar`. The engine take is chatsvc `Calendar`.

- [ ] A work **Account** whose mailbox is in Exchange Online: today's meetings still show in the **Hub** calendar.
- [ ] If you have a mailbox without Exchange Online: open that calendar in the **Hub** and write whether meetings show or the view stays empty.

## Notification sound (`870f19df`)

The **Hub** sound is a local on/off switch. Personal-account sound type is follow-up.

- [ ] Settings: turn the notification sound off, quit, start again: it stays off.
- [ ] With no work **Account** signed in, turn it on: it stays on after a restart.
- [ ] A Teams Personal **Account** signed in: a new message still follows that local switch.

## File search (`9d7c5016`, `d3596a2d`, `be73b365`)

The **Hub** has no find in the open **Conversation** or **Channel**. Command Palette search is the live surface that can reach Substrate.

- [ ] In a Teams Org **Conversation**, search a word that appears in a file of that **Conversation**: results, if the **Hub** shows files, belong to that **Conversation**.
- [ ] Repeat in a **Channel**.
- [ ] Search the same word from another **Conversation**: files of the first **Conversation** stay out.
- [ ] If the **Hub** shows no files at all, write that down. The engine request is in place; the find surface is follow-up.

## After the check

- [ ] Every fault has a ticket or a note under Comments.
