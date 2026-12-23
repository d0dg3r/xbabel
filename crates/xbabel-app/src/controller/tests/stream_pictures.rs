//! Pictures of the stream through the **Hub** view: fetch, check off the UI side, release, and
//! fetch again (hub-upstream-ui-ports ticket 05).

use super::*;
use crate::XbabelHubView;
use crate::ui_calendar::{ChatMediaItem, StreamPictures};
use crate::ui_settings::connect_form_tests::shell;
use gpui::{TestAppContext, VisualTestContext};
use gpui_kit::Entity;
use std::collections::HashSet;

const ADA: &str = "19:ada@unq.gbl.spaces";
const GRACE: &str = "19:grace@unq.gbl.spaces";
const GOOD: &str = "https://pictures.example/good.png";
const OTHER: &str = "https://pictures.example/other.png";
const CRAFTED: &str = "https://pictures.example/crafted.png";
const LOST: &str = "https://pictures.example/lost.png";

/// An address and what its download gave.
type Fetched = (String, Result<Vec<u8>, String>);

/// Fetches an address once until it is told to forget it, as the Teams **Provider**s do.
struct PictureChat {
    account_id: AccountId,
    ada_shows: &'static str,
    started: Mutex<HashSet<String>>,
    asked: Arc<Mutex<Vec<String>>>,
    fetched: Mutex<Vec<Fetched>>,
}

fn png() -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgba8(20, 10)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .expect("encode");
    bytes.into_inner()
}

impl ChatProvider for PictureChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok([(ADA, "Ada Lovelace"), (GRACE, "Grace Hopper")]
            .map(|(id, title)| {
                archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    id,
                    title,
                    ConversationKind::Direct,
                )
            })
            .to_vec())
    }
    fn latest_messages(&self, id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let url = if id == ADA { self.ada_shows } else { OTHER };
        let mut line = ChatLine::plain("m1", "look");
        line.parts = vec![xbabel_core::MessagePart::Image {
            url: url.into(),
            alt: "chart".into(),
        }];
        Ok(vec![line])
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn begin_media_fetch(&self, url: &str) -> bool {
        if !self.started.lock().unwrap().insert(url.into()) {
            return false;
        }
        self.asked.lock().unwrap().push(url.into());
        let answer = match url {
            LOST => Err("404".to_owned()),
            CRAFTED => Ok(b"\x89PNG\r\n\x1a\nbroken".to_vec()),
            _ => Ok(png()),
        };
        self.fetched.lock().unwrap().push((url.into(), answer));
        true
    }
    fn forget_media(&self, url: &str) {
        self.started.lock().unwrap().remove(url);
    }
    fn take_fetched_media(&self) -> Vec<Fetched> {
        std::mem::take(&mut self.fetched.lock().unwrap())
    }
}

/// The **Hub** with Ada's **Conversation** open, which shows `ada_shows`; and the log of fetches.
fn hub(ada_shows: &'static str) -> (HubController, Arc<Mutex<Vec<String>>>) {
    let asked = Arc::<Mutex<Vec<String>>>::default();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(
        PictureChat {
            account_id: AccountId("teams-org".into()),
            ada_shows,
            started: Mutex::default(),
            asked: Arc::clone(&asked),
            fetched: Mutex::default(),
        },
    )));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    open(&mut hub, ADA);
    (hub, asked)
}

fn open(hub: &mut HubController, id: &str) {
    hub.open_conversation(id).expect("open");
    hub.settle_open_history();
}

fn tick(view: &Entity<XbabelHubView>, window: &mut VisualTestContext) {
    view.update(window, |view, cx| view.hub_tick(1, cx));
    window.run_until_parked();
}

fn is_ready(view: &XbabelHubView, url: &str) -> bool {
    matches!(view.chat_media.get(url), Some(ChatMediaItem::Ready(_)))
}

#[test]
fn a_refused_picture_shows_the_mark_of_a_failed_download() {
    for url in [LOST, CRAFTED] {
        let mut app = TestAppContext::single();
        let (view, window) = shell(&mut app, hub(url).0);
        assert!(window.debug_bounds("stream-picture-failed").is_none());
        tick(&view, window);
        assert!(
            window.debug_bounds("stream-picture-failed").is_some(),
            "{url}"
        );
        assert!(window.debug_bounds("stream-picture").is_none(), "{url}");
    }
}

#[test]
fn the_tick_does_not_wait_for_the_check_of_a_picture() {
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub(GOOD).0);
    view.update(window, |view, cx| {
        view.hub_tick(1, cx);
        assert!(view.chat_media.get(GOOD).is_none(), "prepared on the tick");
    });
    window.run_until_parked();
    view.update(window, |view, _| assert!(is_ready(view, GOOD)));
    assert!(window.debug_bounds("stream-picture").is_some());
}

#[test]
fn a_released_picture_is_fetched_again_when_its_conversation_opens() {
    let (hub, asked) = hub(GOOD);
    let mut app = TestAppContext::single();
    let (view, window) = shell(&mut app, hub);
    view.update(window, |view, _| {
        view.chat_media = StreamPictures::with_budget(1);
    });
    tick(&view, window);
    tick(&view, window);
    view.update(window, |view, _| {
        assert!(is_ready(view, GOOD), "the open Conversation keeps it");
        open(&mut view.hub, GRACE);
    });
    tick(&view, window);
    view.update(window, |view, _| {
        assert!(view.chat_media.get(GOOD).is_none());
        assert!(is_ready(view, OTHER));
        open(&mut view.hub, ADA);
    });
    tick(&view, window);
    view.update(window, |view, _| assert!(is_ready(view, GOOD)));
    assert_eq!(*asked.lock().unwrap(), [GOOD, OTHER, GOOD]);
}

#[test]
fn a_failed_picture_is_not_fetched_again_on_every_tick() {
    for url in [LOST, CRAFTED] {
        let (hub, asked) = hub(url);
        let mut app = TestAppContext::single();
        let (view, window) = shell(&mut app, hub);
        view.update(window, |view, _| {
            view.chat_media = StreamPictures::with_budget(1);
        });
        for _ in 0..5 {
            tick(&view, window);
        }
        assert_eq!(*asked.lock().unwrap(), [url]);
    }
}

#[test]
fn a_picture_that_finishes_loading_keeps_the_newest_message_in_view() {
    use super::stream_scroll::{Stream, messages};
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub(GOOD).0);
    stream.lines(|lines| {
        lines.splice(0..0, messages(0, 60));
        lines.extend(messages(60, 61));
    });
    let before = stream.message(59);
    tick(&stream.view, stream.window);
    assert!(stream.window.debug_bounds("stream-picture").is_some());
    assert_ne!(stream.message(59), before, "the picture took its place");
    assert!(stream.shows(60));
}
