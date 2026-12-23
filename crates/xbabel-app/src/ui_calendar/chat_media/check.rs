//! Checks a fetched picture before it is decoded, and scales it to what the stream shows.

use std::io::Cursor;
use std::sync::Arc;

use gpui_kit::RenderImage;
use image::imageops::{FilterType, resize};
use image::{DynamicImage, Frame, ImageDecoder, ImageFormat, ImageReader, RgbaImage};

/// Decoded size above which a picture is refused, all its frames counted.
const MAX_DECODED_BYTES: u64 = 256 * 1024 * 1024;

/// Why a picture is not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refused {
    /// No header of a picture format the stream shows, or picture data that does not decode.
    Broken,
    /// It would need more than `MAX_DECODED_BYTES`.
    TooLarge,
}

/// A picture ready for the renderer.
#[derive(Clone)]
pub(crate) struct StreamPicture {
    pub(super) image: Arc<RenderImage>,
    /// Width and height of the picture as it was sent, upright.
    pub(super) size: (u32, u32),
    /// The display scale it was scaled down for; `None` when it has every pixel that was sent.
    pub(super) scaled_for: Option<f32>,
}

/// Reads headers only, so a crafted picture costs no memory.
pub(super) fn check(bytes: &[u8]) -> Result<(), Refused> {
    let format = stream_format(bytes)?;
    let decoder = decoder(bytes, format)?;
    let (width, height) = decoder.dimensions();
    let mut area = u64::from(width) * u64::from(height);
    let frames = match format {
        ImageFormat::Gif => {
            let (frames, largest) = gif_frames(bytes);
            // The decoder makes room for a frame larger than the canvas.
            area = area.max(largest);
            frames
        }
        ImageFormat::WebP => webp_frames(bytes),
        _ => 1,
    };
    if frames == 0 || width == 0 || height == 0 {
        return Err(Refused::Broken);
    }
    // The renderer takes four bytes for each pixel; a picture with 16-bit colours decodes to more.
    let pixel_bytes = u64::from(decoder.color_type().bytes_per_pixel()).max(4);
    let decoded = area.saturating_mul(frames).saturating_mul(pixel_bytes);
    if decoded > MAX_DECODED_BYTES {
        return Err(Refused::TooLarge);
    }
    Ok(())
}

/// Checks, decodes the first frame, and scales it down for a display with `display_scale`.
pub(super) fn prepare(bytes: &[u8], display_scale: f32) -> Result<StreamPicture, Refused> {
    check(bytes)?;
    let mut decoder = decoder(bytes, stream_format(bytes)?)?;
    let orientation = decoder.orientation().map_err(|_| Refused::Broken)?;
    let mut image = DynamicImage::from_decoder(decoder).map_err(|_| Refused::Broken)?;
    image.apply_orientation(orientation);
    let size = (image.width(), image.height());
    let shown = shown_pixels(size, display_scale);
    let mut pixels = image.into_rgba8();
    if shown != size {
        // Scaling first makes rows of the full width, with four floats for each pixel.
        if u64::from(size.0) * u64::from(shown.1) * 16 > MAX_DECODED_BYTES {
            return Err(Refused::TooLarge);
        }
        pixels = scaled_down(pixels, shown);
    }
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    Ok(StreamPicture {
        image: Arc::new(RenderImage::new(vec![Frame::new(pixels)])),
        size,
        scaled_for: (shown != size).then_some(display_scale),
    })
}

/// The format by the first bytes; only the ones the stream shows.
fn stream_format(bytes: &[u8]) -> Result<ImageFormat, Refused> {
    match image::guess_format(bytes) {
        Ok(
            format @ (ImageFormat::Png
            | ImageFormat::Jpeg
            | ImageFormat::Gif
            | ImageFormat::WebP
            | ImageFormat::Bmp),
        ) => Ok(format),
        _ => Err(Refused::Broken),
    }
}

fn decoder(bytes: &[u8], format: ImageFormat) -> Result<impl ImageDecoder + '_, Refused> {
    ImageReader::with_format(Cursor::new(bytes), format)
        .into_decoder()
        .map_err(|_| Refused::Broken)
}

/// Pixels the stream paints for a picture of `size`; never more than the picture has.
fn shown_pixels(size: (u32, u32), display_scale: f32) -> (u32, u32) {
    let (width, height) = crate::surface::stream_image_size(size.0, size.1);
    let pixels = |points: f32, sent: u32| ((points * display_scale).round() as u32).clamp(1, sent);
    (pixels(width, size.0), pixels(height, size.1))
}

/// Colours are weighted by their opacity while scaling: the unseen colour of a transparent pixel
/// would otherwise show as a dark edge.
fn scaled_down(mut pixels: RgbaImage, (width, height): (u32, u32)) -> RgbaImage {
    let transparent = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[3] < u8::MAX);
    if transparent {
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let alpha = u16::from(pixel[3]);
            for colour in &mut pixel[..3] {
                *colour = ((u16::from(*colour) * alpha + 127) / 255) as u8;
            }
        }
    }
    let mut scaled = resize(&pixels, width, height, FilterType::Triangle);
    if transparent {
        for pixel in scaled.as_chunks_mut::<4>().0 {
            let alpha = u16::from(pixel[3]).max(1);
            for colour in &mut pixel[..3] {
                *colour = ((u16::from(*colour) * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    scaled
}

/// Frames of a GIF and the pixels of its largest one, read by walking its blocks. A file that ends
/// early counts what it has.
fn gif_frames(bytes: &[u8]) -> (u64, u64) {
    /// Length of the colour table the flags announce.
    fn colour_table(flags: u8) -> usize {
        if flags & 0x80 == 0 {
            0
        } else {
            3 << ((flags & 7) + 1)
        }
    }
    let byte_at = |at: usize| bytes.get(at).copied().unwrap_or(0);
    let side_at = |at: usize| u64::from(u16::from_le_bytes([byte_at(at), byte_at(at + 1)]));
    let mut frames = 0;
    let mut largest = 0;
    let mut at = 13 + colour_table(byte_at(10));
    loop {
        match bytes.get(at) {
            Some(0x2C) => {
                frames += 1;
                largest = side_at(at + 5).saturating_mul(side_at(at + 7)).max(largest);
                // Descriptor, colour table, and the byte before the data blocks.
                at += 11 + colour_table(byte_at(at + 9));
            }
            Some(0x21) => at += 2,
            _ => return (frames, largest),
        }
        // Data blocks, each with its length in front, up to an empty one.
        loop {
            let length = byte_at(at);
            at += 1 + usize::from(length);
            if length == 0 {
                break;
            }
        }
    }
}

/// Frames of a WebP, counted by walking its chunks. One without animation has one.
fn webp_frames(bytes: &[u8]) -> u64 {
    let mut frames = 0;
    let mut rest = bytes.get(12..).unwrap_or_default();
    while let Some((header, after)) = rest.split_first_chunk::<8>() {
        if header.starts_with(b"ANMF") {
            frames += 1;
        }
        let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        rest = after
            .get(length.saturating_add(length % 2)..)
            .unwrap_or_default();
    }
    frames.max(1)
}
