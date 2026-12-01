# 05: Manual email link, body open & attachment metadata

**What to build:** On a **Person** without email, the user assigns one local email so history can appear. Opening a row loads the body (then caches it), shows attachment metadata only, and may mark the row opened locally — never mark-read on the server.

**Blocked by:** 04 — Person sheet from Participant

**Status:** ready-for-agent

- [ ] One manual local email can be assigned to the **Person**; it is not written back to any **AddressBookSource**.
- [ ] Opening a list row loads and shows the **MailMessage** body (cached after fetch).
- [ ] Attachment name, size, and type appear; download/open is not required.
- [ ] Local «opened» state updates without calling server mark-read.
- [ ] No mail desktop notifications ship in this ticket.
