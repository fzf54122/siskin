//! Kitty 直传协议的解析层。PTY 接线前只由测试编译；这里不解码、存储或绘制图像。

use base64::{Engine as _, engine::general_purpose::STANDARD};

mod scanner;
mod stream;
pub(crate) use stream::{KittyFormat, KittyImage, KittyStream};
#[cfg(test)]
mod tests;

use scanner::{Event, Scanner};

const MAX_CONTROL: usize = 512;
const MAX_CHUNK_PAYLOAD: usize = 4096;
const MAX_BODY: usize = MAX_CONTROL + 1 + MAX_CHUNK_PAYLOAD;
const MAX_DIMENSION: u32 = 4096;
const MAX_IMAGE_BYTES: usize = MAX_DIMENSION as usize * MAX_DIMENSION as usize * 4;
const MAX_CHUNKS: usize = MAX_IMAGE_BYTES.div_ceil(MAX_CHUNK_PAYLOAD / 4 * 3);

#[derive(Debug, PartialEq, Eq)]
enum GraphicsError {
    ChunkTooLarge,
    TooManyChunks,
    InvalidControl,
    UnsupportedKey(char),
    DuplicateKey(char),
    InvalidValue(char),
    UnsupportedMedium(char),
    MissingImageId,
    MissingDimensions,
    DimensionsOutOfRange,
    InvalidPngHeader,
    InvalidBase64,
    WrongDataLength,
    ImageTooLarge,
    Interrupted,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Action {
    #[default]
    Transmit,
    TransmitAndPlace,
    Query,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Format {
    Rgb,
    #[default]
    Rgba,
    Png,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Control {
    action: Action,
    format: Format,
    image_id: u32,
    width: Option<u32>,
    height: Option<u32>,
    columns: u32,
    rows: u32,
    keep_cursor: bool,
    quiet: u8,
}

#[derive(Default)]
struct Header {
    control: Control,
    keys: u64,
    more: bool,
}

impl Header {
    fn parse(bytes: &[u8]) -> Result<Self, GraphicsError> {
        let mut header = Self::default();
        if bytes.is_empty() {
            return Ok(header);
        }
        for field in bytes.split(|&byte| byte == b',') {
            let [key, b'=', value @ ..] = field else {
                return Err(GraphicsError::InvalidControl);
            };
            if value.is_empty() || !key.is_ascii_alphabetic() {
                return Err(GraphicsError::InvalidControl);
            }
            let bit = key_bit(*key);
            if header.keys & bit != 0 {
                return Err(GraphicsError::DuplicateKey(char::from(*key)));
            }
            header.apply(*key, value)?;
            header.keys |= bit;
        }
        Ok(header)
    }

    fn apply(&mut self, key: u8, value: &[u8]) -> Result<(), GraphicsError> {
        let invalid = || GraphicsError::InvalidValue(char::from(key));
        let number = || {
            if !value.iter().all(u8::is_ascii_digit) {
                return Err(invalid());
            }
            std::str::from_utf8(value)
                .ok()
                .and_then(|text| text.parse::<u32>().ok())
                .ok_or_else(invalid)
        };
        match (key, value) {
            (b'a', b"t") => self.control.action = Action::Transmit,
            (b'a', b"T") => self.control.action = Action::TransmitAndPlace,
            (b'a', b"q") => self.control.action = Action::Query,
            (b'f', b"24") => self.control.format = Format::Rgb,
            (b'f', b"32") => self.control.format = Format::Rgba,
            (b'f', b"100") => self.control.format = Format::Png,
            (b't', b"d") => {}
            (b't', [medium @ (b'f' | b't' | b's')]) => {
                return Err(GraphicsError::UnsupportedMedium(char::from(*medium)));
            }
            (b'm', [bit @ b'0'..=b'1']) => self.more = *bit == b'1',
            (b'C', [bit @ b'0'..=b'1']) => self.control.keep_cursor = *bit == b'1',
            (b'q', [quiet @ b'0'..=b'2']) => self.control.quiet = *quiet - b'0',
            (b'i', _) => self.control.image_id = number()?,
            (b's', _) => self.control.width = Some(number()?),
            (b'v', _) => self.control.height = Some(number()?),
            (b'c', _) => self.control.columns = number()?,
            (b'r', _) => self.control.rows = number()?,
            (b'a' | b'f' | b't' | b'm' | b'C' | b'q', _) => return Err(invalid()),
            _ => return Err(GraphicsError::UnsupportedKey(char::from(key))),
        }
        Ok(())
    }

    fn is_continuation(&self) -> bool {
        self.has(b'm') && self.keys & !(key_bit(b'm') | key_bit(b'q')) == 0
    }

    fn has(&self, key: u8) -> bool {
        self.keys & key_bit(key) != 0
    }
}

const fn key_bit(key: u8) -> u64 {
    1 << (key - b'A')
}

#[derive(Debug, PartialEq, Eq)]
struct Transfer {
    control: Control,
    data: Vec<u8>,
}

struct Pending {
    transfer: Transfer,
    expected: Option<usize>,
    chunks: usize,
}

impl Pending {
    fn new(control: Control) -> Result<Self, GraphicsError> {
        if control.action == Action::Query && control.image_id == 0 {
            return Err(GraphicsError::MissingImageId);
        }
        let expected = match control.format {
            Format::Png => None,
            Format::Rgb | Format::Rgba => {
                let (Some(width), Some(height)) = (control.width, control.height) else {
                    return Err(GraphicsError::MissingDimensions);
                };
                check_dimensions(width, height)?;
                let channels = if control.format == Format::Rgb { 3 } else { 4 };
                Some(width as usize * height as usize * channels)
            }
        };
        Ok(Self {
            transfer: Transfer {
                control,
                data: Vec::new(),
            },
            expected,
            chunks: 0,
        })
    }

    fn append(&mut self, payload: &[u8], more: bool) -> Result<(), GraphicsError> {
        if self.chunks == MAX_CHUNKS {
            return Err(GraphicsError::TooManyChunks);
        }
        let padding = payload
            .iter()
            .rev()
            .take_while(|&&byte| byte == b'=')
            .count();
        let groups = payload.len() / 4;
        if !payload.len().is_multiple_of(4) || padding > 2 || (more && padding != 0) {
            return Err(GraphicsError::InvalidBase64);
        }
        let next_len = self.transfer.data.len() + groups * 3 - padding;
        if next_len > MAX_IMAGE_BYTES {
            return Err(GraphicsError::ImageTooLarge);
        }
        if let Some(expected) = self.expected
            && (next_len > expected || (!more && next_len != expected))
        {
            return Err(GraphicsError::WrongDataLength);
        }
        STANDARD
            .decode_vec(payload, &mut self.transfer.data)
            .map_err(|_| GraphicsError::InvalidBase64)?;
        self.chunks += 1;
        Ok(())
    }

    fn finish(mut self) -> Result<Transfer, GraphicsError> {
        if self.transfer.control.format == Format::Png {
            let (width, height) = png_dimensions(&self.transfer.data)?;
            check_dimensions(width, height)?;
            self.transfer.control.width = Some(width);
            self.transfer.control.height = Some(height);
        }
        Ok(self.transfer)
    }
}

fn check_dimensions(width: u32, height: u32) -> Result<(), GraphicsError> {
    if !(1..=MAX_DIMENSION).contains(&width) || !(1..=MAX_DIMENSION).contains(&height) {
        return Err(GraphicsError::DimensionsOutOfRange);
    }
    Ok(())
}

fn png_dimensions(data: &[u8]) -> Result<(u32, u32), GraphicsError> {
    let Some(header) = data.strip_prefix(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR") else {
        return Err(GraphicsError::InvalidPngHeader);
    };
    let [a, b, c, d, e, f, g, h, _, _, _, _, _, _, _, _, _, ..] = *header else {
        return Err(GraphicsError::InvalidPngHeader);
    };
    Ok((
        u32::from_be_bytes([a, b, c, d]),
        u32::from_be_bytes([e, f, g, h]),
    ))
}

#[derive(Default)]
struct Parser {
    scanner: Scanner,
    pending: Option<Pending>,
}

impl Parser {
    fn advance(&mut self, byte: u8) -> Option<Result<Transfer, GraphicsError>> {
        match self.scanner.advance(byte)? {
            Event::Command(body) => self.parse_command(&body).transpose(),
            Event::Rejected(err) => {
                self.pending = None;
                Some(Err(err))
            }
        }
    }

    fn parse_command(&mut self, body: &[u8]) -> Result<Option<Transfer>, GraphicsError> {
        let previous = self.pending.take();
        let (header, payload) = match body.iter().position(|&byte| byte == b';') {
            Some(index) => (&body[..index], &body[index + 1..]),
            None => (body, &[][..]),
        };
        if header.len() > MAX_CONTROL || payload.len() > MAX_CHUNK_PAYLOAD {
            return Err(GraphicsError::ChunkTooLarge);
        }
        let header = Header::parse(header)?;
        let more = header.more;
        let mut transfer = if let Some(mut pending) = previous {
            if !header.is_continuation() {
                return Err(GraphicsError::Interrupted);
            }
            if header.has(b'q') {
                pending.transfer.control.quiet = header.control.quiet;
            }
            pending
        } else {
            Pending::new(header.control)?
        };
        transfer.append(payload, more)?;
        if more {
            self.pending = Some(transfer);
            return Ok(None);
        }
        transfer.finish().map(Some)
    }
}
