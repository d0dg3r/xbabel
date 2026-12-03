# 03: Eingehend annehmen, ablehnen, auflegen, stumm

**What to build:** Ein eingehender Personal-1:1-**Call** erscheint im bestehenden Hub-Banner. Die Nutzerin kann mit Audio oder Video annehmen oder ablehnen. Ein verbundener **Call** lässt sich auflegen und stummschalten wie ein Org-**Call**.

**Blocked by:** 02 — Video und Anrufen aus der 1:1-Conversation

**Touches:** `crates/xbabel-app` (Hub-Call-Aktionen und Call-Oberfläche), `crates/xbabel-teams` (Personal-Call-Transport)

**Status:** ready-for-agent

- [ ] Hub: ein eingehender Personal-**Call** zeigt das Banner mit Identität und Audio- oder Video-Hinweis.
- [ ] Hub: Annehmen mit Audio und Annehmen mit Video verbinden den **Call**.
- [ ] Hub: Ablehnen beendet den Klingelton, und es entsteht kein verbundener **Call**.
- [ ] Hub: Auflegen und Stumm/Laut folgen dem verbundenen Personal-**Call**.
- [ ] Provider: der Personal-Call-Transport meldet Klingeln, Annehmen, Ablehnen, Auflegen und Stumm.
- [ ] Headless-Test an der Hub-Naht für Banner, Annehmen, Ablehnen, Auflegen und Stumm, und an der Provider-Naht für dieselben Befehle.
