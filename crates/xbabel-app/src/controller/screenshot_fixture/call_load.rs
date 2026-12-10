//! The synthetic **Call** load of the dev fixtures (`XBABEL_SCREEN=call-load`), for
//! `scripts/dev/frame-budget.sh --call`: three cameras at 1280×720 and one screen share at
//! 1920×1080, 30 pictures per second each, as a moving pattern. The pictures go into the live
//! event channel of `main.rs` as `CallEvent::VideoReady`, the intake of a live **Call**, so
//! `flush_call_pictures` and the repaint see the real path. No camera, no file, no network.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use xbabel_core::{AccountId, CallEvent, VideoKey, VideoPicture};

use super::super::session_lifecycle::LiveTeamsEvent;

/// The **Participant**s with a camera on: Anna of the fixture chat and two more.
pub(super) const CAMERAS: [(&str, &str); 3] = [
    (super::chat::ANNA_ID, super::chat::ANNA_NAME),
    ("dev-fixture:person:ben-sample", "Ben Sample"),
    ("dev-fixture:person:clara-test", "Clara Test"),
];

const CAMERA_SIZE: (u32, u32) = (1280, 720);
const SCREEN_SIZE: (u32, u32) = (1920, 1080);
const PICTURE_EVERY: Duration = Duration::from_millis(33);
/// How far the pattern moves per picture, in bytes: 8 pixels.
const STEP_BYTES: usize = 8 * 4;

/// One stream: its key and one picture of the pattern, which each new picture shows shifted.
struct Stream {
    key: VideoKey,
    width: u32,
    height: u32,
    pattern: Vec<u8>,
}

impl Stream {
    fn new(key: VideoKey, (width, height): (u32, u32), tint: u8) -> Self {
        let mut pattern = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                pattern.extend_from_slice(&[(x % 256) as u8, (y % 256) as u8, tint, 255]);
            }
        }
        Self {
            key,
            width,
            height,
            pattern,
        }
    }

    /// The pattern rotated by `offset` bytes: two copies, no per-pixel work per picture.
    fn picture(&self, offset: usize) -> VideoPicture {
        let offset = offset % self.pattern.len();
        let mut bgra = Vec::with_capacity(self.pattern.len());
        bgra.extend_from_slice(&self.pattern[offset..]);
        bgra.extend_from_slice(&self.pattern[..offset]);
        VideoPicture {
            width: self.width,
            height: self.height,
            bgra,
        }
    }
}

/// Starts the load on its own OS thread. While `streaming` is set (the fixture **Call** is
/// connected) it sends one `VideoReady` with all four pictures every 33 ms. It ends when the
/// **Hub** drops the channel.
pub(super) fn start(
    account_id: AccountId,
    sender: tokio::sync::mpsc::UnboundedSender<LiveTeamsEvent>,
    streaming: Arc<AtomicBool>,
) {
    let spawned = std::thread::Builder::new()
        .name("xbabel-call-load".into())
        .spawn(move || {
            let mut streams: Vec<Stream> = CAMERAS
                .iter()
                .enumerate()
                .map(|(i, (id, _))| {
                    Stream::new(
                        VideoKey::Participant((*id).into()),
                        CAMERA_SIZE,
                        80 * i as u8,
                    )
                })
                .collect();
            streams.push(Stream::new(VideoKey::Screen, SCREEN_SIZE, 240));
            let mut offset = 0usize;
            loop {
                if streaming.load(Ordering::Relaxed) {
                    let frames = streams
                        .iter()
                        .map(|stream| (stream.key.clone(), stream.picture(offset)))
                        .collect();
                    let event = LiveTeamsEvent::Call {
                        account_id: account_id.clone(),
                        event: CallEvent::VideoReady(frames),
                    };
                    if sender.send(event).is_err() {
                        return;
                    }
                    offset = offset.wrapping_add(STEP_BYTES);
                } else if sender.is_closed() {
                    return;
                }
                std::thread::sleep(PICTURE_EVERY);
            }
        });
    if let Err(err) = spawned {
        eprintln!("xbabel-call-load: no load thread: {err}");
    }
}
