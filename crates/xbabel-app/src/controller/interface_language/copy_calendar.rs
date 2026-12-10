use super::*;

impl HubController {
    /// ICS feed preset in the active **InterfaceLanguage**.
    pub fn settings_ics_preset(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => "ICS-Abo",
            InterfaceLanguage::English => "ICS subscription",
        }
    }

    /// Graph contacts request the mail sync could not send.
    pub fn settings_graph_contacts_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph contacts HTTP failed: {error}"),
        }
    }

    /// Graph contacts body the mail sync could not read.
    pub fn settings_graph_contacts_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph contacts read failed: {error}"),
        }
    }

    /// Graph contacts HTTP status the mail sync received.
    pub fn settings_graph_contacts_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Graph contacts HTTP {status}: {body}"),
        }
    }

    /// Graph contacts JSON the mail sync could not parse.
    pub fn settings_graph_contacts_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Kontakte JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Graph contacts JSON invalid: {error}"),
        }
    }

    /// Graph mail request the mail sync could not send.
    pub fn settings_graph_mail_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph mail HTTP failed: {error}"),
        }
    }

    /// Graph mail body the mail sync could not read.
    pub fn settings_graph_mail_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph mail read failed: {error}"),
        }
    }

    /// Graph mail HTTP status the mail sync received.
    pub fn settings_graph_mail_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Graph mail HTTP {status}: {body}"),
        }
    }

    /// Graph mail JSON the mail sync could not parse.
    pub fn settings_graph_mail_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Mail JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Graph mail JSON invalid: {error}"),
        }
    }

    /// Graph body request the mail sync could not send.
    pub fn settings_graph_body_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Inhalt HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph body HTTP failed: {error}"),
        }
    }

    /// Graph body the mail sync could not read.
    pub fn settings_graph_body_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Inhalt lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Graph body read failed: {error}"),
        }
    }

    /// Graph body JSON the mail sync could not parse.
    pub fn settings_graph_body_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Graph-Inhalt JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Graph body JSON invalid: {error}"),
        }
    }

    /// CalDAV principal body the client could not read.
    pub fn settings_caldav_principal_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Principal-Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("read principal response failed: {error}"),
        }
    }

    /// CalDAV XML the client could not parse.
    pub fn settings_caldav_xml_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV-XML analysieren fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("parse CalDAV XML failed: {error}"),
        }
    }

    /// CalDAV calendar list body the client could not read.
    pub fn settings_caldav_list_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Kalenderliste lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("read calendar list failed: {error}"),
        }
    }

    /// CalDAV calendar-home-set body the client could not read.
    pub fn settings_caldav_home_set_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("calendar-home-set-Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("read home-set response failed: {error}"),
        }
    }

    /// CalDAV href the client could not resolve.
    pub fn settings_caldav_href_resolve_failed(
        &self,
        href: &str,
        base: &str,
        error: &str,
    ) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Href {href} gegen {base} auflösen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("resolve href {href} against {base} failed: {error}")
            }
        }
    }

    /// Base URL a CalDAV href could not use.
    pub fn settings_caldav_base_url_invalid(&self, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ungültige Basis-URL {url}: {error}"),
            InterfaceLanguage::English => format!("invalid base URL {url}: {error}"),
        }
    }

    /// CalDAV URL the client could not parse.
    pub fn settings_caldav_url_invalid(&self, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ungültige CalDAV-URL {url}: {error}"),
            InterfaceLanguage::English => format!("invalid CalDAV URL {url}: {error}"),
        }
    }

    /// ICS feed body the client could not read.
    pub fn settings_ics_feed_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Feed lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("read ICS feed body failed: {error}"),
        }
    }

    /// CalDAV REPORT XML the client could not parse.
    pub fn settings_caldav_report_xml_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Kalenderantwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Could not read the calendar reply: {error}"),
        }
    }

    /// CalDAV REPORT body the client could not read.
    pub fn settings_caldav_report_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("REPORT-Antwort lesen fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("read REPORT response failed: {error}"),
        }
    }

    /// Outlook/Teams source URL the hub could not split.
    pub fn settings_outlook_source_url_invalid(&self, url: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Ungültige Outlook/Teams Source-URL '{url}'"),
            InterfaceLanguage::English => format!("Outlook/Teams source URL '{url}' is invalid"),
        }
    }

    /// Calendar source that cannot write an Outlook/Teams calendar.
    pub fn settings_calendar_source_not_outlook(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!(
                    "Kalenderquelle '{name}' kann nicht in einen Outlook- oder Teams-Kalender schreiben"
                )
            }
            InterfaceLanguage::English => {
                format!("Calendar source '{name}' cannot write to an Outlook or Teams calendar")
            }
        }
    }

    /// Outlook RSVP answered with an HTTP status.
    pub fn settings_outlook_rsvp_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook RSVP HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Outlook RSVP HTTP {status}: {body}"),
        }
    }

    /// Outlook RSVP request the client could not reach.
    pub fn settings_outlook_rsvp_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook RSVP HTTP fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("Outlook RSVP HTTP failed: {error}"),
        }
    }

    /// Outlook event-write JSON the client could not parse.
    pub fn settings_outlook_event_write_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook Event-Write JSON ungültig: {error}"),
            InterfaceLanguage::English => format!("Outlook event write JSON is invalid: {error}"),
        }
    }

    /// Outlook event write answered with an HTTP status.
    pub fn settings_outlook_event_write_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook Event-Write HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Outlook event write HTTP {status}: {body}"),
        }
    }

    /// Outlook event-write body the client could not read.
    pub fn settings_outlook_event_write_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook Event-Write lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not read the Outlook event write: {error}")
            }
        }
    }

    /// Outlook event write the request could not reach.
    pub fn settings_outlook_event_write_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook Event-Write HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Outlook event write HTTP failed: {error}"),
        }
    }

    /// Outlook calendarView JSON the client could not parse.
    pub fn settings_outlook_calendar_view_json_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook calendarView JSON ungültig: {error}"),
            InterfaceLanguage::English => {
                format!("Outlook calendarView JSON is invalid: {error}")
            }
        }
    }

    /// Outlook calendarView answered with an HTTP status.
    pub fn settings_outlook_calendar_view_http_status(&self, status: &str, body: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook calendarView HTTP {status}: {body}"),
            InterfaceLanguage::English => format!("Outlook calendarView HTTP {status}: {body}"),
        }
    }

    /// Outlook calendarView body the client could not read.
    pub fn settings_outlook_calendar_view_read_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook calendarView Antwort lesen fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("Could not read the Outlook calendarView response: {error}")
            }
        }
    }

    /// Outlook calendarView request the client could not reach.
    pub fn settings_outlook_calendar_view_http_failed(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Outlook calendarView HTTP fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => format!("Outlook calendarView HTTP failed: {error}"),
        }
    }

    /// Outlook calendarView URL the client could not build.
    pub fn settings_outlook_calendar_view_url_invalid(&self, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Outlook calendarView URL ungültig: {error}"),
            InterfaceLanguage::English => format!("Outlook calendarView URL is invalid: {error}"),
        }
    }

    /// ICS feed answered with an HTTP status.
    pub fn settings_ics_feed_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Feed HTTP {status}"),
            InterfaceLanguage::English => format!("ICS feed HTTP {status}"),
        }
    }

    /// ICS feed the client could not fetch.
    pub fn settings_ics_feed_get_failed(&self, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("ICS-Feed GET {url} fehlgeschlagen: {error}"),
            InterfaceLanguage::English => format!("ICS feed GET {url} failed: {error}"),
        }
    }

    /// CalDAV password the keyring does not hold.
    pub fn settings_caldav_credential_missing(&self, account: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalDAV-Credential fehlt im Keyring für {account}")
            }
            InterfaceLanguage::English => {
                format!("missing CalDAV credential in keyring for {account}")
            }
        }
    }

    /// CalDAV server that omitted current-user-principal.
    pub fn settings_caldav_principal_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Der CalDAV-Server hat kein current-user-principal zurückgegeben"
            }
            InterfaceLanguage::English => CALDAV_PRINCIPAL_MISSING,
        }
    }

    /// CalDAV discovery answered with an HTTP status.
    pub fn settings_caldav_discovery_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV-Erkennung HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV discovery HTTP {status}"),
        }
    }

    /// CalDAV discovery rejected the credentials, including the iCloud hint.
    pub fn settings_caldav_discovery_unauthorized(&self, resolved: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalDAV discovery HTTP 401 auf {resolved}{CALDAV_DISCOVERY_401_HINT_DE}")
            }
            InterfaceLanguage::English => format!(
                "CalDAV discovery HTTP 401 on {resolved} (for iCloud: use the primary Apple ID and a 19-character app-specific password xxxx-xxxx-xxxx-xxxx from account.apple.com)"
            ),
        }
    }

    /// CalDAV PUT answered with an HTTP status.
    pub fn settings_caldav_put_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV PUT HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV PUT HTTP {status}"),
        }
    }

    /// CalDAV REPORT answered with an HTTP status.
    pub fn settings_caldav_report_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV REPORT HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV REPORT HTTP {status}"),
        }
    }

    /// CalDAV calendar list answered with an HTTP status.
    pub fn settings_caldav_list_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV-Liste HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV list HTTP {status}"),
        }
    }

    /// CalDAV server that omitted calendar-home-set.
    pub fn settings_caldav_home_set_missing(&self) -> &'static str {
        match self.interface_language {
            InterfaceLanguage::German => {
                "Der CalDAV-Server hat kein calendar-home-set zurückgegeben"
            }
            InterfaceLanguage::English => CALDAV_HOME_SET_MISSING,
        }
    }

    /// CalDAV calendar-home-set answered with an HTTP status.
    pub fn settings_caldav_home_set_http_status(&self, status: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("CalDAV calendar-home-set HTTP {status}"),
            InterfaceLanguage::English => format!("CalDAV calendar-home-set HTTP {status}"),
        }
    }

    /// CalDAV client that followed too many redirects.
    pub fn settings_caldav_too_many_redirects(&self, url: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Zu viele Weiterleitungen für {url}"),
            InterfaceLanguage::English => format!("too many redirects for {url}"),
        }
    }

    /// CalDAV request the client could not complete.
    pub fn settings_caldav_request_failed(&self, method: &str, url: &str, error: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("CalDAV-Anfrage {method} {url} fehlgeschlagen: {error}")
            }
            InterfaceLanguage::English => {
                format!("CalDAV request {method} {url} failed: {error}")
            }
        }
    }

    /// Calendar source that is not a writable Google Calendar API.
    pub fn settings_calendar_source_not_google_api(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!("Kalenderquelle '{name}' ist kein beschreibbarer Google-Kalender")
            }
            InterfaceLanguage::English => {
                format!("Calendar source '{name}' is not a writable Google calendar")
            }
        }
    }

    /// Calendar source that cannot answer an RSVP.
    pub fn settings_calendar_source_rsvp_readonly(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!(
                    "Kalenderquelle '{name}' ist schreibgeschützt und kann keine Einladung beantworten"
                )
            }
            InterfaceLanguage::English => {
                format!("Calendar source '{name}' is read-only and cannot answer invitations")
            }
        }
    }

    /// Calendar source the user cannot change.
    pub fn settings_calendar_source_readonly(&self, name: &str) -> String {
        match self.interface_language {
            InterfaceLanguage::German => {
                format!(
                    "Kalenderquelle '{name}' ist schreibgeschützt und kann nicht geändert werden"
                )
            }
            InterfaceLanguage::English => {
                format!("Calendar source '{name}' is read-only and cannot be changed")
            }
        }
    }

    /// **CalendarSource** list heading in the active **InterfaceLanguage**.
    pub fn settings_calendar_sources_heading(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("Kalenderquellen ({count})"),
            InterfaceLanguage::English => format!("Calendar sources ({count})"),
        }
    }

    /// «+N more» in a full month cell, in the active **InterfaceLanguage**.
    pub fn calendar_month_more(&self, count: usize) -> String {
        match self.interface_language {
            InterfaceLanguage::German => format!("+{count} weitere"),
            InterfaceLanguage::English => format!("+{count} more"),
        }
    }
}
