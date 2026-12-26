//! The width and height of an image, read from the start of its file. Nothing is decoded, and a file that is not
//! understood has no size.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// The size of the image in `path`, as a browser shows it. Kept by path and time of change: one image is on many
/// pages, and `serve` builds again and again.
pub fn size_of(path: &Path) -> Option<(u32, u32)> {
    type Seen = HashMap<PathBuf, (SystemTime, Option<(u32, u32)>)>;
    static SEEN: OnceLock<Mutex<Seen>> = OnceLock::new();
    let seen = SEEN.get_or_init(Mutex::default);
    let changed = std::fs::metadata(path).ok()?.modified().ok()?;
    if let Some((at, size)) = seen.lock().unwrap().get(path)
        && *at == changed
    {
        return *size;
    }
    let found = std::fs::read(path).ok().and_then(|bytes| size(&bytes));
    seen.lock().unwrap().insert(path.to_path_buf(), (changed, found));
    found
}

fn be16(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?)))
}

fn le16(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?)))
}

fn le24(b: &[u8], at: usize) -> Option<u32> {
    let b = b.get(at..at + 3)?;
    Some(u32::from(b[0]) | u32::from(b[1]) << 8 | u32::from(b[2]) << 16)
}

/// PNG, GIF, JPEG and WebP, and an SVG that says its width and height in pixels.
pub fn size(b: &[u8]) -> Option<(u32, u32)> {
    let found = if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        let n = |at: usize| Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?));
        (n(16)?, n(20)?)
    } else if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        (le16(b, 6)?, le16(b, 8)?)
    } else if b.starts_with(b"\xff\xd8") {
        jpeg(b)?
    } else if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") {
        match b.get(12..16)? {
            b"VP8 " => (le16(b, 26)? & 0x3fff, le16(b, 28)? & 0x3fff),
            b"VP8L" => {
                let bits = u32::from_le_bytes(b.get(21..25)?.try_into().ok()?);
                ((bits & 0x3fff) + 1, (bits >> 14 & 0x3fff) + 1)
            }
            b"VP8X" => (le24(b, 24)? + 1, le24(b, 27)? + 1),
            _ => return None,
        }
    } else {
        svg(std::str::from_utf8(b).ok()?)?
    };
    (found.0 > 0 && found.1 > 0).then_some(found)
}

/// The size in the frame header. A camera may have saved the picture on its side and said so in Exif: then a browser
/// turns it, and the width is the height.
fn jpeg(b: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    let mut turned = false;
    loop {
        if *b.get(at)? != 0xff {
            return None;
        }
        let marker = *b.get(at + 1)?;
        if matches!(marker, 0xd0..=0xd9 | 0x01 | 0xff) {
            at += if marker == 0xff { 1 } else { 2 };
            continue;
        }
        let len = be16(b, at + 2)? as usize;
        let body = b.get(at + 4..at + 2 + len)?;
        if marker == 0xe1 && body.starts_with(b"Exif\0\0") {
            turned = orientation(&body[6..]).is_some_and(|o| (5..=8).contains(&o));
        }
        if matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
            let (height, width) = (be16(body, 1)?, be16(body, 3)?);
            return Some(if turned { (height, width) } else { (width, height) });
        }
        at += 2 + len;
    }
}

/// Tag 0x0112 of the first directory of a TIFF block.
fn orientation(tiff: &[u8]) -> Option<u32> {
    let little = match tiff.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let n16 = |at: usize| if little { le16(tiff, at) } else { be16(tiff, at) };
    let first = tiff.get(4..8)?;
    let first: [u8; 4] = first.try_into().ok()?;
    let dir = if little { u32::from_le_bytes(first) } else { u32::from_be_bytes(first) } as usize;
    (0..n16(dir)? as usize).map(|n| dir + 2 + n * 12).find(|&at| n16(at) == Some(0x0112)).and_then(|at| n16(at + 8))
}

/// `width` and `height` of the `<svg>` element, when both are plain numbers or in `px`. With a `viewBox` alone, or
/// other units, a browser decides the size from where the image is, and so it is left alone.
fn svg(text: &str) -> Option<(u32, u32)> {
    let tag = &text[text.find("<svg")?..];
    let tag = &tag[..tag.find('>')?];
    let attr = |name: &str| {
        let at = tag.match_indices(name).find(|(i, _)| tag[..*i].ends_with(char::is_whitespace))?.0;
        let rest = tag[at + name.len()..].trim_start().strip_prefix('=')?.trim_start();
        let quote = rest.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let value = rest[1..].split(quote).next()?.trim();
        let size: f64 = value.strip_suffix("px").unwrap_or(value).parse().ok()?;
        (1.0..100_000.0).contains(&size).then_some(size.round() as u32)
    };
    Some((attr("width")?, attr("height")?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_from_the_first_bytes() {
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x03\x20\0\0\x02\x58\x08\x06\0\0\0";
        assert_eq!(size(png), Some((800, 600)));
        assert_eq!(size(b"GIF89a\x40\x01\xf0\0\0\0\0"), Some((320, 240)));
        // A JPEG: an Exif block that says "on its side", a table, then the frame header.
        let exif = b"Exif\0\0MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0";
        let frame = b"\xff\xdb\0\x04\0\0\xff\xc0\0\x0b\x08\x01\xe0\x02\x80\x03\x01\x22\0";
        let mut jpeg = b"\xff\xd8\xff\xe1".to_vec();
        jpeg.extend(u16::try_from(exif.len() + 2).unwrap().to_be_bytes());
        jpeg.extend(exif);
        jpeg.extend(frame);
        assert_eq!(size(&jpeg), Some((480, 640)));
        assert_eq!(size(&[b"\xff\xd8".as_slice(), frame].concat()), Some((640, 480)));
        let webp = |kind: &[u8], rest: &[u8]| [b"RIFF\0\0\0\0WEBP".as_slice(), kind, b"\0\0\0\0", rest].concat();
        assert_eq!(size(&webp(b"VP8X", b"\0\0\0\0\x1f\x03\0\x57\x02\0")), Some((800, 600)));
        assert_eq!(size(&webp(b"VP8 ", b"\0\0\0\x9d\x01\x2a\x20\x03\x58\x02")), Some((800, 600)));
        assert_eq!(size(&webp(b"VP8L", b"\x2f\x1f\xc3\x95\0")), Some((800, 600)));
    }

    #[test]
    fn an_svg_with_a_size_and_what_has_none() {
        assert_eq!(size(b"<?xml version=\"1.0\"?>\n<svg xmlns=\"x\" width=\"24\" height='16.4px'>"), Some((24, 16)));
        // Only a viewBox, a percentage, a stroke-width: the page decides.
        assert_eq!(size(b"<svg viewBox=\"0 0 24 24\">"), None);
        assert_eq!(size(b"<svg width=\"100%\" height=\"40\">"), None);
        assert_eq!(size(b"<svg stroke-width=\"2\" height=\"40\">"), None);
        // Cut short, empty, or something else.
        assert_eq!(size(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0"), None);
        assert_eq!(size(b"\xff\xd8\xff\xc0\0"), None);
        assert_eq!(size(b""), None);
        assert_eq!(size(b"\0\0\0\x1cftypavif"), None);
    }
}
