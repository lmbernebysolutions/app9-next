//! Compare the exact viewport before JPEG quantization, independently of FrameGate.
use image::{DynamicImage, RgbaImage, imageops};
use xxhash_rust::xxh3::{xxh3_64, xxh3_128};

use super::{HostError, HostObservation, ObserveToken};
use crate::desktop::{CaptureRequest, Observation, Rect};

impl ObserveToken {
    pub(super) fn from_frame(
        obs: &Observation,
        request: CaptureRequest,
        roi: Option<Rect>,
        viewport: &RgbaImage,
    ) -> Self {
        // Named fields disambiguate optional metadata. Hash the two raster sizes
        // too: identical bytes can represent differently shaped images.
        let topology = rmp_serde::to_vec_named(&(
            &obs.monitors,
            obs.frame.dimensions(),
            viewport.dimensions(),
        ))
        .expect("monitor metadata is serializable");
        Self {
            monitor_id: request.monitor_id,
            bounds: obs.bounds,
            topology_hash: xxh3_64(&topology),
            roi,
            max_size: request.max_size,
            active_window_key: obs.active_window.as_ref().map(|window| {
                let bytes =
                    rmp_serde::to_vec_named(window).expect("window metadata is serializable");
                format!("{:032x}", xxh3_128(&bytes))
            }),
            pointer: obs.pointer,
            raw_digest: xxh3_128(viewport.as_raw()),
        }
    }
}

// IPC v2's full observation has only a JPEG and desktop metadata. A private
// APP15 segment after JFIF keeps it a decodable JPEG and the server stateless.
// Only ObserveSince emits this segment. Never send it on to the model.
const TAG: &[u8] = b"DeskDive\x01";
const MAX_TOKEN: usize = 1024;

fn after_jfif(jpeg: &[u8]) -> Option<usize> {
    jpeg.starts_with(&[0xff, 0xd8, 0xff, 0xe0]).then_some(())?;
    Some(4 + usize::from(u16::from_be_bytes(jpeg.get(4..6)?.try_into().ok()?)))
}

impl HostObservation {
    pub(super) fn attach_token(&mut self, token: &ObserveToken) -> Result<(), HostError> {
        let bytes =
            rmp_serde::to_vec_named(token).map_err(|e| HostError::Unavailable(e.to_string()))?;
        if bytes.len() > MAX_TOKEN {
            return Ok(());
        }
        let at = after_jfif(&self.image).expect("JPEG encoder writes JFIF");
        let len = (2 + TAG.len() + bytes.len()) as u16;
        let marker = [0xff, 0xef]
            .into_iter()
            .chain(len.to_be_bytes())
            .chain(TAG.iter().copied())
            .chain(bytes);
        self.image.splice(at..at, marker);
        Ok(())
    }

    /// Recover the comparison key, leaving just the original JPEG. Legacy
    /// observations have no key and must be treated as full images.
    pub fn take_observe_token(&mut self) -> Option<ObserveToken> {
        let at = after_jfif(&self.image)?;
        let segment = self.image.get(at..)?.strip_prefix(&[0xff, 0xef])?;
        let len = usize::from(u16::from_be_bytes(segment.get(..2)?.try_into().ok()?));
        let bytes = segment.get(2..len)?.strip_prefix(TAG)?;
        if bytes.len() > MAX_TOKEN {
            return None;
        }
        let token = rmp_serde::from_slice(bytes).ok()?;
        self.image.drain(at..at + 2 + len);
        Some(token)
    }
}

// Source bounds are virtual pixels. Some capture backends return a smaller
// raster, so project the two edges separately and include partial pixels.
pub(super) fn crop(
    frame: &RgbaImage,
    bounds: Rect,
    roi: Rect,
    max_size: Option<(u32, u32)>,
) -> RgbaImage {
    let axis = |offset: u32, extent: u32, source: u32, pixels: u32| {
        let scale = |n| u64::from(n) * u64::from(pixels);
        let start = scale(offset) / u64::from(source);
        let end = scale(offset + extent).div_ceil(u64::from(source));
        (start as u32, (end - start) as u32)
    };
    let (x, width) = axis(
        roi.x.abs_diff(bounds.x),
        roi.width,
        bounds.width,
        frame.width(),
    );
    let (y, height) = axis(
        roi.y.abs_diff(bounds.y),
        roi.height,
        bounds.height,
        frame.height(),
    );
    let cropped = imageops::crop_imm(frame, x, y, width, height).to_image();
    if let Some((w, h)) = max_size
        && (width > w || height > h)
    {
        return DynamicImage::ImageRgba8(cropped)
            .resize(w, h, imageops::FilterType::Triangle)
            .into_rgba8();
    }
    cropped
}
