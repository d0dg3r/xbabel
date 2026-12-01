# 04: Person sheet from Participant

**What to build:** From a 1:1 **Conversation**, an active **Call**, or a **MeetingStage** **Participant**, the user opens a person sheet with that **Person**'s flat mail list (subject, date, snippet, **Context** badge). No Mail rail. Group chats require picking a **Participant** first.

**Blocked by:** 01 — Person domain, cache & email merge

**Status:** done

- [x] Opening from a 1:1 **Conversation** peer shows the cached history for the resolved **Person**.
- [x] Opening from a **Call** peer and from a **MeetingStage** **Participant** uses the same sheet behaviour.
- [x] A **Participant** without a resolvable email shows an honest empty state, not a fake list.
- [x] The list is flat chronological; the Hub **Context** filter applies.
- [x] Group **Conversation**s do not dump everyone's mail; the user picks a **Participant** first.
