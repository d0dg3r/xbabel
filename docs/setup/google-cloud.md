# Google Cloud einrichten

xbabel meldet ein Google-**Account** über den eigenen OAuth-Client in deinem eigenen Google-Cloud-Projekt an. Die Client-ID trägst du beim Verbinden ein (oder setzt `XBABEL_GOOGLE_CLIENT_ID`, optional `XBABEL_GOOGLE_CLIENT_SECRET`).

## APIs aktivieren

Unter **APIs & Services → Library** im Projekt einschalten:

| API | Wofür |
| --- | --- |
| Google Calendar API | Kalender des **Account** |
| People API | «Adressbuch verbinden»: Google Kontakte in **Personen** |
| Gmail API | «Mail verbinden»: Gmail im Personenblatt |

## Berechtigungen auf dem Consent-Screen

Unter **Google Auth Platform → Data Access** diese Scopes hinzufügen:

| Scope | Wofür |
| --- | --- |
| `https://www.googleapis.com/auth/calendar` | Kalender lesen und schreiben |
| `https://www.googleapis.com/auth/contacts` | Kontakte lesen und schreiben (ADR-0028) |
| `https://www.googleapis.com/auth/gmail.readonly` | Gmail nur lesen (gelieferte Scheibe; ADR-0040) |

Die Anmeldung fragt zuerst nur den Kalender. Die Kontakte und Gmail fragt xbabel erst, wenn du auf der Karte des **Account** «Adressbuch verbinden» oder «Mail verbinden» klickst; Google behält dabei die schon erteilten Berechtigungen.

## Testmodus

`gmail.readonly` ist ein eingeschränkter Scope. Ohne Google-Prüfung lässt du die App im Veröffentlichungsstatus **Testing** und trägst dich unter **Audience → Test users** als Testnutzer ein. Google beendet Anmeldungen im Status «Testing» nach 7 Tagen; dann meldet «Erneut anmelden» das **Account** wieder an.
