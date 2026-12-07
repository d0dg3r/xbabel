//! Read-only: every raw Org chatsvc conversation row (all pages) as JSON lines to $DUMP_PATH,
//! and with $FAVORITES_PATH the CSA Favorites folder ids, one per line (empty when the read
//! fails, as the Hub then counts nothing as pinned).
//! Used by `scripts/dev/teams-list-parity.sh`; see `docs/agents/teams-live-probes.md`.
use chatsvc::{ChatListing, Pins};
use session::{DEFAULT_ENDPOINT, Session};
use std::io::Write;

#[tokio::main]
async fn main() {
    let endpoint = std::env::var("CDP_ENDPOINT").unwrap_or_else(|_| DEFAULT_ENDPOINT.to_owned());
    let path = std::env::var("DUMP_PATH").expect("DUMP_PATH");
    let session = Session::connect(&endpoint).await.expect("browser");
    let listing = ChatListing::new(&session);
    let mut out = std::fs::File::create(&path).expect("dump file");
    let mut url = Some(listing.first_page_url(200));
    let (mut pages, mut rows) = (0, 0);
    while let Some(current) = url.take() {
        let page = listing.page(&current).await.expect("conversation page");
        for row in &page.conversations {
            writeln!(out, "{row}").expect("write");
            rows += 1;
        }
        pages += 1;
        if pages >= 100 {
            break;
        }
        url = page.next_url;
    }
    println!("{pages} page(s), {rows} row(s) -> {path}");
    if let Ok(path) = std::env::var("FAVORITES_PATH") {
        let favorites = match Pins::new(&session).pinned_chats().await {
            Ok(pinned) => pinned.chat_ids,
            Err(err) => {
                eprintln!("favorites folder not read: {err}");
                Vec::new()
            }
        };
        let mut out = std::fs::File::create(&path).expect("favorites file");
        for id in &favorites {
            writeln!(out, "{id}").expect("write");
        }
        println!("{} favorite(s) -> {path}", favorites.len());
    }
}
