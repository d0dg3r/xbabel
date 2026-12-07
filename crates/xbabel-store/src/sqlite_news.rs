//! SQLite persistence for **NewsItem**s and per-**NewsFeed** sync state (outside **HubBackup**).

use crate::{NEWS_ITEMS_PER_FEED_CAP, NewsStore, SqliteHubStore, StoreError};
use rusqlite::{OptionalExtension, params};
use xbabel_core::{NewsFeedState, NewsItem};

impl SqliteHubStore {
    pub(crate) fn init_news_schema(&self) -> Result<(), StoreError> {
        self.conn
            .execute_batch(
                "
                CREATE TABLE IF NOT EXISTS news_items (
                    feed_id TEXT NOT NULL,
                    item_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    link TEXT NOT NULL,
                    excerpt TEXT,
                    published_epoch_secs INTEGER,
                    fetched_epoch_secs INTEGER NOT NULL,
                    read INTEGER NOT NULL DEFAULT 0,
                    PRIMARY KEY (feed_id, item_id)
                );
                CREATE INDEX IF NOT EXISTS idx_news_items_feed_published
                    ON news_items (feed_id, published_epoch_secs DESC, fetched_epoch_secs DESC);
                CREATE TABLE IF NOT EXISTS news_feed_state (
                    feed_id TEXT PRIMARY KEY,
                    etag TEXT,
                    last_modified TEXT,
                    last_fetched_epoch_secs INTEGER,
                    last_error TEXT
                );
                ",
            )
            .map_err(|err| StoreError::new(format!("init news schema failed: {err}")))
    }
}

impl NewsStore for SqliteHubStore {
    fn upsert_news_items(&mut self, feed_id: &str, items: &[NewsItem]) -> Result<(), StoreError> {
        let tx = self
            .conn
            .transaction()
            .map_err(|err| StoreError::new(format!("begin news upsert tx failed: {err}")))?;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO news_items (
                        feed_id, item_id, title, link, excerpt,
                        published_epoch_secs, fetched_epoch_secs, read
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                    ON CONFLICT(feed_id, item_id) DO UPDATE SET
                        title = excluded.title,
                        link = excluded.link,
                        excerpt = excluded.excerpt,
                        published_epoch_secs = excluded.published_epoch_secs,
                        fetched_epoch_secs = excluded.fetched_epoch_secs",
                )
                .map_err(|err| {
                    StoreError::new(format!("prepare upsert news item failed: {err}"))
                })?;
            for item in items {
                stmt.execute(params![
                    feed_id,
                    item.item_id,
                    item.title,
                    item.link,
                    item.excerpt,
                    item.published_epoch_secs,
                    item.fetched_epoch_secs,
                    i64::from(item.read),
                ])
                .map_err(|err| StoreError::new(format!("upsert news item failed: {err}")))?;
            }
        }
        tx.execute(
            "DELETE FROM news_items
             WHERE feed_id = ?1
               AND item_id NOT IN (
                   SELECT item_id FROM news_items
                   WHERE feed_id = ?1
                   ORDER BY COALESCE(published_epoch_secs, fetched_epoch_secs) DESC,
                            fetched_epoch_secs DESC,
                            item_id DESC
                   LIMIT ?2
               )",
            params![feed_id, NEWS_ITEMS_PER_FEED_CAP as i64],
        )
        .map_err(|err| StoreError::new(format!("prune news items failed: {err}")))?;
        tx.commit()
            .map_err(|err| StoreError::new(format!("commit news upsert tx failed: {err}")))?;
        Ok(())
    }

    fn list_news_items(&self) -> Result<Vec<NewsItem>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT feed_id, item_id, title, link, excerpt,
                        published_epoch_secs, fetched_epoch_secs, read
                 FROM news_items
                 ORDER BY COALESCE(published_epoch_secs, fetched_epoch_secs) DESC,
                          fetched_epoch_secs DESC,
                          item_id DESC",
            )
            .map_err(|err| StoreError::new(format!("prepare list news items failed: {err}")))?;
        let rows = stmt
            .query_map([], |row| {
                let read_int: i64 = row.get(7)?;
                Ok(NewsItem {
                    feed_id: row.get(0)?,
                    item_id: row.get(1)?,
                    title: row.get(2)?,
                    link: row.get(3)?,
                    excerpt: row.get(4)?,
                    published_epoch_secs: row.get(5)?,
                    fetched_epoch_secs: row.get(6)?,
                    read: read_int != 0,
                })
            })
            .map_err(|err| StoreError::new(format!("query news items failed: {err}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|err| StoreError::new(format!("collect news items failed: {err}")))
    }

    fn set_news_item_read(
        &mut self,
        feed_id: &str,
        item_id: &str,
        read: bool,
    ) -> Result<bool, StoreError> {
        let changed = self
            .conn
            .execute(
                "UPDATE news_items SET read = ?1 WHERE feed_id = ?2 AND item_id = ?3",
                params![i64::from(read), feed_id, item_id],
            )
            .map_err(|err| StoreError::new(format!("set news item read failed: {err}")))?;
        Ok(changed > 0)
    }

    fn mark_news_items_read(&mut self, keys: &[(String, String)]) -> Result<usize, StoreError> {
        if keys.is_empty() {
            return Ok(0);
        }
        let tx = self
            .conn
            .transaction()
            .map_err(|err| StoreError::new(format!("begin mark news read tx failed: {err}")))?;
        let mut total = 0usize;
        {
            let mut stmt = tx
                .prepare("UPDATE news_items SET read = 1 WHERE feed_id = ?1 AND item_id = ?2")
                .map_err(|err| StoreError::new(format!("prepare mark news read failed: {err}")))?;
            for (feed_id, item_id) in keys {
                total += stmt
                    .execute(params![feed_id, item_id])
                    .map_err(|err| StoreError::new(format!("mark news read failed: {err}")))?;
            }
        }
        tx.commit()
            .map_err(|err| StoreError::new(format!("commit mark news read tx failed: {err}")))?;
        Ok(total)
    }

    fn delete_news_feed_data(&mut self, feed_id: &str) -> Result<(), StoreError> {
        let tx = self
            .conn
            .transaction()
            .map_err(|err| StoreError::new(format!("begin delete news feed tx failed: {err}")))?;
        tx.execute(
            "DELETE FROM news_items WHERE feed_id = ?1",
            params![feed_id],
        )
        .map_err(|err| StoreError::new(format!("delete news items failed: {err}")))?;
        tx.execute(
            "DELETE FROM news_feed_state WHERE feed_id = ?1",
            params![feed_id],
        )
        .map_err(|err| StoreError::new(format!("delete news feed state failed: {err}")))?;
        tx.commit()
            .map_err(|err| StoreError::new(format!("commit delete news feed tx failed: {err}")))
    }

    fn upsert_news_feed_state(&mut self, state: &NewsFeedState) -> Result<(), StoreError> {
        self.conn
            .execute(
                "INSERT INTO news_feed_state (
                    feed_id, etag, last_modified, last_fetched_epoch_secs, last_error
                ) VALUES (?1, ?2, ?3, ?4, ?5)
                ON CONFLICT(feed_id) DO UPDATE SET
                    etag = excluded.etag,
                    last_modified = excluded.last_modified,
                    last_fetched_epoch_secs = excluded.last_fetched_epoch_secs,
                    last_error = excluded.last_error",
                params![
                    state.feed_id,
                    state.etag,
                    state.last_modified,
                    state.last_fetched_epoch_secs,
                    state.last_error,
                ],
            )
            .map_err(|err| StoreError::new(format!("upsert news feed state failed: {err}")))?;
        Ok(())
    }

    fn get_news_feed_state(&self, feed_id: &str) -> Result<Option<NewsFeedState>, StoreError> {
        self.conn
            .query_row(
                "SELECT feed_id, etag, last_modified, last_fetched_epoch_secs, last_error
                 FROM news_feed_state
                 WHERE feed_id = ?1",
                params![feed_id],
                row_to_news_feed_state,
            )
            .optional()
            .map_err(|err| StoreError::new(format!("get news feed state failed: {err}")))
    }

    fn list_news_feed_states(&self) -> Result<Vec<NewsFeedState>, StoreError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT feed_id, etag, last_modified, last_fetched_epoch_secs, last_error
                 FROM news_feed_state
                 ORDER BY feed_id ASC",
            )
            .map_err(|err| {
                StoreError::new(format!("prepare list news feed states failed: {err}"))
            })?;
        let rows = stmt
            .query_map([], row_to_news_feed_state)
            .map_err(|err| StoreError::new(format!("query news feed states failed: {err}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|err| StoreError::new(format!("collect news feed states failed: {err}")))
    }
}

fn row_to_news_feed_state(row: &rusqlite::Row<'_>) -> rusqlite::Result<NewsFeedState> {
    Ok(NewsFeedState {
        feed_id: row.get(0)?,
        etag: row.get(1)?,
        last_modified: row.get(2)?,
        last_fetched_epoch_secs: row.get(3)?,
        last_error: row.get(4)?,
    })
}
