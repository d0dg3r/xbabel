//! Verlauf und Feeds: **Call**-Verlauf (Teams und SIP) und der NewsFeed «Beispiel-News».

use std::path::Path;

use chrono::Local;
use xbabel_core::domain::ContextKind;
use xbabel_core::news::{NewsFeedState, NewsItem};
use xbabel_store::{CallHistoryRecord, HubStore, NewsStore, SqliteHubStore};

use crate::fixtures::{SIP, TEAMS, account, contact_name};
use crate::language::{SeedLanguage, Tr, tr};

const HOUR: i64 = 3600;

/// Titel des NewsFeeds in der Konfiguration und im RSS des Fake-DAV.
pub(crate) const FEED_TITLE: Tr = tr("Beispiel-News", "Example News");

pub(crate) fn seed_calls(store: &mut SqliteHubStore, language: SeedLanguage) -> Result<(), String> {
    let now = Local::now().timestamp();
    let row = |acc: &str, outgoing, missed, who: &str, ago: i64, duration_secs| CallHistoryRecord {
        account_id: account(acc),
        context: ContextKind::Work,
        outgoing,
        missed,
        counterpart: who.into(),
        started_at_epoch_secs: now - ago,
        duration_secs,
    };
    // Älteste zuerst.
    store
        .replace_call_history(&[
            row(SIP, true, false, "+41 79 000 00 03", 50 * HOUR, 180),
            row(
                TEAMS,
                true,
                false,
                contact_name("anna", language),
                26 * HOUR,
                720,
            ),
            row(
                TEAMS,
                false,
                true,
                contact_name("david", language),
                5 * HOUR,
                0,
            ),
            row(SIP, false, false, "+41 79 000 00 02", 3 * HOUR, 240),
            row(TEAMS, false, true, contact_name("clara", language), HOUR, 0),
        ])
        .map_err(|e| format!("calls: {e}"))
}

/// Eine Meldung des NewsFeeds: Id, Titel, Link, Auszug, Alter in Stunden.
struct News {
    id: &'static str,
    title: Tr,
    link: Tr,
    excerpt: Tr,
    hours_ago: i64,
}

const NEWS: &[News] = &[
    News {
        id: "seed-news-1",
        title: tr(
            "Neue Kaffeemaschine im 3. Stock",
            "New coffee machine on the 3rd floor",
        ),
        link: tr(
            "https://news.example.com/kaffee",
            "https://news.example.com/coffee",
        ),
        excerpt: tr(
            "Ab Montag gibt es endlich wieder Espresso.",
            "Espresso is finally back from Monday.",
        ),
        hours_ago: 2,
    },
    News {
        id: "seed-news-2",
        title: tr("Release 2.4 ist ausgerollt", "Release 2.4 has rolled out"),
        link: tr(
            "https://news.example.com/release-24",
            "https://news.example.com/release-24",
        ),
        excerpt: tr(
            "Alle Teams arbeiten ab heute auf der neuen Version.",
            "All teams work on the new version from today.",
        ),
        hours_ago: 20,
    },
    News {
        id: "seed-news-3",
        title: tr(
            "Weihnachtsessen: Anmeldung offen",
            "Christmas dinner: sign-up open",
        ),
        link: tr(
            "https://news.example.com/weihnachtsessen",
            "https://news.example.com/christmas-dinner",
        ),
        excerpt: tr("Bitte bis Freitag eintragen.", "Please sign up by Friday."),
        hours_ago: 50,
    },
];

/// Drei ungelesene Meldungen in SQLite.
pub(crate) fn seed_news(store: &mut SqliteHubStore, language: SeedLanguage) -> Result<(), String> {
    let now = Local::now().timestamp();
    let items: Vec<NewsItem> = NEWS
        .iter()
        .map(|news| NewsItem {
            feed_id: "seed-feed-1".into(),
            item_id: news.id.into(),
            title: news.title.get(language).into(),
            link: news.link.get(language).into(),
            excerpt: Some(news.excerpt.get(language).into()),
            published_epoch_secs: Some(now - news.hours_ago * HOUR),
            fetched_epoch_secs: now,
            read: false,
        })
        .collect();
    store
        .upsert_news_items("seed-feed-1", &items)
        .map_err(|e| format!("news: {e}"))?;
    store
        .upsert_news_feed_state(&NewsFeedState {
            feed_id: "seed-feed-1".into(),
            last_fetched_epoch_secs: Some(now),
            ..Default::default()
        })
        .map_err(|e| format!("news state: {e}"))
}

/// Dieselben Meldungen als RSS: `lib/fake_dav.py` liefert `<dav>/news/rss.xml` aus, damit ein
/// Feed-Abruf der **Hub** die geseedete Sprache nicht überschreibt.
pub(crate) fn write_rss(dav_root: &Path, language: SeedLanguage) -> Result<(), String> {
    let escape = |text: &str| {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let mut rss = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<rss version=\"2.0\"><channel>\n<title>{}</title><link>https://news.example.com/</link>\n",
        escape(FEED_TITLE.get(language)),
    );
    for news in NEWS {
        rss.push_str(&format!(
            "<item><title>{}</title><link>{}</link><guid>{}</guid><description>{}</description></item>\n",
            escape(news.title.get(language)),
            escape(news.link.get(language)),
            news.id,
            escape(news.excerpt.get(language)),
        ));
    }
    rss.push_str("</channel></rss>\n");
    let dir = dav_root.join("news");
    std::fs::create_dir_all(&dir).map_err(|e| format!("news dir: {e}"))?;
    std::fs::write(dir.join("rss.xml"), rss).map_err(|e| format!("write rss: {e}"))
}
