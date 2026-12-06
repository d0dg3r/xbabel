//! [DEBUG-census] throwaway: run the app's Org attach path against a live CDP port. Prints counts only.
use xbabel_core::{AccountId, ChatProvider};
use xbabel_teams::TeamsAccountKind;
use xbabel_teams::library_sessions::TeamsLibrarySession;
use xbabel_teams::org_chat::{TeamsOrgLibraryChat, resolve_org_search_identity};

fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .expect("port");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    rt.block_on(async move {
        let lib = match TeamsLibrarySession::connect_cdp(
            AccountId("teams:org:4".into()),
            TeamsAccountKind::Org,
            port,
        )
        .await
        {
            Ok(lib) => lib,
            Err(err) => return println!("[DEBUG-census] connect failed: {err}"),
        };
        let (identity, name) = match resolve_org_search_identity(lib.session()).await {
            Ok(found) => found,
            Err(err) => return println!("[DEBUG-census] identity failed: {}", err.message),
        };
        println!("[DEBUG-census] identity ok");
        let chat = match TeamsOrgLibraryChat::attach_live_session(
            lib.session().clone(),
            AccountId("teams:org:4".into()),
            identity,
            name,
        )
        .await
        {
            Ok(chat) => chat,
            Err(err) => return println!("[DEBUG-census] attach failed: {}", err.message),
        };
        let rows = chat.list_conversations().unwrap_or_default();
        println!(
            "[DEBUG-census] page 1 conversations: {}, page 2 exists: {}",
            rows.len(),
            chat.has_older_conversations(),
        );
        println!(
            "[DEBUG-census] page 1 with activity time: {}",
            rows.iter()
                .filter(|row| chat.latest_message_epoch_secs(&row.id).is_some())
                .count()
        );
        for row in rows.iter().take(12) {
            let opened = chat.latest_messages(&row.id);
            println!(
                "[DEBUG-census] kind {:?} titled {} preview-is-markup {} -> {}",
                row.kind,
                !row.title.is_empty(),
                row.latest_line.trim_start().starts_with('<'),
                match opened {
                    Ok(lines) => format!(
                        "{} lines, {} with text",
                        lines.len(),
                        lines.iter().filter(|l| !l.body.trim().is_empty()).count()
                    ),
                    Err(err) => format!("error: {}", err.message),
                }
            );
        }
    });
}
