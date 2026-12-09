// @Time    : 2026/12/9 03:45
// @Author  : fzf
// @FileName: images.rs
// @Software: Siskin

//! 会话内嵌图片存储（纯数据）。锚点用稳定行号，随回滚滚动；
//! 总量超过 `MAX_SESSION_BYTES` 时丢弃最旧的，同 id 重传替换旧图。

use std::collections::VecDeque;

pub(crate) const MAX_SESSION_BYTES: usize = 256 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PixelFormat {
    Rgb,
    Rgba,
    Png,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlacedImage {
    pub image_id: u32,
    pub line: i32,
    pub column: i32,
    pub columns: u32,
    pub rows: u32,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub format: PixelFormat,
    pub data: Vec<u8>,
}

#[derive(Debug, Default)]
pub(crate) struct ImageStore {
    items: VecDeque<PlacedImage>,
    bytes: usize,
}

impl ImageStore {
    pub(crate) fn insert(&mut self, image: PlacedImage) {
        if image.image_id != 0
            && let Some(index) = self
                .items
                .iter()
                .position(|old| old.image_id == image.image_id)
            && let Some(old) = self.items.remove(index)
        {
            self.bytes -= old.data.len();
        }
        if image.data.len() > MAX_SESSION_BYTES {
            return;
        }
        self.bytes += image.data.len();
        self.items.push_back(image);
        while self.bytes > MAX_SESSION_BYTES {
            let Some(old) = self.items.pop_front() else {
                break;
            };
            self.bytes -= old.data.len();
        }
    }

    /// 丢弃锚点在 `line` 之上的图（滚出回滚上限）。
    pub(crate) fn prune_above(&mut self, line: i32) {
        let bytes = &mut self.bytes;
        self.items.retain(|image| {
            let keep = image.line >= line;
            if !keep {
                *bytes -= image.data.len();
            }
            keep
        });
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &PlacedImage> {
        self.items.iter()
    }

    #[cfg(test)]
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }
}

/// 图片在视口里的格子区域：起始行列与占用行列数。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CellRect {
    pub row: i32,
    pub column: i32,
    pub columns: u32,
    pub rows: u32,
}

/// 稳定行号换算成视口行，并按 `c/r` 或像素尺寸算占格；
/// 完全落在可视区外时返回 `None`。
pub(crate) fn viewport_cells(
    image: &PlacedImage,
    history_size: usize,
    display_offset: usize,
    visible_rows: usize,
    cell_width: f32,
    cell_height: f32,
) -> Option<CellRect> {
    let span = |given: u32, pixels: Option<u32>, cell: f32| -> u32 {
        if given > 0 {
            return given;
        }
        let pixels = pixels.unwrap_or(0) as f32;
        if cell <= 0. {
            return 1;
        }
        ((pixels / cell).ceil() as u32).max(1)
    };
    let columns = span(image.columns, image.width, cell_width);
    let rows = span(image.rows, image.height, cell_height);
    let row = image.line - history_size as i32 + display_offset as i32;
    if row + rows as i32 <= 0 || row >= visible_rows as i32 {
        return None;
    }
    Some(CellRect {
        row,
        column: image.column,
        columns,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewport_cells_maps_stable_line_and_auto_sizes() {
        let mut img = image(1, 105, 4);
        img.column = 3;
        img.width = Some(25);
        img.height = Some(30);
        // 回滚 100 行、未滚动：稳定行 105 在视口第 5 行。
        let rect = viewport_cells(&img, 100, 0, 24, 10., 20.).unwrap();
        assert_eq!(
            rect,
            CellRect {
                row: 5,
                column: 3,
                columns: 3,
                rows: 2
            }
        );
        // 往上滚 10 行，图跟着下移。
        assert_eq!(viewport_cells(&img, 100, 10, 24, 10., 20.).unwrap().row, 15);
        // 显式 c/r 优先于像素。
        img.columns = 8;
        img.rows = 4;
        let rect = viewport_cells(&img, 100, 0, 24, 10., 20.).unwrap();
        assert_eq!((rect.columns, rect.rows), (8, 4));
    }

    #[test]
    fn viewport_cells_hides_images_outside_the_view() {
        let img = image(1, 50, 4);
        // 视口第 -50 行，占 1 行：完全在上方。
        assert!(viewport_cells(&img, 100, 0, 24, 10., 20.).is_none());
        // 视口第 30 行，超出 24 行可视区。
        assert!(viewport_cells(&img, 20, 0, 24, 10., 20.).is_none());
    }

    fn image(id: u32, line: i32, len: usize) -> PlacedImage {
        PlacedImage {
            image_id: id,
            line,
            column: 0,
            columns: 0,
            rows: 0,
            width: Some(1),
            height: Some(1),
            format: PixelFormat::Rgba,
            data: vec![0; len],
        }
    }

    #[test]
    fn same_id_replaces_and_budget_evicts_oldest() {
        let mut store = ImageStore::default();
        store.insert(image(1, 0, 10));
        store.insert(image(1, 5, 20));
        assert_eq!(store.iter().count(), 1);
        assert_eq!(store.bytes(), 20);
        let half = MAX_SESSION_BYTES / 2 + 1;
        store.insert(image(2, 1, half));
        store.insert(image(3, 2, half));
        let ids: Vec<_> = store.iter().map(|i| i.image_id).collect();
        assert_eq!(ids, vec![3]);
        assert!(store.bytes() <= MAX_SESSION_BYTES);
    }

    #[test]
    fn prune_drops_images_above_the_line() {
        let mut store = ImageStore::default();
        store.insert(image(0, 3, 4));
        store.insert(image(0, 10, 4));
        store.prune_above(5);
        let lines: Vec<_> = store.iter().map(|i| i.line).collect();
        assert_eq!(lines, vec![10]);
        assert_eq!(store.bytes(), 4);
    }
}
