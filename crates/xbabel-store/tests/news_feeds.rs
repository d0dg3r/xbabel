use xbabel_store::parse_news_feed_xml;

#[test]
fn parses_rss_2_feed_with_title_plain_text_excerpt_and_fallback_id() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0">
  <channel>
    <title>  Rust &amp; Systems News  </title>
    <link>https://example.com</link>
    <item>
      <guid>urn:rust:2026:1</guid>
      <title>Announcing Rust 1.90</title>
      <link>https://blog.rust-lang.org/2026/05/01/rust-1-90.html</link>
      <pubDate>Fri, 01 May 2026 12:30:00 +0000</pubDate>
      <description><![CDATA[<p>Hello <b>world</b> &amp; welcome!<br/>Line&nbsp;two.</p>]]></description>
    </item>
    <item>
      <title>No Guid Article</title>
      <link>https://example.com/no-guid</link>
      <pubDate>Thu, 30 Apr 2026 08:00:00 GMT</pubDate>
      <description>   </description>
    </item>
  </channel>
</rss>"#;

    let parsed = parse_news_feed_xml(xml).expect("parse RSS 2.0 feed");
    assert_eq!(parsed.title.as_deref(), Some("Rust & Systems News"));
    assert_eq!(parsed.items.len(), 2);

    let first = &parsed.items[0];
    assert_eq!(first.item_id, "urn:rust:2026:1");
    assert_eq!(first.title, "Announcing Rust 1.90");
    assert_eq!(
        first.link,
        "https://blog.rust-lang.org/2026/05/01/rust-1-90.html"
    );
    assert_eq!(first.published_epoch_secs, Some(1_777_638_600));
    assert_eq!(
        first.excerpt.as_deref(),
        Some("Hello world & welcome! Line two.")
    );

    let second = &parsed.items[1];
    assert_eq!(second.item_id, "https://example.com/no-guid");
    assert_eq!(second.title, "No Guid Article");
    assert_eq!(second.published_epoch_secs, Some(1_777_536_000));
    assert_eq!(second.excerpt, None);
}

#[test]
fn parses_atom_1_feed_with_alternate_link_summary_and_timestamp() {
    let xml = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Engineering Dispatch</title>
  <entry>
    <id>tag:example.com,2026:entry-1</id>
    <title>Zero-Copy Parsing</title>
    <link rel="self" href="https://example.com/api/entry-1" />
    <link rel="alternate" href="https://example.com/posts/zero-copy" />
    <published>2026-05-02T10:15:00Z</published>
    <summary type="html">&lt;div&gt;Fast &lt;em&gt;streaming&lt;/em&gt; XML &amp;amp; HTTP.&lt;/div&gt;</summary>
  </entry>
  <entry>
    <id>tag:example.com,2026:entry-2</id>
    <title>Fallback Updated Timestamp</title>
    <link href="https://example.com/posts/fallback" />
    <updated>2026-05-01T06:00:00+02:00</updated>
    <content type="text">Plain summary content.</content>
  </entry>
</feed>"#;

    let parsed = parse_news_feed_xml(xml).expect("parse Atom 1.0 feed");
    assert_eq!(parsed.title.as_deref(), Some("Engineering Dispatch"));
    assert_eq!(parsed.items.len(), 2);

    let first = &parsed.items[0];
    assert_eq!(first.item_id, "tag:example.com,2026:entry-1");
    assert_eq!(first.title, "Zero-Copy Parsing");
    assert_eq!(first.link, "https://example.com/posts/zero-copy");
    assert_eq!(first.published_epoch_secs, Some(1_777_716_900));
    assert_eq!(first.excerpt.as_deref(), Some("Fast streaming XML & HTTP."));

    let second = &parsed.items[1];
    assert_eq!(second.item_id, "tag:example.com,2026:entry-2");
    assert_eq!(second.link, "https://example.com/posts/fallback");
    assert_eq!(second.published_epoch_secs, Some(1_777_608_000));
    assert_eq!(second.excerpt.as_deref(), Some("Plain summary content."));
}

#[test]
fn fetches_feed_conditionally_and_handles_304_not_modified() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use xbabel_store::{NewsFetchOutcome, fetch_news_feed};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local feed server");
    let addr = listener.local_addr().expect("local addr");

    let rss_body = r#"<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel><title>Local Feed</title>
<item><guid>id-1</guid><title>Hello</title><link>https://example.com/1</link></item>
</channel></rss>"#;

    let server = std::thread::spawn(move || {
        // Request 1: return 200 OK with ETag & Last-Modified
        let (mut stream, _) = listener.accept().expect("accept req 1");
        let mut buf = [0u8; 2048];
        let _ = stream.read(&mut buf);
        let resp1 = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml\r\nETag: \"v1\"\r\nLast-Modified: Fri, 01 May 2026 12:00:00 GMT\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            rss_body.len(),
            rss_body
        );
        stream.write_all(resp1.as_bytes()).expect("write resp 1");
        drop(stream);

        // Request 2: verify conditional headers and return 304 Not Modified
        let (mut stream, _) = listener.accept().expect("accept req 2");
        let n = stream.read(&mut buf).expect("read req 2");
        let req2 = String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase();
        assert!(
            req2.contains("if-none-match: \"v1\""),
            "expected If-None-Match header in request 2, got:\n{req2}"
        );
        assert!(
            req2.contains("if-modified-since: fri, 01 may 2026 12:00:00 gmt"),
            "expected If-Modified-Since header in request 2, got:\n{req2}"
        );
        let resp2 = "HTTP/1.1 304 Not Modified\r\nETag: \"v1\"\r\nConnection: close\r\n\r\n";
        stream.write_all(resp2.as_bytes()).expect("write resp 2");
    });

    let url = format!("http://{addr}/feed.xml");
    let first = fetch_news_feed(&url, None, None).expect("first fetch");
    let (etag, last_modified) = match first {
        NewsFetchOutcome::Updated {
            feed,
            etag,
            last_modified,
        } => {
            assert_eq!(feed.title.as_deref(), Some("Local Feed"));
            assert_eq!(feed.items.len(), 1);
            assert_eq!(etag.as_deref(), Some("\"v1\""));
            assert_eq!(
                last_modified.as_deref(),
                Some("Fri, 01 May 2026 12:00:00 GMT")
            );
            (etag, last_modified)
        }
        other => panic!("expected Updated on first fetch, got {other:?}"),
    };

    let second = fetch_news_feed(&url, etag.as_deref(), last_modified.as_deref())
        .expect("conditional fetch");
    assert_eq!(
        second,
        NewsFetchOutcome::NotModified {
            etag: Some("\"v1\"".into()),
            last_modified: Some("Fri, 01 May 2026 12:00:00 GMT".into()),
        }
    );

    server.join().expect("server thread finished cleanly");
}

#[test]
fn sqlite_news_store_persists_items_and_preserves_read_state_across_resync() {
    use xbabel_store::{NewsItem, NewsStore, SqliteHubStore};

    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite");
    let initial = vec![
        NewsItem {
            feed_id: "nf-1".into(),
            item_id: "item-a".into(),
            title: "First Headline".into(),
            link: "https://example.com/a".into(),
            excerpt: Some("First summary".into()),
            published_epoch_secs: Some(1_777_000_100),
            fetched_epoch_secs: 1_777_000_200,
            read: false,
        },
        NewsItem {
            feed_id: "nf-1".into(),
            item_id: "item-b".into(),
            title: "Second Headline".into(),
            link: "https://example.com/b".into(),
            excerpt: None,
            published_epoch_secs: Some(1_777_000_300),
            fetched_epoch_secs: 1_777_000_400,
            read: false,
        },
    ];
    store
        .upsert_news_items("nf-1", &initial)
        .expect("upsert initial items");

    assert!(
        store
            .set_news_item_read("nf-1", "item-a", true)
            .expect("mark item-a read")
    );
    assert!(
        !store
            .set_news_item_read("nf-1", "missing", true)
            .expect("missing returns false")
    );

    // Re-sync with updated title/excerpt and read=false from the network payload:
    // SQLite must keep read=true for item-a.
    let resynced = vec![NewsItem {
        feed_id: "nf-1".into(),
        item_id: "item-a".into(),
        title: "First Headline (Updated)".into(),
        link: "https://example.com/a".into(),
        excerpt: Some("Updated summary".into()),
        published_epoch_secs: Some(1_777_000_100),
        fetched_epoch_secs: 1_777_000_900,
        read: false,
    }];
    store
        .upsert_news_items("nf-1", &resynced)
        .expect("re-sync items");

    let listed = store.list_news_items().expect("list items");
    assert_eq!(listed.len(), 2);
    // Ordered newest first: item-b (300) before item-a (100).
    assert_eq!(listed[0].item_id, "item-b");
    assert!(!listed[0].read);
    assert_eq!(listed[1].item_id, "item-a");
    assert_eq!(listed[1].title, "First Headline (Updated)");
    assert_eq!(listed[1].excerpt.as_deref(), Some("Updated summary"));
    assert!(listed[1].read);

    // Mark multiple read
    let updated = store
        .mark_news_items_read(&[("nf-1".into(), "item-b".into())])
        .expect("mark batch read");
    assert_eq!(updated, 1);
    let after_batch = store.list_news_items().expect("list after batch");
    assert!(after_batch.iter().all(|item| item.read));
}

#[test]
fn sqlite_news_store_retains_at_most_newest_50_items_per_feed() {
    use xbabel_store::{NewsItem, NewsStore, SqliteHubStore};

    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite");

    let feed_a_items: Vec<NewsItem> = (1..=65)
        .map(|idx| NewsItem {
            feed_id: "nf-a".into(),
            item_id: format!("a-{idx:03}"),
            title: format!("Article {idx}"),
            link: format!("https://example.com/a/{idx}"),
            excerpt: None,
            published_epoch_secs: Some(1_777_000_000 + idx),
            fetched_epoch_secs: 1_777_100_000,
            read: false,
        })
        .collect();
    let feed_b_items: Vec<NewsItem> = (1..=5)
        .map(|idx| NewsItem {
            feed_id: "nf-b".into(),
            item_id: format!("b-{idx:03}"),
            title: format!("Other {idx}"),
            link: format!("https://example.com/b/{idx}"),
            excerpt: None,
            published_epoch_secs: Some(1_777_000_000 + idx),
            fetched_epoch_secs: 1_777_100_000,
            read: false,
        })
        .collect();

    store
        .upsert_news_items("nf-a", &feed_a_items)
        .expect("upsert 65 items for feed A");
    store
        .upsert_news_items("nf-b", &feed_b_items)
        .expect("upsert 5 items for feed B");

    let all = store.list_news_items().expect("list all news items");
    let a_kept: Vec<&NewsItem> = all.iter().filter(|i| i.feed_id == "nf-a").collect();
    let b_kept: Vec<&NewsItem> = all.iter().filter(|i| i.feed_id == "nf-b").collect();

    assert_eq!(a_kept.len(), 50);
    assert_eq!(b_kept.len(), 5);
    assert_eq!(a_kept.first().unwrap().item_id, "a-065");
    assert_eq!(a_kept.last().unwrap().item_id, "a-016");
}

#[test]
fn sqlite_news_store_persists_feed_state_and_deletes_feed_data_on_removal() {
    use xbabel_store::{NewsFeedState, NewsItem, NewsStore, SqliteHubStore};

    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite");

    let state_a = NewsFeedState {
        feed_id: "nf-a".into(),
        etag: Some("\"etag-a\"".into()),
        last_modified: Some("Fri, 01 May 2026 12:00:00 GMT".into()),
        last_fetched_epoch_secs: Some(1_777_638_600),
        last_error: None,
    };
    let state_b = NewsFeedState {
        feed_id: "nf-b".into(),
        etag: None,
        last_modified: None,
        last_fetched_epoch_secs: Some(1_777_638_700),
        last_error: Some("NewsFeed HTTP error 503".into()),
    };
    store
        .upsert_news_feed_state(&state_a)
        .expect("upsert state_a");
    store
        .upsert_news_feed_state(&state_b)
        .expect("upsert state_b");

    assert_eq!(
        store.get_news_feed_state("nf-a").expect("get state_a"),
        Some(state_a.clone())
    );
    assert_eq!(
        store.list_news_feed_states().expect("list states"),
        vec![state_a, state_b.clone()]
    );

    store
        .upsert_news_items(
            "nf-a",
            &[NewsItem {
                feed_id: "nf-a".into(),
                item_id: "a-1".into(),
                title: "A1".into(),
                link: "https://example.com/a/1".into(),
                excerpt: None,
                published_epoch_secs: Some(1_777_000_001),
                fetched_epoch_secs: 1_777_000_010,
                read: false,
            }],
        )
        .expect("upsert a-1");
    store
        .upsert_news_items(
            "nf-b",
            &[NewsItem {
                feed_id: "nf-b".into(),
                item_id: "b-1".into(),
                title: "B1".into(),
                link: "https://example.com/b/1".into(),
                excerpt: None,
                published_epoch_secs: Some(1_777_000_002),
                fetched_epoch_secs: 1_777_000_010,
                read: false,
            }],
        )
        .expect("upsert b-1");

    store
        .delete_news_feed_data("nf-a")
        .expect("delete nf-a data");

    assert_eq!(
        store
            .get_news_feed_state("nf-a")
            .expect("get deleted state"),
        None
    );
    assert_eq!(
        store
            .list_news_feed_states()
            .expect("list remaining states"),
        vec![state_b]
    );
    let remaining_items = store.list_news_items().expect("list remaining items");
    assert_eq!(remaining_items.len(), 1);
    assert_eq!(remaining_items[0].feed_id, "nf-b");
}
