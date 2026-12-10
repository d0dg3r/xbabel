//! Verlauf und Feeds: **Call**-Verlauf (Teams und SIP) und der NewsFeed «Beispiel-News».

use chrono::Local;
use xbabel_core::domain::ContextKind;
use xbabel_core::news::{NewsFeedState, NewsItem};
use xbabel_store::{CallHistoryRecord, HubStore, NewsStore, SqliteHubStore};

use crate::fixtures::{SIP, TEAMS, account};

const HOUR: i64 = 3600;

pub(crate) fn seed_calls(store: &mut SqliteHubStore) -> Result<(), String> {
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
            row(TEAMS, true, false, "Anna Beispiel", 26 * HOUR, 720),
            row(TEAMS, false, true, "David Probst", 5 * HOUR, 0),
            row(SIP, false, false, "+41 79 000 00 02", 3 * HOUR, 240),
            row(TEAMS, false, true, "Clara Exempel", HOUR, 0),
        ])
        .map_err(|e| format!("calls: {e}"))
}

/// Drei ungelesene Meldungen; dieselben liefert `lib/fake_dav.py` als RSS aus.
pub(crate) fn seed_news(store: &mut SqliteHubStore) -> Result<(), String> {
    let now = Local::now().timestamp();
    let items: Vec<NewsItem> = [
        (
            "seed-news-1",
            "Neue Kaffeemaschine im 3. Stock",
            "https://news.example.com/kaffee",
            "Ab Montag gibt es endlich wieder Espresso.",
            2,
        ),
        (
            "seed-news-2",
            "Release 2.4 ist ausgerollt",
            "https://news.example.com/release-24",
            "Alle Teams arbeiten ab heute auf der neuen Version.",
            20,
        ),
        (
            "seed-news-3",
            "Weihnachtsessen: Anmeldung offen",
            "https://news.example.com/weihnachtsessen",
            "Bitte bis Freitag eintragen.",
            50,
        ),
    ]
    .into_iter()
    .map(|(id, title, link, excerpt, hours)| NewsItem {
        feed_id: "seed-feed-1".into(),
        item_id: id.into(),
        title: title.into(),
        link: link.into(),
        excerpt: Some(excerpt.into()),
        published_epoch_secs: Some(now - hours * HOUR),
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
