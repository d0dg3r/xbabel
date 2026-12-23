# Rudimentary Mail Client in the Hub

The **Hub** gets a rudimentary mail client: one list of **MailMessage**s across **MailSource**s, open and read (including an attachment hint), reply and compose, archive, delete, mark read, and search. **Today** shows a short unread-mail line beside unread **Conversation**s. The full list is its own surface. Folders, labels, rules, and signatures stay in the original mail client. **Person**-linked mail history stays. This replaces the former ADR-0007 ban on a mail rail, compose, and server-side read state. A full mail client with folder trees, rules, and signature management stays out of scope.

## Considered Options

- **Person-centric history only (former ADR-0007):** dropped as the ceiling. Daily mail still forced a context switch for the common slice: see unread mail, read, reply, file away.
- **Full mail client (folders, labels, rules, signatures):** rejected. That clones Gmail and Outlook and pulls the **Hub** off the day's glance.
- **Unread on Today only, no mail surface:** rejected. The list, search, and compose need a place that is not the landing section.

## Consequences

- **MailSource**s still dock onto existing **Account**s. **Person** merge and **MailMessage** linking stay as they were: shared normalized email, From/To/Cc, **Context** badge, Hub **Context** filter.
- The **Hub** may mark mail read, archive, delete, and send on the server. Gmail and Graph scopes that are read-only today must widen when this ships.
- Attachment download can follow the read path; folder browsing, labels, rules, and signatures do not.
- Feature work for this client needs its own spec. Until then the shipped **Hub** still shows the person-centric slice.
