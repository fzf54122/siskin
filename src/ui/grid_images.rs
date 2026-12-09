// @Time    : 2026/12/9 05:41
// @Author  : fzf
// @FileName: grid_images.rs
// @Software: Siskin

//! 可视区内嵌图片与纹理缓存。从 `terminal.rs` 搬出，逻辑未改。

use super::*;
use std::sync::Arc;

impl SiskinApp {
    /// 可视区内的图片：换算格子区域，按缓存取纹理，可视区外的跳过。
    pub(crate) fn grid_images(
        &self,
        session: &crate::app::Session,
    ) -> Vec<(crate::domain::images::CellRect, Arc<gpui::RenderImage>)> {
        const CACHE_LIMIT: usize = 64;
        let frame = session.frame_snapshot();
        let mut cache = self.image_cache.borrow_mut();
        session
            .images
            .iter()
            .filter_map(|image| {
                let rect = crate::domain::images::viewport_cells(
                    image,
                    frame.history_size,
                    frame.display_offset,
                    frame.rows.len(),
                    self.metrics.cell_width,
                    self.metrics.row_height,
                )?;
                let key = (
                    session.id,
                    image.image_id,
                    image.line,
                    image.column,
                    image.data.len(),
                );
                if let Some(texture) = cache.get(&key) {
                    return Some((rect, texture.clone()));
                }
                let texture = super::grid::image_layer::render_image(image)?;
                if cache.len() >= CACHE_LIMIT {
                    cache.clear();
                }
                cache.insert(key, texture.clone());
                Some((rect, texture))
            })
            .collect()
    }
}
