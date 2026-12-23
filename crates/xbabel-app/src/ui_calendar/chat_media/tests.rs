//! The picture check and the picture cache, without a window.

use std::collections::HashSet;
use std::io::Cursor;
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};

use super::cache::{ChatMediaItem, StreamPictures};
use super::check::{Refused, StreamPicture, check, prepare};
use crate::call_pictures::ImageDropHook;

fn encoded(image: RgbaImage, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let image = DynamicImage::ImageRgba8(image);
    let image = match format {
        ImageFormat::Jpeg => DynamicImage::ImageRgb8(image.into_rgb8()),
        _ => image,
    };
    image.write_to(&mut bytes, format).expect("encode");
    bytes.into_inner()
}

fn plain(width: u32, height: u32, format: ImageFormat) -> Vec<u8> {
    let red = Rgba([255, 0, 0, 255]);
    encoded(RgbaImage::from_pixel(width, height, red), format)
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xEDB8_8320 * (crc & 1))
        })
    })
}

/// A PNG with a whole header and picture data that is none.
fn png_claiming(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], data: &[u8]| {
        let body = [kind, data].concat();
        bytes.extend((data.len() as u32).to_be_bytes());
        bytes.extend(&body);
        bytes.extend(crc32(&body).to_be_bytes());
    };
    let mut header = [width.to_be_bytes(), height.to_be_bytes()].concat();
    header.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &header);
    chunk(b"IDAT", b"none");
    bytes
}

/// A GIF on a `side` × `side` canvas with `frames` frames of one pixel.
fn gif_claiming(side: u16, frames: usize) -> Vec<u8> {
    let mut bytes = b"GIF89a".to_vec();
    bytes.extend([side.to_le_bytes(), side.to_le_bytes()].concat());
    bytes.extend([0x80, 0, 0, 255, 0, 0, 0, 0, 255]);
    for _ in 0..frames {
        // A graphic control extension, then the frame.
        bytes.extend([0x21, 0xF9, 4, 0, 1, 0, 0, 0]);
        bytes.extend([0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 0x01, 0]);
    }
    bytes.push(0x3B);
    bytes
}

/// An animated WebP on a `side` × `side` canvas with `frames` frames of one pixel.
fn webp_claiming(side: u32, frames: usize) -> Vec<u8> {
    fn chunk(kind: &[u8], data: &[u8]) -> Vec<u8> {
        let mut out = [kind, &(data.len() as u32).to_le_bytes(), data].concat();
        out.extend(vec![0; data.len() % 2]);
        out
    }
    let still = plain(1, 1, ImageFormat::WebP);
    let edge = &(side - 1).to_le_bytes()[..3];
    let mut body = b"WEBP".to_vec();
    body.extend(chunk(b"VP8X", &[&[0x12, 0, 0, 0], edge, edge].concat()));
    body.extend(chunk(b"ANIM", &[0; 6]));
    for _ in 0..frames {
        // x, y, width - 1, height - 1, duration, flags; then the picture chunk of the still.
        let mut frame = vec![0; 12];
        frame.extend([100, 0, 0, 0]);
        frame.extend(&still[12..]);
        body.extend(chunk(b"ANMF", &frame));
    }
    chunk(b"RIFF", &body)
}

#[test]
fn a_picture_over_256_mib_is_refused_before_it_is_decoded() {
    assert_eq!(check(&png_claiming(8192, 8192)), Ok(()));
    assert_eq!(check(&png_claiming(8193, 8192)), Err(Refused::TooLarge));
    assert_eq!(
        prepare(&png_claiming(60_000, 60_000), 1.0).err(),
        Some(Refused::TooLarge)
    );
}

#[test]
fn a_gif_and_a_webp_count_every_frame() {
    // One frame of 4096 × 4096 needs 64 MiB.
    assert_eq!(check(&gif_claiming(4096, 4)), Ok(()));
    assert_eq!(check(&gif_claiming(4096, 5)), Err(Refused::TooLarge));
    assert_eq!(check(&webp_claiming(4096, 4)), Ok(()));
    assert_eq!(check(&webp_claiming(4096, 5)), Err(Refused::TooLarge));
}

#[test]
fn a_gif_frame_larger_than_its_canvas_counts_with_its_own_size() {
    let mut gif = gif_claiming(1, 1);
    // Width and height of the frame, after the header, the colour table and the extension.
    let frame = 13 + 6 + 8 + 5;
    gif[frame..frame + 4].copy_from_slice(&[0x40, 0x2D, 0x40, 0x2D]);
    assert_eq!(check(&gif), Err(Refused::TooLarge), "11584 × 11584");
}

#[test]
fn a_strip_that_scaling_would_blow_up_is_refused() {
    // 160 MiB decoded, but scaling a strip this long takes 16 bytes for each of its pixels.
    let strip = DynamicImage::new_luma8(40 * 1024 * 1024, 1);
    let mut bytes = Cursor::new(Vec::new());
    strip
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("encode");
    let bytes = bytes.into_inner();
    assert_eq!(check(&bytes), Ok(()));
    assert_eq!(prepare(&bytes, 1.0).err(), Some(Refused::TooLarge));
}

/// Both executors of a test run on its thread, so only the source shows which one decodes.
#[test]
fn pictures_are_prepared_on_the_background_executor_only() {
    let source: String = include_str!("../chat_media.rs")
        .split_whitespace()
        .collect();
    let spawned = ".background_executor().spawn(asyncmove{prepared(&bytes,scale)}).await";
    assert_eq!(source.matches(spawned).count(), 1);
    assert_eq!(source.matches("prepared(&").count(), 1);
    assert_eq!(source.matches("check::prepare(").count(), 1);
}

#[test]
fn a_broken_or_missing_header_is_refused() {
    let gif_without_a_frame = gif_claiming(8, 0);
    let broken: [&[u8]; 9] = [
        b"",
        b"<html>sign in</html>",
        b"\x89PNG\r\n\x1a\n",
        &plain(8, 8, ImageFormat::Png)[..20],
        b"GIF89a",
        &gif_without_a_frame,
        &[0xFF, 0xD8, 0xFF],
        b"RIFF\x04\0\0\0WEBP",
        b"BM",
    ];
    for bytes in broken {
        assert_eq!(check(bytes), Err(Refused::Broken), "{bytes:?}");
        assert_eq!(prepare(bytes, 1.0).err(), Some(Refused::Broken));
    }
    assert_eq!(
        prepare(&png_claiming(8, 8), 1.0).err(),
        Some(Refused::Broken),
        "a whole header before data that is none"
    );
}

fn pixels(picture: &StreamPicture) -> (i32, i32) {
    let size = picture.image.size(0);
    (size.width.0, size.height.0)
}

#[test]
fn a_still_is_scaled_down_to_what_the_stream_shows_at_the_display_scale() {
    let wide = plain(1920, 1080, ImageFormat::Png);
    for (scale, shown) in [(1.0, (480, 270)), (1.5, (720, 405)), (2.0, (960, 540))] {
        let picture = prepare(&wide, scale).expect("accepted");
        assert_eq!(pixels(&picture), shown, "at {scale}");
        assert_eq!(picture.size, (1920, 1080));
        assert_eq!(picture.scaled_for, Some(scale));
    }
    let thin = prepare(&plain(3000, 1, ImageFormat::Png), 1.0).expect("accepted");
    assert_eq!(pixels(&thin), (480, 1));
}

#[test]
fn a_small_picture_is_never_enlarged() {
    for (width, height) in [(200, 100), (600, 300)] {
        let picture = prepare(&plain(width, height, ImageFormat::Png), 2.0).expect("accepted");
        assert_eq!(pixels(&picture), (width as i32, height as i32));
        assert_eq!(picture.scaled_for, None);
    }
}

#[test]
fn every_format_of_the_stream_shows_its_first_frame_in_renderer_colours() {
    for format in [
        ImageFormat::Png,
        ImageFormat::Gif,
        ImageFormat::WebP,
        ImageFormat::Bmp,
        ImageFormat::Jpeg,
    ] {
        let picture = prepare(&plain(4, 4, format), 1.0).expect("accepted");
        let blue_green_red = &picture.image.as_bytes(0).expect("frame")[..4];
        assert!(blue_green_red[0] < 5, "{format:?}: {blue_green_red:?}");
        assert!(blue_green_red[2] > 250, "{format:?}: {blue_green_red:?}");
    }
    let moving = prepare(&gif_claiming(8, 3), 1.0).expect("accepted");
    assert_eq!(moving.image.frame_count(), 1);
    let moving = prepare(&webp_claiming(8, 3), 1.0).expect("accepted");
    assert_eq!(moving.image.frame_count(), 1);
}

#[test]
fn a_photo_taken_sideways_stands_upright() {
    let photo = plain(40, 20, ImageFormat::Jpeg);
    let mut turned = photo[..2].to_vec();
    turned.extend([0xFF, 0xE1, 0, 34]);
    turned.extend(b"Exif\0\0II*\0\x08\0\0\0");
    // One entry: orientation (0x0112), a short, 6 = turn right.
    turned.extend([1, 0, 0x12, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0]);
    turned.extend(&photo[2..]);
    let picture = prepare(&turned, 1.0).expect("accepted");
    assert_eq!((picture.size, pixels(&picture)), ((20, 40), (20, 40)));
}

#[test]
fn scaling_down_brings_no_dark_edge_around_a_transparent_part() {
    let half = RgbaImage::from_fn(1000, 100, |x, _| {
        if x < 501 {
            Rgba([255, 255, 255, 255])
        } else {
            Rgba([0, 0, 0, 0])
        }
    });
    let picture = prepare(&encoded(half, ImageFormat::Png), 1.0).expect("accepted");
    let bytes = picture.image.as_bytes(0).expect("frame");
    for pixel in bytes.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] > 8) {
        assert!(pixel[0] > 230, "{pixel:?}");
    }
}

#[derive(Default)]
struct Dropped(Vec<Arc<RenderImage>>);

impl ImageDropHook for Dropped {
    fn drop_image(&mut self, image: Arc<RenderImage>) {
        self.0.push(image);
    }
}

/// 10 × 10 pixels: 400 bytes.
fn ready() -> ChatMediaItem {
    ChatMediaItem::Ready(prepare(&plain(10, 10, ImageFormat::Png), 1.0).expect("accepted"))
}

fn image_of(pictures: &StreamPictures, url: &str) -> Arc<RenderImage> {
    match pictures.get(url) {
        Some(ChatMediaItem::Ready(picture)) => picture.image.clone(),
        _ => panic!("{url} is not ready"),
    }
}

#[test]
fn the_cache_releases_the_longest_unused_pictures_and_their_renderer_memory() {
    let mut pictures = StreamPictures::with_budget(800);
    let mut dropped = Dropped::default();
    for url in ["a", "b", "c"] {
        pictures.insert(url.into(), ready(), &mut dropped);
        assert!(
            url == "c"
                || pictures
                    .release_unused(&HashSet::from([url]), &mut dropped)
                    .is_empty()
        );
    }
    // «a» is seen again, so «b» is the one unused for the longest time.
    let b = image_of(&pictures, "b");
    pictures.insert("failed".into(), ChatMediaItem::Failed, &mut dropped);
    let released = pictures.release_unused(&HashSet::from(["a"]), &mut dropped);
    assert_eq!(released, ["b"]);
    assert!(pictures.get("b").is_none());
    assert_eq!(dropped.0.len(), 1);
    assert!(Arc::ptr_eq(&dropped.0[0], &b));
    assert!(pictures.get("a").is_some() && pictures.get("c").is_some());
    assert!(matches!(
        pictures.get("failed"),
        Some(ChatMediaItem::Failed)
    ));
}

#[test]
fn the_pictures_of_the_open_conversation_stay_over_budget() {
    let mut pictures = StreamPictures::with_budget(400);
    let mut dropped = Dropped::default();
    for url in ["a", "b", "old"] {
        pictures.insert(url.into(), ready(), &mut dropped);
    }
    let released = pictures.release_unused(&HashSet::from(["a", "b"]), &mut dropped);
    assert_eq!(released, ["old"]);
    assert!(pictures.get("a").is_some() && pictures.get("b").is_some());
}

#[test]
fn a_replaced_picture_gives_its_renderer_memory_back_and_a_failure_replaces_none() {
    let mut pictures = StreamPictures::default();
    let mut dropped = Dropped::default();
    pictures.insert("a".into(), ready(), &mut dropped);
    let first = image_of(&pictures, "a");
    pictures.insert("a".into(), ready(), &mut dropped);
    assert_eq!(dropped.0.len(), 1);
    assert!(Arc::ptr_eq(&dropped.0[0], &first));
    pictures.insert("a".into(), ChatMediaItem::Failed, &mut dropped);
    image_of(&pictures, "a");
    assert_eq!(dropped.0.len(), 1);
}

#[test]
fn a_larger_display_scale_asks_once_for_the_scaled_down_pictures() {
    let mut pictures = StreamPictures::default();
    let mut dropped = Dropped::default();
    let large = prepare(&plain(960, 720, ImageFormat::Png), 1.0).expect("accepted");
    pictures.insert("large".into(), ChatMediaItem::Ready(large), &mut dropped);
    pictures.insert("small".into(), ready(), &mut dropped);
    assert!(pictures.set_display_scale(1.0).is_empty());
    assert_eq!(pictures.set_display_scale(2.0), ["large"]);
    assert!(pictures.get("large").is_some(), "it stays until then");
    assert!(pictures.set_display_scale(2.0).is_empty());
    assert!(pictures.set_display_scale(1.0).is_empty());
}
