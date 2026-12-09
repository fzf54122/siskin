// @Time    : 2026/12/9 03:25
// @Author  : fzf
// @FileName: stream.rs
// @Software: Siskin

//! 读线程用的 Kitty 旁路扫描：逐字节喂解析器，返回每条完成命令的
//! 结束偏移，供 `pty_read` 与 OSC 133 命中一起分段推进、读光标锚点。

use super::{Action, Format, GraphicsError, Parser, Scanner};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KittyFormat {
    Rgb,
    Rgba,
    Png,
}

/// 一张传完的图。`columns/rows` 为 0 表示按像素尺寸自动占格。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KittyImage {
    pub image_id: u32,
    pub format: KittyFormat,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub columns: u32,
    pub rows: u32,
    pub keep_cursor: bool,
    pub place: bool,
    pub data: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct KittyHit {
    /// 命令终结符之后的偏移（本次 `scan` 缓冲区内）。
    pub end: usize,
    pub result: Result<KittyImage, String>,
}

pub(crate) struct KittyStream {
    parser: Parser,
    /// 待回写 PTY 的查询回应。
    replies: Vec<Vec<u8>>,
}

impl Default for KittyStream {
    fn default() -> Self {
        Self {
            parser: Parser {
                scanner: Scanner::default(),
                pending: None,
            },
            replies: Vec::new(),
        }
    }
}

impl KittyStream {
    pub(crate) fn scan(&mut self, bytes: &[u8]) -> Vec<KittyHit> {
        let mut hits = Vec::new();
        for (index, &byte) in bytes.iter().enumerate() {
            let Some(result) = self.parser.advance(byte) else {
                continue;
            };
            let result = match result {
                // 查询不当图片上报，只记一条回应等读线程回写。
                Ok(transfer) if transfer.control.action == Action::Query => {
                    let id = transfer.control.image_id;
                    // q≥1 静默 OK 回应。
                    if transfer.control.quiet >= 1 {
                        continue;
                    }
                    self.replies
                        .push(format!("\x1b_Gi={id};OK\x1b\\").into_bytes());
                    continue;
                }
                Ok(transfer) => Ok(convert(transfer)),
                Err(error) => Err(describe(&error)),
            };
            hits.push(KittyHit {
                end: index + 1,
                result,
            });
        }
        hits
    }

    /// 取走累积的查询回应。
    pub(crate) fn take_replies(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.replies)
    }
}

fn convert(transfer: super::Transfer) -> KittyImage {
    let control = transfer.control;
    KittyImage {
        image_id: control.image_id,
        format: match control.format {
            Format::Rgb => KittyFormat::Rgb,
            Format::Rgba => KittyFormat::Rgba,
            Format::Png => KittyFormat::Png,
        },
        width: control.width,
        height: control.height,
        columns: control.columns,
        rows: control.rows,
        keep_cursor: control.keep_cursor,
        place: control.action == Action::TransmitAndPlace,
        data: transfer.data,
    }
}

fn describe(error: &GraphicsError) -> String {
    format!("{error:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunked_image_across_scans_reports_end_offset() {
        let mut stream = KittyStream::default();
        // 1x1 RGBA，base64("\x01\x02\x03\x04") = AQIDBA==
        let first = b"ab\x1b_Ga=T,f=32,s=1,v=1,c=2,r=1,m=1;AQID\x1b\\";
        assert!(stream.scan(first).is_empty());
        let second = b"\x1b_Gm=0;BA==\x1b\\zz";
        let hits = stream.scan(second);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].end, second.len() - 2);
        let image = hits[0].result.as_ref().expect("应解析成功");
        assert!(image.place);
        assert_eq!((image.columns, image.rows), (2, 1));
        assert_eq!(image.data, vec![1, 2, 3, 4]);
    }

    #[test]
    fn query_yields_reply_not_image() {
        let mut stream = KittyStream::default();
        let hits = stream.scan(b"\x1b_Ga=q,i=7,s=1,v=1,f=32;AQIDBA==\x1b\\");
        assert!(hits.is_empty());
        assert_eq!(stream.take_replies(), vec![b"\x1b_Gi=7;OK\x1b\\".to_vec()]);
        assert!(stream.take_replies().is_empty());
    }

    #[test]
    fn quiet_query_suppresses_ok_reply() {
        let mut stream = KittyStream::default();
        let hits = stream.scan(b"\x1b_Ga=q,i=7,q=1,s=1,v=1,f=32;AQIDBA==\x1b\\");
        assert!(hits.is_empty());
        assert!(stream.take_replies().is_empty());
    }

    #[test]
    fn plain_output_produces_no_hits() {
        let mut stream = KittyStream::default();
        assert!(
            stream
                .scan(b"hello \x1b]133;A\x07 \x1b_Xfoo\x1b\\")
                .is_empty()
        );
    }
}
