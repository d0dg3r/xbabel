use std::time::{Duration, UNIX_EPOCH};
use tempfile::TempDir;
use xbabel_store::{AvatarCache, AvatarLookup};

#[test]
fn stores_image_and_hits_within_positive_ttl() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    assert_eq!(cache.lookup("acct-1:person:alice", t0), AvatarLookup::Miss);

    let bytes = b"\x89PNG\r\n\x1a\nfake-png";
    let path = cache
        .store("acct-1:person:alice", bytes, "image/png", t0)
        .expect("store png");

    assert_eq!(path.extension().and_then(|e| e.to_str()), Some("png"));
    assert_eq!(std::fs::read(&path).expect("read cached"), bytes);
    assert_eq!(
        cache.lookup("acct-1:person:alice", t0 + Duration::from_secs(60)),
        AvatarLookup::Hit(path)
    );
}

#[test]
fn positive_cache_expires_after_seven_days() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let seven_days = Duration::from_secs(7 * 24 * 60 * 60);

    let path = cache
        .store("acct-1:person:bob", b"img", "image/png", t0)
        .expect("store");

    assert_eq!(
        cache.lookup(
            "acct-1:person:bob",
            t0 + seven_days - Duration::from_secs(1)
        ),
        AvatarLookup::Hit(path)
    );
    assert_eq!(
        cache.lookup("acct-1:person:bob", t0 + seven_days),
        AvatarLookup::Miss
    );
}

#[test]
fn negative_cache_hits_for_24_hours_then_expires() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    let one_day = Duration::from_secs(24 * 60 * 60);

    cache
        .mark_missing("acct-1:person:ghost", t0)
        .expect("mark missing");

    assert_eq!(
        cache.lookup("acct-1:person:ghost", t0),
        AvatarLookup::NegativeHit
    );
    assert_eq!(
        cache.lookup("acct-1:person:ghost", t0 + one_day - Duration::from_secs(1)),
        AvatarLookup::NegativeHit
    );
    assert_eq!(
        cache.lookup("acct-1:person:ghost", t0 + one_day),
        AvatarLookup::Miss
    );
}

#[test]
fn clear_missing_allows_immediate_retry() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    cache
        .mark_missing("acct-1:person:retry", t0)
        .expect("mark missing");
    assert_eq!(
        cache.lookup("acct-1:person:retry", t0),
        AvatarLookup::NegativeHit
    );

    cache
        .clear_missing("acct-1:person:retry")
        .expect("clear missing");
    assert_eq!(cache.lookup("acct-1:person:retry", t0), AvatarLookup::Miss);

    // Clearing an absent marker is idempotent.
    cache
        .clear_missing("acct-1:person:never-marked")
        .expect("clear absent");
}

#[test]
fn store_clears_previous_negative_marker() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    cache
        .mark_missing("acct-1:channel:eng", t0)
        .expect("mark missing");
    assert_eq!(
        cache.lookup("acct-1:channel:eng", t0),
        AvatarLookup::NegativeHit
    );

    let path = cache
        .store("acct-1:channel:eng", b"jpeg-bytes", "image/jpeg", t0)
        .expect("store jpeg");
    assert_eq!(path.extension().and_then(|e| e.to_str()), Some("jpg"));
    assert_eq!(
        cache.lookup("acct-1:channel:eng", t0),
        AvatarLookup::Hit(path)
    );

    // Verify no `.missing` file remains on disk.
    let has_missing_file = std::fs::read_dir(tmp.path().join("avatars"))
        .expect("read dir")
        .filter_map(Result::ok)
        .any(|entry| entry.path().extension().and_then(|e| e.to_str()) == Some("missing"));
    assert!(
        !has_missing_file,
        "store must remove previous .missing marker"
    );
}

#[test]
fn store_replaces_older_extension_for_same_key() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let png_path = cache
        .store("acct-1:team:core", b"png-bytes", "image/png", t0)
        .expect("store png");
    assert!(png_path.is_file());

    let webp_path = cache
        .store(
            "acct-1:team:core",
            b"webp-bytes",
            "image/webp; charset=binary",
            t0 + Duration::from_secs(10),
        )
        .expect("store webp");

    assert_eq!(webp_path.extension().and_then(|e| e.to_str()), Some("webp"));
    assert!(webp_path.is_file());
    assert!(!png_path.exists(), "older extension file must be removed");
    assert_eq!(
        cache.lookup("acct-1:team:core", t0 + Duration::from_secs(20)),
        AvatarLookup::Hit(webp_path)
    );
}

#[test]
fn default_dir_ends_with_xbabel_avatars() {
    let dir = AvatarCache::default_dir().expect("resolve default avatar cache dir");
    assert_eq!(dir.file_name().and_then(|n| n.to_str()), Some("avatars"));
    assert_eq!(
        dir.parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str()),
        Some("xbabel")
    );
    let cache = AvatarCache::open_default().expect("open default avatar cache");
    assert_eq!(cache.dir(), dir.as_path());
}

#[test]
fn sqlite_persists_channel_team_id_across_reopen() {
    use xbabel_core::{AccountId, ChannelSummary};
    use xbabel_store::{HubStore, SqliteHubStore};

    let tmp = TempDir::new().expect("temp dir");
    let db = tmp.path().join("hub.sqlite");
    {
        let mut store = SqliteHubStore::open(&db).expect("open sqlite");
        store
            .upsert_channel(&ChannelSummary {
                id: "19:general@thread.tacv2".into(),
                account_id: AccountId("teams:org:4".into()),
                title: "Engineering · General".into(),
                unread_count: 1,
                latest_line: "hi".into(),
                team_id: Some("11111111-2222-3333-4444-555555555555".into()),
                image: None,
            })
            .expect("upsert channel");
    }
    let reopened = SqliteHubStore::open(&db).expect("reopen sqlite");
    let channels = reopened.list_channels().expect("list channels");
    assert_eq!(channels.len(), 1);
    assert_eq!(
        channels[0].team_id.as_deref(),
        Some("11111111-2222-3333-4444-555555555555")
    );
}

#[test]
fn legacy_unversioned_missing_marker_is_treated_as_miss() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    // Create a marker via mark_missing so we locate the exact .missing path, then
    // overwrite it with the pre-v2 unversioned timestamp-only format.
    cache
        .mark_missing("teams-org:user:legacy-oid", t0)
        .expect("mark missing");
    let missing_file = std::fs::read_dir(cache.dir())
        .expect("read dir")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.extension().and_then(|e| e.to_str()) == Some("missing"))
        .expect("missing marker file");
    std::fs::write(&missing_file, format!("{}\n", 1_700_000_000u64))
        .expect("write legacy unversioned marker");

    assert_eq!(
        cache.lookup("teams-org:user:legacy-oid", t0 + Duration::from_secs(60)),
        AvatarLookup::Miss,
        "legacy unversioned .missing markers must be treated as Miss so upgraded fetchers retry"
    );
}

#[test]
fn clear_all_missing_removes_only_negative_markers_and_keeps_images() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = AvatarCache::new(tmp.path().join("avatars"));
    let t0 = UNIX_EPOCH + Duration::from_secs(1_700_000_000);

    let img_path = cache
        .store("teams-org:team:keep", b"png-bytes", "image/png", t0)
        .expect("store image");
    cache
        .mark_missing("teams-org:user:a", t0)
        .expect("mark missing a");
    cache
        .mark_missing("teams-org:user:b", t0)
        .expect("mark missing b");

    cache.clear_all_missing().expect("clear all missing");

    assert_eq!(
        cache.lookup("teams-org:team:keep", t0),
        AvatarLookup::Hit(img_path)
    );
    assert_eq!(cache.lookup("teams-org:user:a", t0), AvatarLookup::Miss);
    assert_eq!(cache.lookup("teams-org:user:b", t0), AvatarLookup::Miss);
}
