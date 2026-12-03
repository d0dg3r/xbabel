# 04: Ein Call pro Account

**What to build:** Ein Personal-**Call** lässt einen laufenden Org-**Call** auf dem anderen **Account** in Ruhe. Nimmt die Nutzerin auf dem belegten **Account** an, endet nur dessen aktiver **Call**. Lehnt sie ab, bleibt der aktive **Call** stehen.

**Blocked by:** 03 — Eingehend annehmen, ablehnen, auflegen, stumm

**Touches:** `crates/xbabel-app` (Hub-Call-Zustand)

**Status:** ready-for-agent

- [ ] Hub: ein Personal-**Call** beendet keinen Org-**Call** auf dem anderen **Account**.
- [ ] Hub: Annehmen eines eingehenden **Call**s auf dem belegten **Account** beendet nur den aktiven **Call** dieses **Account**s.
- [ ] Hub: Ablehnen auf dem belegten **Account** lässt den aktiven **Call** stehen.
- [ ] Headless-Test an der Hub-Naht für die beiden **Account**s, Annehmen und Ablehnen.
