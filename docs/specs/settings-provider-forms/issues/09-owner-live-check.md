# 09: Owner live check

**What to build:** The owner connects or reauths each **Provider** they actually use from that **Provider**'s own form, with no leftover field from another type.

**Blocked by:** 02 Slack connect form; 03 Matrix connect form; 04 Talk, Teams, and plugin connect forms; 05 Calendar connect forms; 06 IMAP, CardDAV, and SIP connect forms; 07 Reauth field labels; 08 Settings search for new labels

**Touches:** none (owner check)

**Status:** ready-for-human

- [ ] Owner opens **Settings → Accounts**, switches from Apple iCloud to Slack, and sees no CalDAV address and no URL field on the Slack form.
- [ ] Owner connects or reauths Slack with a classic `xoxp-` user token from a Slack app that has token rotation off. A `xoxe.` token is refused with the Slack sentence.
- [ ] Owner opens at least one Calendar form, one Mail or Contacts form, and Teams or Matrix, and each form shows only that **Provider**'s fields and gold button.
- [ ] Owner uses «Erneut anmelden» on one secret **Account** and sees the labelled secret field with the identity fixed.
