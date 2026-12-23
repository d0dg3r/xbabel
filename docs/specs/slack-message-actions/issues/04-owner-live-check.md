# 04: Owner live check

**What to build:** The owner confirms the three actions against a real Slack team.

**Blocked by:** 03 Delete an own message after a question

**Touches:** none (owner check)

**Status:** ready-for-human

- [ ] Before adding the scope: owner tries a reaction and sees the Slack sentence; reading and sending still work.
- [ ] Owner adds `reactions:write` to the Slack app, signs in again with the new token, and sets 👍. It shows in the **Hub** and in Slack.
- [ ] Owner edits an own message; the new text shows in Slack.
- [ ] Owner deletes an own test message after the question; it is gone in Slack.
- [ ] Owner deletes an own message that has replies; its line leaves the **Hub** and the replies stay in Slack.
- [ ] Owner edits a message sent from the **Hub**; it shows the edited mark.
- [ ] Owner types «@channel» in an edit; it stays plain words and notifies nobody.
- [ ] Owner edits a message with a web address; the address is still a link in Slack.
