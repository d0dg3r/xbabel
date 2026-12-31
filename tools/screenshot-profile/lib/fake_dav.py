#!/usr/bin/env python3
"""Loopback-only stand-in for the seeded CardDAV / CalDAV / ICS / RSS sources.

Runs INSIDE the screenshot jail (own network namespace, only `lo`), so the app's real
provider code talks HTTP to 127.0.0.1 and nothing else. All data is fictional and lives
under <profile>/dav/ (reset by reseed.sh).

  REPORT /carddav/<book>/   -> 207 multistatus with every vCard of that book
  PUT    /carddav/<book>/x  -> stores the vCard (the «Neu» Person form writes here)
  DELETE /carddav/<book>/x  -> removes it
  REPORT /caldav/<cal>/     -> 207 multistatus with every stored VEVENT of that calendar
  PUT/DELETE /caldav/<cal>/x -> event editor writes
  GET    /ics/<name>.ics    -> <dav-root>/ics/<name>.ics, else an empty VCALENDAR
  GET    /news/rss.xml      -> <dav-root>/news/rss.xml (the seeder writes it in the seed
                               language), else a small built-in German RSS feed

Usage: fake_dav.py <dav-root> <port>
"""

import html
import os
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

ROOT = Path(sys.argv[1]).resolve()
PORT = int(sys.argv[2])

RSS = """<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0"><channel>
<title>Beispiel-News</title><link>https://news.example.com/</link><description>Fiktive Meldungen</description>
<item><title>Neue Kaffeemaschine im 3. Stock</title><link>https://news.example.com/kaffee</link><guid>seed-news-1</guid><description>Ab Montag gibt es endlich wieder Espresso.</description></item>
<item><title>Release 2.4 ist ausgerollt</title><link>https://news.example.com/release-24</link><guid>seed-news-2</guid><description>Alle Teams arbeiten ab heute auf der neuen Version.</description></item>
<item><title>Weihnachtsessen: Anmeldung offen</title><link>https://news.example.com/weihnachtsessen</link><guid>seed-news-3</guid><description>Bitte bis Freitag eintragen.</description></item>
</channel></rss>
"""


def safe_path(url_path: str) -> Path | None:
    rel = url_path.split("?", 1)[0].lstrip("/")
    target = (ROOT / rel).resolve()
    if target != ROOT and ROOT not in target.parents:
        return None
    return target


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, fmt, *args):
        sys.stderr.write("fake_dav: " + (fmt % args) + "\n")

    def _send(self, status: int, body: bytes, ctype: str = "text/plain; charset=utf-8", extra=None):
        self.send_response(status)
        self.send_header("Content-Type", ctype)
        self.send_header("Content-Length", str(len(body)))
        for key, value in (extra or {}).items():
            self.send_header(key, value)
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def _drain(self) -> bytes:
        length = int(self.headers.get("Content-Length") or 0)
        return self.rfile.read(length) if length else b""

    def do_GET(self):
        self._drain()
        if self.path.startswith("/news/"):
            seeded = ROOT / "news" / "rss.xml"
            body = seeded.read_bytes() if seeded.is_file() else RSS.encode()
            return self._send(200, body, "application/rss+xml; charset=utf-8")
        if self.path.startswith("/ics/"):
            feed = safe_path(self.path)
            if feed is not None and feed.is_file():
                return self._send(200, feed.read_bytes(), "text/calendar; charset=utf-8")
            body = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//seed//fake//DE\r\nEND:VCALENDAR\r\n"
            return self._send(200, body.encode(), "text/calendar; charset=utf-8")
        return self._send(404, b"not found")

    def do_HEAD(self):
        self.do_GET()

    def do_REPORT(self):
        self._drain()
        folder = safe_path(self.path)
        if folder is None:
            return self._send(403, b"forbidden")
        is_card = self.path.startswith("/carddav/")
        prop = "card:address-data" if is_card else "cal:calendar-data"
        parts = []
        if folder.is_dir():
            for item in sorted(folder.iterdir()):
                if not item.is_file():
                    continue
                href = "/" + str(item.relative_to(ROOT))
                data = html.escape(item.read_text(encoding="utf-8"), quote=False)
                parts.append(
                    f"<d:response><d:href>{href}</d:href><d:propstat><d:prop>"
                    f'<d:getetag>"{int(item.stat().st_mtime)}"</d:getetag>'
                    f"<{prop}>{data}</{prop}></d:prop>"
                    "<d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"
                )
        body = (
            '<?xml version="1.0" encoding="utf-8"?>'
            '<d:multistatus xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav" '
            'xmlns:cal="urn:ietf:params:xml:ns:caldav">' + "".join(parts) + "</d:multistatus>"
        )
        return self._send(207, body.encode(), "application/xml; charset=utf-8")

    def do_PROPFIND(self):
        self._drain()
        body = '<?xml version="1.0" encoding="utf-8"?><d:multistatus xmlns:d="DAV:"/>'
        return self._send(207, body.encode(), "application/xml; charset=utf-8")

    def do_PUT(self):
        data = self._drain()
        target = safe_path(self.path)
        if target is None:
            return self._send(403, b"forbidden")
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        return self._send(201, b"", extra={"ETag": f'"{int(target.stat().st_mtime)}"'})

    def do_DELETE(self):
        self._drain()
        target = safe_path(self.path)
        if target is not None and target.is_file():
            target.unlink()
        return self._send(204, b"")


if __name__ == "__main__":
    os.chdir(ROOT)
    ThreadingHTTPServer(("127.0.0.1", PORT), Handler).serve_forever()
