//! GPUI RenderImage lifecycle for active Call video and screen-share frames.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::{App, RenderImage};
use image::{Frame, RgbaImage};
use xbabel_core::{VideoKey, VideoPicture};

const STALE_AFTER: Duration = Duration::from_millis(2500);

/// Drop seam so headless tests can verify `cx.drop_image` calls without a GPUI window.
pub(crate) trait ImageDropHook {
    fn drop_image(&mut self, image: Arc<RenderImage>);
}

#[allow(dead_code)]
pub(crate) struct GpuiAppImageDrop<'a>(pub(crate) &'a mut App);

impl ImageDropHook for GpuiAppImageDrop<'_> {
    fn drop_image(&mut self, image: Arc<RenderImage>) {
        self.0.drop_image(image, None);
    }
}

struct Shown {
    image: Arc<RenderImage>,
    updated: Instant,
}

#[derive(Default)]
pub(crate) struct CallPictures {
    shown: HashMap<VideoKey, Shown>,
}

fn render_image(picture: VideoPicture) -> Option<Arc<RenderImage>> {
    if picture.width == 0 || picture.height == 0 {
        return None;
    }
    let bytes = RgbaImage::from_raw(picture.width, picture.height, picture.bgra)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(bytes)])))
}

impl CallPictures {
    pub(crate) fn apply_frames(
        &mut self,
        frames: impl IntoIterator<Item = (VideoKey, VideoPicture)>,
        now: Instant,
        drop_hook: &mut impl ImageDropHook,
    ) {
        for (key, picture) in frames {
            let Some(image) = render_image(picture) else {
                continue;
            };
            if let Some(previous) = self.shown.insert(
                key,
                Shown {
                    image,
                    updated: now,
                },
            ) {
                drop_hook.drop_image(previous.image);
            }
        }
    }

    pub(crate) fn live(&self, key: &VideoKey, now: Instant) -> Option<Arc<RenderImage>> {
        self.shown
            .get(key)
            .filter(|shown| {
                matches!(key, VideoKey::Screen | VideoKey::LocalScreen)
                    || now.saturating_duration_since(shown.updated) < STALE_AFTER
            })
            .map(|shown| shown.image.clone())
    }

    pub(crate) fn forget(&mut self, key: &VideoKey, drop_hook: &mut impl ImageDropHook) {
        if let Some(previous) = self.shown.remove(key) {
            drop_hook.drop_image(previous.image);
        }
    }

    pub(crate) fn clear(&mut self, drop_hook: &mut impl ImageDropHook) {
        for (_, previous) in self.shown.drain() {
            drop_hook.drop_image(previous.image);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    use xbabel_core::{VideoKey, VideoPicture};

    #[derive(Default)]
    struct RecordingDropHook {
        dropped: Vec<Arc<gpui_kit::RenderImage>>,
    }

    impl ImageDropHook for RecordingDropHook {
        fn drop_image(&mut self, image: Arc<gpui_kit::RenderImage>) {
            self.dropped.push(image);
        }
    }

    fn bgra_frame(width: u32, height: u32, blue: u8) -> VideoPicture {
        let pixel = [blue, 128, 200, 255];
        VideoPicture {
            width,
            height,
            bgra: pixel
                .iter()
                .copied()
                .cycle()
                .take((width * height * 4) as usize)
                .collect(),
        }
    }

    #[test]
    fn call_pictures_drops_superseded_frame_when_new_frame_arrives() {
        let mut pictures = CallPictures::default();
        let mut drops = RecordingDropHook::default();
        let key = VideoKey::Participant("8:orgid:ada".into());
        let t0 = Instant::now();

        pictures.apply_frames(vec![(key.clone(), bgra_frame(4, 2, 10))], t0, &mut drops);
        let first = pictures.live(&key, t0).expect("first frame live");
        assert!(drops.dropped.is_empty());

        let t1 = t0 + Duration::from_millis(33);
        pictures.apply_frames(vec![(key.clone(), bgra_frame(4, 2, 20))], t1, &mut drops);
        let second = pictures.live(&key, t1).expect("second frame live");
        assert!(!Arc::ptr_eq(&first, &second));
        assert_eq!(drops.dropped.len(), 1);
        assert!(Arc::ptr_eq(&drops.dropped[0], &first));
    }

    #[test]
    fn call_pictures_drops_images_on_forget_and_clear() {
        let mut pictures = CallPictures::default();
        let mut drops = RecordingDropHook::default();
        let peer_key = VideoKey::Participant("8:orgid:ada".into());
        let local_key = VideoKey::LocalCamera;
        let screen_key = VideoKey::Screen;
        let t0 = Instant::now();

        pictures.apply_frames(
            vec![
                (peer_key.clone(), bgra_frame(4, 2, 10)),
                (local_key.clone(), bgra_frame(2, 2, 20)),
                (screen_key.clone(), bgra_frame(8, 4, 30)),
            ],
            t0,
            &mut drops,
        );
        let peer_img = pictures.live(&peer_key, t0).expect("peer live");
        let local_img = pictures.live(&local_key, t0).expect("local live");
        let screen_img = pictures.live(&screen_key, t0).expect("screen live");

        pictures.forget(&peer_key, &mut drops);
        assert!(pictures.live(&peer_key, t0).is_none());
        assert_eq!(drops.dropped.len(), 1);
        assert!(Arc::ptr_eq(&drops.dropped[0], &peer_img));

        pictures.clear(&mut drops);
        assert!(pictures.live(&local_key, t0).is_none());
        assert!(pictures.live(&screen_key, t0).is_none());
        assert_eq!(drops.dropped.len(), 3);
        assert!(drops.dropped.iter().any(|img| Arc::ptr_eq(img, &local_img)));
        assert!(
            drops
                .dropped
                .iter()
                .any(|img| Arc::ptr_eq(img, &screen_img))
        );
    }

    #[test]
    fn call_pictures_expires_camera_frames_after_two_and_half_seconds_while_keeping_screen() {
        let mut pictures = CallPictures::default();
        let mut drops = RecordingDropHook::default();
        let peer_key = VideoKey::Participant("8:orgid:ada".into());
        let local_key = VideoKey::LocalCamera;
        let screen_key = VideoKey::Screen;
        let t0 = Instant::now();

        pictures.apply_frames(
            vec![
                (peer_key.clone(), bgra_frame(4, 2, 10)),
                (local_key.clone(), bgra_frame(2, 2, 20)),
                (screen_key.clone(), bgra_frame(8, 4, 30)),
            ],
            t0,
            &mut drops,
        );

        let before_expiry = t0 + Duration::from_millis(2499);
        assert!(pictures.live(&peer_key, before_expiry).is_some());
        assert!(pictures.live(&local_key, before_expiry).is_some());
        assert!(pictures.live(&screen_key, before_expiry).is_some());

        let after_expiry = t0 + Duration::from_millis(2500);
        assert!(pictures.live(&peer_key, after_expiry).is_none());
        assert!(pictures.live(&local_key, after_expiry).is_none());
        assert!(pictures.live(&screen_key, after_expiry).is_some());
        assert!(
            pictures
                .live(&screen_key, t0 + Duration::from_secs(60))
                .is_some()
        );
    }
}
