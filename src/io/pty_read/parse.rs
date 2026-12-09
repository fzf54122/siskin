// @Time    : 2026/12/9 05:41
// @Author  : fzf
// @FileName: parse.rs
// @Software: Siskin

//! 一段 PTY 输出的分段解析：收集图片命中，按停靠点推进解析器。从 `pty_read.rs` 搬出，逻辑未改。

use std::borrow::Cow;
use std::sync::Arc;

use alacritty_terminal::Term;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;

use super::ReaderState;
use crate::io::vt::VtListener;

type ImageHit = (usize, Result<crate::io::kitty_graphics::KittyImage, String>);

/// Kitty、iTerm2、Sixel 统一成（结束偏移, 结果）。
fn scan_images(state: &mut ReaderState, got: usize) -> Vec<ImageHit> {
    let chunk = &state.buf[..got];
    let kitty = state
        .kitty
        .scan(chunk)
        .into_iter()
        .map(|h| (h.end, h.result));
    let iterm = state
        .iterm
        .scan(chunk)
        .into_iter()
        .map(|h| (h.end, h.result));
    let sixel = state
        .sixel
        .scan(chunk)
        .into_iter()
        .map(|h| (h.end, h.result));
    kitty.chain(iterm).chain(sixel).collect()
}

/// 一段输出按停靠点推进解析器。OSC 133 在锚点处停，图片在命令结束处停
/// （VT 忽略 APC，光标不随命令字节移动）；按偏移合并，稳定排序保留各自顺序。
pub(super) fn parse_chunk(
    terminal: &Arc<FairMutex<Term<VtListener>>>,
    listener: &VtListener,
    state: &mut ReaderState,
    got: usize,
) {
    let images = scan_images(state, got);
    let chunk = &state.buf[..got];
    let hits = state.scanner.scan(chunk);
    let mut stops: Vec<(usize, Option<usize>, Option<usize>)> = hits
        .iter()
        .enumerate()
        .map(|(i, hit)| (hit.anchor, Some(i), None))
        .chain(
            images
                .iter()
                .enumerate()
                .map(|(i, hit)| (hit.0, None, Some(i))),
        )
        .collect();
    stops.sort_by_key(|stop| stop.0);
    let mut images: Vec<_> = images.into_iter().map(Some).collect();
    let mut term = terminal.lock();
    let mut pos = 0usize;
    for (offset, osc, kitty) in stops {
        if offset > pos {
            state.parser.advance(&mut *term, &chunk[pos..offset]);
            pos = offset;
        }
        // 稳定行 = history_size + 视口行 - display_offset，与 OSC 133 同算法。
        let line = term.history_size() as i32 + term.grid().cursor.point.line.0
            - term.grid().display_offset() as i32;
        let column = term.grid().cursor.point.column.0 as i32;
        if let Some(i) = osc {
            let hit = &hits[i];
            listener.shell_mark(line, column, hit.mark);
            if hit.end > pos {
                state.parser.advance(&mut *term, &chunk[pos..hit.end]);
                pos = hit.end;
            }
        } else if let Some(i) = kitty
            && let Some(hit) = images[i].take()
        {
            match hit.1 {
                Ok(image) => listener.image(line, column, image),
                Err(error) => eprintln!("siskin: 丢弃内嵌图片：{error}"),
            }
        }
    }
    state.parser.advance(&mut *term, &chunk[pos..]);
    drop(term);
    for reply in state.kitty.take_replies() {
        state.write_list.push_back(Cow::Owned(reply));
    }
}
