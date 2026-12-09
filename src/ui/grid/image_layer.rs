// @Time    : 2026/12/9 03:45
// @Author  : fzf
// @FileName: image_layer.rs
// @Software: Siskin

//! 内嵌图片解码：统一转成 GPUI 要求的 BGRA 帧。解码失败只丢弃该图。

use std::sync::Arc;

use gpui::RenderImage;
use image::RgbaImage;

use crate::domain::images::{PixelFormat, PlacedImage};

pub(crate) fn to_bgra(image: &PlacedImage) -> Option<RgbaImage> {
    let mut buffer = match image.format {
        PixelFormat::Png => {
            image::load_from_memory_with_format(&image.data, image::ImageFormat::Png)
                .ok()?
                .to_rgba8()
        }
        PixelFormat::Rgba => RgbaImage::from_raw(image.width?, image.height?, image.data.clone())?,
        PixelFormat::Rgb => {
            let (width, height) = (image.width?, image.height?);
            if image.data.len() != width as usize * height as usize * 3 {
                return None;
            }
            let rgba = image
                .data
                .as_chunks::<3>()
                .0
                .iter()
                .flat_map(|&[r, g, b]| [r, g, b, 255])
                .collect();
            RgbaImage::from_raw(width, height, rgba)?
        }
    };
    for pixel in buffer.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(buffer)
}

pub(crate) fn render_image(image: &PlacedImage) -> Option<Arc<RenderImage>> {
    let frame = image::Frame::new(to_bgra(image)?);
    Some(Arc::new(RenderImage::new(vec![frame])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(format: PixelFormat, data: Vec<u8>) -> PlacedImage {
        PlacedImage {
            image_id: 1,
            line: 0,
            column: 0,
            columns: 0,
            rows: 0,
            width: Some(1),
            height: Some(1),
            format,
            data,
        }
    }

    #[test]
    fn rgba_and_rgb_become_bgra() {
        let rgba = to_bgra(&placed(PixelFormat::Rgba, vec![1, 2, 3, 4])).unwrap();
        assert_eq!(rgba.as_raw(), &vec![3, 2, 1, 4]);
        let rgb = to_bgra(&placed(PixelFormat::Rgb, vec![1, 2, 3])).unwrap();
        assert_eq!(rgb.as_raw(), &vec![3, 2, 1, 255]);
        assert!(render_image(&placed(PixelFormat::Rgba, vec![1, 2, 3, 4])).is_some());
    }

    #[test]
    fn wrong_length_or_bad_png_is_dropped() {
        assert!(to_bgra(&placed(PixelFormat::Rgba, vec![1, 2, 3])).is_none());
        assert!(to_bgra(&placed(PixelFormat::Rgb, vec![1, 2])).is_none());
        assert!(to_bgra(&placed(PixelFormat::Png, vec![0; 8])).is_none());
    }
}
