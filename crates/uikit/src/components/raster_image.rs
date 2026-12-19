use std::collections::VecDeque;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Asset, Corners, Image, ImageCacheError, ImageFormat, ImgResourceLoader,
    IntoElement, Pixels, RenderImage, RenderOnce, SharedString, Styled, Window, canvas, div,
    http_client::{AsyncBody, Inner, Url},
};

const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
const MAX_COVER_SIDE: f32 = 512.0;
const MAX_COVER_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Hash, Eq, PartialEq)]
pub(super) enum RasterSource {
    Path(PathBuf),
    Data(SharedString),
    Http(Url),
}

impl RasterSource {
    pub(super) fn url(value: &SharedString) -> Option<Self> {
        if value
            .get(..5)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"))
        {
            return (value.len() <= MAX_IMAGE_BYTES).then(|| Self::Data(value.clone()));
        }
        let url = Url::parse(value).ok()?;
        (matches!(url.scheme(), "http" | "https")
            && url.host().is_some()
            && url.username().is_empty()
            && url.password().is_none())
        .then_some(Self::Http(url))
    }
}

#[derive(IntoElement)]
pub(super) struct RoundedCover {
    pub source: RasterSource,
    pub radius: Pixels,
    pub fallback: AnyElement,
}

impl RenderOnce for RoundedCover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let image = match window.use_asset::<RasterAsset>(&self.source, cx) {
            Some(Ok(image)) => image,
            Some(Err(_)) => return self.fallback,
            None => return div().size_full().into_any_element(),
        };
        let radius = self.radius;
        canvas(
            move |bounds, window, cx| {
                if !bounds.intersects(&window.content_mask().bounds) {
                    return None;
                }
                let frame = image.frame(window);
                let scale = window.scale_factor();
                let width = (f32::from(bounds.size.width) * scale).round();
                let height = (f32::from(bounds.size.height) * scale).round();
                image.cover(frame, width, height, window, cx)
            },
            move |bounds, frame, window, _| {
                if let Some((image, frame)) = frame {
                    let corners = Corners::all(radius).clamp_radii_for_quad_size(bounds.size);
                    let _ = window.paint_image(bounds, bounds, corners, image, frame, false);
                }
            },
        )
        .size_full()
        .into_any_element()
    }
}

struct RasterData {
    image: Arc<RenderImage>,
    started: Instant,
    frame_ends: Vec<Duration>,
    covers: Mutex<CoverCache>,
}

#[derive(Default)]
struct CoverCache {
    entries: VecDeque<CoverEntry>,
    bytes: usize,
}

struct CoverEntry {
    key: (usize, u32, u32),
    image: Arc<RenderImage>,
    bytes: usize,
}

impl CoverCache {
    fn get(&mut self, key: (usize, u32, u32)) -> Option<Arc<RenderImage>> {
        let index = self.entries.iter().position(|entry| entry.key == key)?;
        let entry = self.entries.remove(index)?;
        let image = entry.image.clone();
        self.entries.push_back(entry);
        Some(image)
    }

    fn insert(&mut self, key: (usize, u32, u32), image: Arc<RenderImage>, window: &Window) {
        let bytes = key.1 as usize * key.2 as usize * 4;
        self.bytes += bytes;
        self.entries.push_back(CoverEntry { key, image, bytes });
        if self.bytes <= MAX_COVER_BYTES {
            return;
        }
        let mut released = Vec::new();
        while self.bytes > MAX_COVER_BYTES {
            let entry = self.entries.pop_front().expect("cached crop");
            self.bytes -= entry.bytes;
            released.push(entry.image);
        }
        window.on_next_frame(move |window, cx| {
            for image in released {
                cx.drop_image(image, Some(window));
            }
            window.refresh();
            cx.refresh_windows();
        });
    }
}

impl RasterData {
    fn new(image: Arc<RenderImage>) -> Self {
        let mut end = Duration::ZERO;
        let frame_ends = (0..image.frame_count())
            .map(|frame| {
                let delay = Duration::from(image.delay(frame));
                end += if delay < Duration::from_millis(20) {
                    Duration::from_millis(100)
                } else {
                    delay
                };
                end
            })
            .collect();
        Self {
            image,
            started: Instant::now(),
            frame_ends,
            covers: Mutex::default(),
        }
    }

    fn frame(&self, window: &Window) -> usize {
        if self.frame_ends.len() <= 1 {
            return 0;
        }
        window.request_animation_frame();
        let cycle = self.frame_ends[self.frame_ends.len() - 1].as_nanos();
        let elapsed = self.started.elapsed().as_nanos() % cycle;
        self.frame_ends
            .partition_point(|end| end.as_nanos() <= elapsed)
    }

    fn cover(
        &self,
        frame: usize,
        width: f32,
        height: f32,
        window: &Window,
        cx: &App,
    ) -> Option<(Arc<RenderImage>, usize)> {
        if width <= 0.0 || height <= 0.0 {
            return None;
        }
        let size = self.image.size(frame);
        let target_ratio = width / height;
        if size.width.0 as f32 / size.height.0 as f32 == target_ratio {
            return Some((self.image.clone(), frame));
        }
        let scale = (MAX_COVER_SIDE / width.max(height)).min(1.0);
        let width = (width * scale).round().max(1.0) as u32;
        let height = (height * scale).round().max(1.0) as u32;
        let mut covers = self.covers.lock().ok()?;
        let key = (frame, width, height);
        if let Some(image) = covers.get(key) {
            return Some((image, 0));
        }
        let image = crop_frame(&self.image, frame, width, height)?
            .to_image_data(cx.svg_renderer())
            .ok()?;
        covers.insert(key, image.clone(), window);
        Some((image, 0))
    }
}

fn crop_frame(image: &RenderImage, frame: usize, width: u32, height: u32) -> Option<Image> {
    let source = image.size(frame);
    let (source_width, source_height) = (source.width.0 as usize, source.height.0 as usize);
    if source_width == 0 || source_height == 0 {
        return None;
    }
    let pixels = image.as_bytes(frame)?;
    Some(Image::from_bytes(
        ImageFormat::Bmp,
        crop_bitmap(pixels, source_width, source_height, width, height),
    ))
}

fn crop_bitmap(
    pixels: &[u8],
    source_width: usize,
    source_height: usize,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let scale = (width as f32 / source_width as f32).max(height as f32 / source_height as f32);
    let left = (source_width as f32 - width as f32 / scale) / 2.0;
    let top = (source_height as f32 - height as f32 / scale) / 2.0;

    // GPUI rounds the sprite bounds, so the cover crop must be applied before upload.
    let mut bitmap = bitmap_header(width, height);
    for y in 0..height {
        let y = top + (y as f32 + 0.5) / scale - 0.5;
        let (y0, y1, fy) = sample_axis(y, source_height);
        for x in 0..width {
            let x = left + (x as f32 + 0.5) / scale - 0.5;
            let (x0, x1, fx) = sample_axis(x, source_width);
            let samples = [
                ((y0 * source_width + x0) * 4, (1.0 - fx) * (1.0 - fy)),
                ((y0 * source_width + x1) * 4, fx * (1.0 - fy)),
                ((y1 * source_width + x0) * 4, (1.0 - fx) * fy),
                ((y1 * source_width + x1) * 4, fx * fy),
            ];
            let mut color = [0.0; 3];
            let mut alpha = 0.0;
            for (offset, weight) in samples {
                let opacity = f32::from(pixels[offset + 3]) * weight;
                alpha += opacity;
                for (index, channel) in color.iter_mut().enumerate() {
                    *channel += f32::from(pixels[offset + index]) * opacity;
                }
            }
            let divisor = if alpha == 0.0 { 1.0 } else { alpha };
            bitmap.extend(color.map(|channel| (channel / divisor).round() as u8));
            bitmap.push(alpha.round() as u8);
        }
    }
    bitmap
}

fn sample_axis(position: f32, length: usize) -> (usize, usize, f32) {
    let position = position.clamp(0.0, (length - 1) as f32);
    let first = position.floor() as usize;
    (first, (first + 1).min(length - 1), position.fract())
}

fn bitmap_header(width: u32, height: u32) -> Vec<u8> {
    let offset = 14 + 108;
    let image_bytes = width * height * 4;
    let mut bitmap = Vec::with_capacity((offset + image_bytes) as usize);
    bitmap.extend(b"BM");
    for value in [offset + image_bytes, 0, offset, 108, width] {
        bitmap.extend(value.to_le_bytes());
    }
    bitmap.extend((-(height as i32)).to_le_bytes());
    bitmap.extend(1_u16.to_le_bytes());
    bitmap.extend(32_u16.to_le_bytes());
    for value in [
        3_u32,
        image_bytes,
        0,
        0,
        0,
        0,
        0x00ff0000,
        0x0000ff00,
        0x000000ff,
        0xff000000,
    ] {
        bitmap.extend(value.to_le_bytes());
    }
    bitmap.resize(offset as usize, 0);
    bitmap
}

struct RasterAsset;

impl Asset for RasterAsset {
    type Source = RasterSource;
    type Output = Result<Arc<RasterData>, ImageCacheError>;

    fn load(
        source: Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let client = cx.http_client();
        let renderer = cx.svg_renderer();
        type Decode =
            Pin<Box<dyn Future<Output = Result<Arc<RenderImage>, ImageCacheError>> + Send>>;
        let decoded: Decode = match source {
            RasterSource::Path(path) => Box::pin(ImgResourceLoader::load(path.into(), cx)),
            RasterSource::Data(value) => Box::pin(async move {
                let image = decode_data_image(&value)
                    .ok_or_else(|| asset_error("Invalid image data URL"))?;
                image.to_image_data(renderer).map_err(Into::into)
            }),
            RasterSource::Http(url) => Box::pin(async move {
                let response = client.get(url.as_str(), AsyncBody::empty(), true).await?;
                if !response.status().is_success() {
                    return Err(asset_error("Image request returned an unsuccessful status"));
                }
                let bytes = read_image_body(response.into_body()).await?;
                let format = raster_format(&bytes)
                    .ok_or_else(|| asset_error("Unsupported raster image format"))?;
                Image::from_bytes(format, bytes)
                    .to_image_data(renderer)
                    .map_err(Into::into)
            }),
        };
        async move {
            let image = decoded.await?;
            if image.frame_count() == 0 {
                return Err(asset_error("Image has no frames"));
            }
            Ok(Arc::new(RasterData::new(image)))
        }
    }
}

fn asset_error(message: &'static str) -> ImageCacheError {
    ImageCacheError::Asset(message.into())
}

async fn read_image_body(body: AsyncBody) -> Result<Vec<u8>, ImageCacheError> {
    match body.0 {
        Inner::Empty => Ok(Vec::new()),
        Inner::Bytes(cursor) => {
            let bytes = cursor
                .get_ref()
                .get(cursor.position() as usize..)
                .unwrap_or_default();
            if bytes.len() > MAX_IMAGE_BYTES {
                return Err(asset_error("Image response exceeds the size limit"));
            }
            Ok(bytes.to_vec())
        }
        Inner::AsyncReader(mut reader) => {
            let mut bytes = Vec::new();
            let mut buffer = [0; 8192];
            loop {
                let count =
                    std::future::poll_fn(|cx| reader.as_mut().poll_read(cx, &mut buffer)).await?;
                if count == 0 {
                    return Ok(bytes);
                }
                if bytes.len() + count > MAX_IMAGE_BYTES {
                    return Err(asset_error("Image response exceeds the size limit"));
                }
                bytes.extend_from_slice(&buffer[..count]);
            }
        }
    }
}

fn raster_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some(ImageFormat::Jpeg)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(ImageFormat::Gif)
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some(ImageFormat::Webp)
    } else if bytes.starts_with(b"BM") {
        Some(ImageFormat::Bmp)
    } else if bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*") {
        Some(ImageFormat::Tiff)
    } else {
        None
    }
}

fn decode_data_image(value: &str) -> Option<Image> {
    let (metadata, payload) = value.get(5..)?.split_once(',')?;
    let mut parameters = metadata.split(';');
    let format = ImageFormat::from_mime_type(&parameters.next()?.to_ascii_lowercase())?;
    if format == ImageFormat::Svg {
        return None;
    }
    let bytes = percent_decode(payload.as_bytes())?;
    let bytes = if parameters
        .next_back()
        .is_some_and(|param| param.eq_ignore_ascii_case("base64"))
    {
        base64_decode(&bytes)?
    } else {
        bytes
    };
    (raster_format(&bytes) == Some(format)).then(|| Image::from_bytes(format, bytes))
}

fn percent_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(input.len());
    let mut input = input.iter().copied();
    while let Some(byte) = input.next() {
        bytes.push(if byte == b'%' {
            let high = (input.next()? as char).to_digit(16)?;
            let low = (input.next()? as char).to_digit(16)?;
            ((high << 4) | low) as u8
        } else {
            byte
        });
    }
    Some(bytes)
}

fn base64_decode(input: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(input.len() / 4 * 3);
    let mut accumulator = 0_u32;
    let mut bits = 0;
    let mut padding = 0;
    for &byte in input {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                padding += 1;
                continue;
            }
            byte if byte.is_ascii_whitespace() => continue,
            _ => return None,
        };
        if padding != 0 {
            return None;
        }
        accumulator = (accumulator << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((accumulator >> bits) as u8);
        }
    }
    let expected_padding = match bits {
        0 => 0,
        2 => 1,
        4 => 2,
        _ => return None,
    };
    (padding == 0 || padding == expected_padding).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_uses_the_center_of_wide_and_tall_images() {
        let pixels = [
            0, 0, 255, 255, 0, 255, 0, 255, 255, 0, 0, 255, 0, 255, 255, 255,
        ];
        let center = &pixels[4..12];
        for (source_width, source_height, width, height) in [(4, 1, 2, 1), (1, 4, 1, 2)] {
            let cropped = crop_bitmap(&pixels, source_width, source_height, width, height);
            assert_eq!(&cropped[cropped.len() - 8..], center);
        }
    }

    #[test]
    fn cover_interpolates_transparency_without_color_fringes() {
        let cropped = crop_bitmap(&[0, 0, 255, 0, 255, 0, 0, 255], 2, 1, 1, 1);
        assert_eq!(&cropped[cropped.len() - 4..], &[255, 0, 0, 128]);
    }

    #[test]
    fn preview_urls_reject_file_paths_and_credentials() {
        for url in [
            "file:///tmp/photo.png",
            "image.png",
            "https://name:secret@example.com/img",
        ] {
            assert!(RasterSource::url(&url.into()).is_none());
        }
        assert!(matches!(
            RasterSource::url(&"http://127.0.0.1:8000/image".into()),
            Some(RasterSource::Http(_))
        ));
    }

    #[test]
    fn data_urls_decode_only_matching_raster_bytes() {
        let base64 = decode_data_image("data:image/png;base64,iVBORw0KGgo%3D").unwrap();
        let escaped = decode_data_image("DATA:image/png,%89PNG%0D%0A%1A%0A").unwrap();
        assert_eq!(base64.bytes(), escaped.bytes());
        assert!(decode_data_image("data:image/svg+xml,%3Csvg%3E").is_none());
        assert!(decode_data_image("data:image/jpeg;base64,iVBORw0KGgo=").is_none());
        assert!(decode_data_image("data:image/png;base64,iVBORw0KGgo===").is_none());
        assert!(decode_data_image("data:image/png,%89PNG%0D%0A%1A%0G").is_none());
    }
}
