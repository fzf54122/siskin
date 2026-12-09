// @Time    : 2026/12/9 03:50
// @Author  : fzf
// @FileName: iterm_images.rs
// @Software: Siskin

//! iTerm2 内嵌图片：`ESC ] 1337 ; File=<args>:<base64> ST`（ST 为 BEL 或 `ESC \`）。
//! 只观测、不剥离；只接受 `inline=1` 的 PNG，结果复用 `KittyImage`。

use base64::{Engine as _, engine::general_purpose::STANDARD};

use super::kitty_graphics::{KittyFormat, KittyImage};

const PREFIX: &[u8] = b"1337;File=";
const MAX_BODY: usize = 16 * 1024 * 1024;
const MAX_DIMENSION: u32 = 4096;
const MAX_CELLS: u32 = 1000;

#[derive(Debug)]
pub(crate) struct ItermHit {
    /// 终结符之后的偏移（本次 `scan` 缓冲区内）。
    pub end: usize,
    pub result: Result<KittyImage, String>,
}

#[derive(Clone, Copy, Debug, Default)]
enum State {
    #[default]
    Ground,
    Esc,
    Prefix(usize),
    Body,
    BodyEsc,
    Skip,
    SkipEsc,
}

#[derive(Debug, Default)]
pub(crate) struct ItermScanner {
    state: State,
    body: Vec<u8>,
    overflow: bool,
}

impl ItermScanner {
    pub(crate) fn scan(&mut self, bytes: &[u8]) -> Vec<ItermHit> {
        let mut hits = Vec::new();
        for (index, &byte) in bytes.iter().enumerate() {
            if let Some(result) = self.step(byte) {
                hits.push(ItermHit {
                    end: index + 1,
                    result,
                });
            }
        }
        hits
    }

    fn step(&mut self, byte: u8) -> Option<Result<KittyImage, String>> {
        self.state = match (self.state, byte) {
            (State::Ground, 0x1b) => State::Esc,
            (State::Ground, _) => State::Ground,
            (State::Esc, b']') => State::Prefix(0),
            (State::Esc, 0x1b) => State::Esc,
            (State::Esc, _) => State::Ground,
            (State::Prefix(_), 0x1b) => State::Esc,
            (State::Prefix(_), 0x07) => State::Ground,
            (State::Prefix(n), b) if PREFIX[n] == b => {
                if n + 1 == PREFIX.len() {
                    self.body.clear();
                    self.overflow = false;
                    State::Body
                } else {
                    State::Prefix(n + 1)
                }
            }
            (State::Prefix(_), _) => State::Skip,
            (State::Body, 0x07) => {
                self.state = State::Ground;
                return Some(self.finish());
            }
            (State::Body, 0x1b) => State::BodyEsc,
            (State::Body, b) => {
                self.push(b);
                State::Body
            }
            (State::BodyEsc, b'\\') => {
                self.state = State::Ground;
                return Some(self.finish());
            }
            (State::BodyEsc, b']') => {
                self.body.clear();
                State::Prefix(0)
            }
            (State::BodyEsc, 0x1b) => {
                self.body.clear();
                State::Esc
            }
            (State::BodyEsc, _) => {
                self.body.clear();
                State::Ground
            }
            (State::Skip, 0x07) => State::Ground,
            (State::Skip, 0x1b) => State::SkipEsc,
            (State::Skip, _) => State::Skip,
            (State::SkipEsc, b'\\') => State::Ground,
            (State::SkipEsc, b']') => State::Prefix(0),
            (State::SkipEsc, 0x1b) => State::SkipEsc,
            (State::SkipEsc, _) => State::Skip,
        };
        None
    }

    fn push(&mut self, byte: u8) {
        if self.body.len() >= MAX_BODY {
            self.overflow = true;
        } else {
            self.body.push(byte);
        }
    }

    fn finish(&mut self) -> Result<KittyImage, String> {
        let body = std::mem::take(&mut self.body);
        if std::mem::take(&mut self.overflow) {
            return Err("payload too large".into());
        }
        parse(&body)
    }
}

fn parse(body: &[u8]) -> Result<KittyImage, String> {
    let colon = body
        .iter()
        .position(|&b| b == b':')
        .ok_or("missing payload")?;
    let (args, payload) = (&body[..colon], &body[colon + 1..]);
    let (mut inline, mut columns, mut rows) = (false, 0, 0);
    for field in args.split(|&b| b == b';') {
        let Some(eq) = field.iter().position(|&b| b == b'=') else {
            continue;
        };
        let (key, value) = (&field[..eq], &field[eq + 1..]);
        match key {
            b"inline" => inline = value == b"1",
            b"width" => columns = cells(value),
            b"height" => rows = cells(value),
            _ => {}
        }
    }
    if !inline {
        return Err("not inline".into());
    }
    let data = STANDARD.decode(payload).map_err(|_| "invalid base64")?;
    let (width, height) = png_size(&data).ok_or("not a png")?;
    if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
        return Err("dimensions out of range".into());
    }
    Ok(KittyImage {
        image_id: 0,
        format: KittyFormat::Png,
        width: Some(width),
        height: Some(height),
        columns,
        rows,
        keep_cursor: false,
        place: true,
        data,
    })
}

/// 纯数字按格子数；`px`、`%`、`auto` 交给像素尺寸自动占格（返回 0）。
fn cells(value: &[u8]) -> u32 {
    if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
        return 0;
    }
    std::str::from_utf8(value)
        .ok()
        .and_then(|text| text.parse::<u32>().ok())
        .map_or(0, |n| n.min(MAX_CELLS))
}

/// 只读 PNG 头的 IHDR 宽高，不解码像素。
fn png_size(data: &[u8]) -> Option<(u32, u32)> {
    const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
    if data.len() < 24 || !data.starts_with(SIGNATURE) || &data[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(data[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(data[20..24].try_into().ok()?);
    Some((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_header(width: u32, height: u32) -> Vec<u8> {
        let mut data = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        data.extend_from_slice(&width.to_be_bytes());
        data.extend_from_slice(&height.to_be_bytes());
        data
    }

    fn osc(args: &str, data: &[u8], st: &str) -> Vec<u8> {
        format!("\x1b]1337;File={args}:{}{st}", STANDARD.encode(data)).into_bytes()
    }

    #[test]
    fn bel_terminated_inline_png_reports_end_and_size() {
        let mut scanner = ItermScanner::default();
        let mut bytes = b"ab".to_vec();
        bytes.extend(osc("name=eA==;inline=1;width=3", &png_header(2, 1), "\x07"));
        bytes.extend_from_slice(b"zz");
        let hits = scanner.scan(&bytes);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].end, bytes.len() - 2);
        let image = hits[0].result.as_ref().unwrap();
        assert_eq!(
            (image.width, image.height, image.columns, image.rows),
            (Some(2), Some(1), 3, 0)
        );
        assert!(image.place);
    }

    #[test]
    fn st_terminated_sequence_spans_two_reads() {
        let mut scanner = ItermScanner::default();
        let bytes = osc("inline=1;height=2px", &png_header(4, 4), "\x1b\\");
        let (first, second) = bytes.split_at(bytes.len() / 2);
        assert!(scanner.scan(first).is_empty());
        let hits = scanner.scan(second);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].end, second.len());
        let image = hits[0].result.as_ref().unwrap();
        assert_eq!((image.columns, image.rows), (0, 0));
    }

    #[test]
    fn non_inline_bad_payload_and_other_osc_are_not_images() {
        let mut scanner = ItermScanner::default();
        let hits = scanner.scan(&osc("inline=0", &png_header(1, 1), "\x07"));
        assert!(hits.len() == 1 && hits[0].result.is_err());
        let hits = scanner.scan(&osc("inline=1", b"not a png at all", "\x07"));
        assert!(hits.len() == 1 && hits[0].result.is_err());
        assert!(
            scanner
                .scan(b"\x1b]8;;http://x\x07\x1b]133;A\x07plain")
                .is_empty()
        );
    }
}
