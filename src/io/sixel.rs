// @Time    : 2026/12/9 03:55
// @Author  : fzf
// @FileName: sixel.rs
// @Software: Siskin

//! Sixel 解码：输入 `DCS q` 的内容（不含引导与 ST），输出 RGBA；未画像素透明。
//! 支持 `#n;2;r;g;b` 定义色、`#n` 选色、`!n` 重复、`$` 回行首、`-` 下一组六行。

const MAX_DIMENSION: usize = 4096;

/// VT340 默认 16 色（百分比）。
const DEFAULT: [[usize; 3]; 16] = [
    [0, 0, 0],
    [20, 20, 80],
    [80, 13, 13],
    [20, 80, 20],
    [80, 20, 80],
    [20, 80, 80],
    [80, 80, 20],
    [53, 53, 53],
    [26, 26, 26],
    [33, 33, 60],
    [60, 26, 26],
    [33, 60, 33],
    [60, 33, 60],
    [33, 60, 60],
    [60, 60, 33],
    [80, 80, 80],
];

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Sixel {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn pct(value: usize) -> u8 {
    (value.min(100) * 255 / 100) as u8
}

/// DEC HLS → RGB。DEC 色相 0° 为蓝、120° 为红、240° 为绿，先转成标准色相。
fn hls(hue: usize, lightness: usize, saturation: usize) -> [u8; 3] {
    let h = ((hue % 360 + 240) % 360) as f32 / 60.0;
    let l = lightness.min(100) as f32 / 100.0;
    let s = saturation.min(100) as f32 / 100.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [r, g, b].map(|v| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8)
}

fn number(body: &[u8], i: &mut usize) -> usize {
    let mut n = 0usize;
    while *i < body.len() && body[*i].is_ascii_digit() {
        n = n
            .saturating_mul(10)
            .saturating_add(usize::from(body[*i] - b'0'));
        *i += 1;
    }
    n
}

fn params(body: &[u8], i: &mut usize) -> Vec<usize> {
    let mut out = vec![number(body, i)];
    while *i < body.len() && body[*i] == b';' {
        *i += 1;
        out.push(number(body, i));
    }
    out
}

fn paint(
    rows: &mut Vec<Vec<[u8; 4]>>,
    x: &mut usize,
    y: usize,
    count: usize,
    ch: u8,
    rgb: [u8; 3],
) -> Option<()> {
    if *x + count > MAX_DIMENSION || y + 6 > MAX_DIMENSION {
        return None;
    }
    let bits = ch - 0x3f;
    for bit in 0..6 {
        if bits & (1 << bit) == 0 {
            continue;
        }
        let row = y + bit;
        if rows.len() <= row {
            rows.resize_with(row + 1, Vec::new);
        }
        let line = &mut rows[row];
        if line.len() < *x + count {
            line.resize(*x + count, [0; 4]);
        }
        for px in &mut line[*x..*x + count] {
            *px = [rgb[0], rgb[1], rgb[2], 255];
        }
    }
    *x += count;
    Some(())
}

pub(crate) fn decode(body: &[u8]) -> Option<Sixel> {
    let mut palette = [[0u8; 3]; 256];
    for (slot, color) in palette.iter_mut().zip(DEFAULT) {
        *slot = color.map(pct);
    }
    let (mut color, mut x, mut y, mut i) = (0usize, 0usize, 0usize, 0usize);
    let mut rows: Vec<Vec<[u8; 4]>> = Vec::new();
    while i < body.len() {
        let byte = body[i];
        match byte {
            b'"' => {
                i += 1;
                let _ = params(body, &mut i);
            }
            b'#' => {
                i += 1;
                let p = params(body, &mut i);
                color = p[0].min(255);
                if p.len() >= 5 && p[1] == 2 {
                    palette[color] = [pct(p[2]), pct(p[3]), pct(p[4])];
                } else if p.len() >= 5 && p[1] == 1 {
                    palette[color] = hls(p[2], p[3], p[4]);
                }
            }
            b'!' => {
                i += 1;
                let count = number(body, &mut i).max(1);
                if let Some(&ch) = body.get(i) {
                    i += 1;
                    if (0x3f..=0x7e).contains(&ch) {
                        paint(&mut rows, &mut x, y, count, ch, palette[color])?;
                    }
                }
            }
            b'$' => {
                x = 0;
                i += 1;
            }
            b'-' => {
                x = 0;
                y += 6;
                i += 1;
            }
            0x3f..=0x7e => {
                paint(&mut rows, &mut x, y, 1, byte, palette[color])?;
                i += 1;
            }
            _ => i += 1,
        }
    }
    to_rgba(&rows)
}

/// 行数据拼成定宽 RGBA；短行右侧补透明。空图返回 `None`。
fn to_rgba(rows: &[Vec<[u8; 4]>]) -> Option<Sixel> {
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let height = rows.len();
    if width == 0 || height == 0 {
        return None;
    }
    let mut rgba = Vec::with_capacity(width * height * 4);
    for line in rows {
        for column in 0..width {
            rgba.extend_from_slice(&line.get(column).copied().unwrap_or([0; 4]));
        }
    }
    Some(Sixel {
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

use super::kitty_graphics::{KittyFormat, KittyImage};

const MAX_BODY: usize = 16 * 1024 * 1024;

#[derive(Debug)]
pub(crate) struct SixelHit {
    /// 终结符之后的偏移（本次 `scan` 缓冲区内）。
    pub end: usize,
    pub result: Result<KittyImage, String>,
}

#[derive(Clone, Copy, Debug, Default)]
enum State {
    #[default]
    Ground,
    Esc,
    Params,
    Body,
    BodyEsc,
}

/// `DCS q` 旁路扫描：只观测、不剥离；跨分片保留状态。
#[derive(Debug, Default)]
pub(crate) struct SixelScanner {
    state: State,
    body: Vec<u8>,
    overflow: bool,
}

impl SixelScanner {
    pub(crate) fn scan(&mut self, bytes: &[u8]) -> Vec<SixelHit> {
        let mut hits = Vec::new();
        for (index, &byte) in bytes.iter().enumerate() {
            if let Some(result) = self.step(byte) {
                hits.push(SixelHit {
                    end: index + 1,
                    result,
                });
            }
        }
        hits
    }

    fn step(&mut self, byte: u8) -> Option<Result<KittyImage, String>> {
        self.state = match (self.state, byte) {
            (State::Body, 0x1b) => State::BodyEsc,
            (State::Body, b) => {
                if self.body.len() >= MAX_BODY {
                    self.overflow = true;
                } else {
                    self.body.push(b);
                }
                State::Body
            }
            (State::BodyEsc, b'\\') => {
                self.state = State::Ground;
                return Some(self.finish());
            }
            (State::BodyEsc, b'P') => State::Params,
            (_, 0x1b) => State::Esc,
            (State::Esc, b'P') => State::Params,
            (State::Params, b'0'..=b'9' | b';') => State::Params,
            (State::Params, b'q') => {
                self.body.clear();
                self.overflow = false;
                State::Body
            }
            _ => State::Ground,
        };
        None
    }

    fn finish(&mut self) -> Result<KittyImage, String> {
        let body = std::mem::take(&mut self.body);
        if std::mem::take(&mut self.overflow) {
            return Err("payload too large".into());
        }
        let image = decode(&body).ok_or("invalid sixel")?;
        Ok(KittyImage {
            image_id: 0,
            format: KittyFormat::Rgba,
            width: Some(image.width),
            height: Some(image.height),
            columns: 0,
            rows: 0,
            keep_cursor: false,
            place: true,
            data: image.rgba,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(image: &Sixel, x: usize, y: usize) -> [u8; 4] {
        let at = (y * image.width as usize + x) * 4;
        image.rgba[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn hls_colors_use_dec_hue_origin() {
        assert_eq!(super::hls(120, 50, 100), [255, 0, 0]);
        assert_eq!(super::hls(0, 50, 100), [0, 0, 255]);
        assert_eq!(super::hls(240, 50, 100), [0, 255, 0]);
        assert_eq!(super::hls(0, 100, 0), [255, 255, 255]);
        let image = decode(b"#1;1;120;50;100#1~").unwrap();
        assert_eq!(pixel(&image, 0, 0), [255, 0, 0, 255]);
    }

    #[test]
    fn defined_color_fills_six_rows() {
        let image = decode(b"#1;2;100;0;0#1~~").unwrap();
        assert_eq!((image.width, image.height), (2, 6));
        assert_eq!(pixel(&image, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&image, 1, 5), [255, 0, 0, 255]);
    }

    #[test]
    fn repeat_newline_and_transparent_gaps() {
        let image = decode(b"#0;2;0;0;100!3~-~").unwrap();
        assert_eq!((image.width, image.height), (3, 12));
        assert_eq!(pixel(&image, 0, 6), [0, 0, 255, 255]);
        assert_eq!(pixel(&image, 1, 6), [0, 0, 0, 0]);
    }

    #[test]
    fn empty_or_oversized_is_dropped() {
        assert!(decode(b"").is_none());
        assert!(decode(b"!5000~").is_none());
    }
}
