# 09: ScheduledMessage

**What to build:** Zeitversand anlegen und vor dem Senden abbrechen, in **Conversation** und **Channel**. Teams hält die Uhrzeit. Ein **DraftProposal** bleibt ein Babelfish-Vorschlag.

**Blocked by:** 03, 06

**Status:** done

- [x] Eine **ScheduledMessage** lässt sich auf einer **Conversation** oder einem **Channel** anlegen.
- [x] Abbrechen vor dem Senden entfernt sie.
- [x] Die Uhrzeit liegt bei Teams; der **Hub** führt keine eigene Sendeuhr.
- [x] Ein **DraftProposal** wird keine **ScheduledMessage**.
- [x] Headless-Tests decken Anlegen, Abbrechen und die Trennung vom **DraftProposal** ab.
