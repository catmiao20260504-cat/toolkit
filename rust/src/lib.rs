// Port of src/lang/encoding.c from heisz/toolkit (MIT, Copyright (C) 1997-2026 J.M. Heisz)
use std::io::Write;
pub fn json(s: &[u8]) -> Vec<u8> {
    let cont = |i: usize| s.get(i).map_or(false, |b| b & 0xC0 == 0x80);
    let low = |i: usize| (s[i] & 0x3F) as u32;
    let mut o = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        i += 1;
        match c {
            0x80..=0xFF => {
                let mut cp = None;
                if c >= 0xC0 && cont(i) {
                    if c < 0xE0 {
                        cp = Some(((c & 0x1F) as u32) << 6 | low(i));
                        i += 1;
                    } else if cont(i + 1) {
                        if c < 0xF0 {
                            cp = Some(((c & 0x0F) as u32) << 12 | low(i) << 6 | low(i + 1));
                            i += 2;
                        } else if cont(i + 2) {
                            let u = ((c & 7) as u32) << 18 | low(i) << 12 | low(i + 1) << 6 | low(i + 2);
                            i += 3;
                            if c <= 0xF4 && (0x10000..=0x10FFFF).contains(&u) { cp = Some(u) }
                        }
                    }
                }
                match cp {
                    None => o.extend_from_slice(b"\\u001A"),
                    Some(u) if u >= 0x10000 => {
                        let v = u - 0x10000;
                        write!(o, "\\u{:04X}\\u{:04X}", 0xD800 | v >> 10, 0xDC00 | v & 0x3FF).unwrap()
                    }
                    Some(u) => write!(o, "\\u{:04X}", u).unwrap(),
                }
            }
            b'"' | b'\\' | b'/' => o.extend_from_slice(&[b'\\', c]),
            8 => o.extend_from_slice(b"\\b"),
            12 => o.extend_from_slice(b"\\f"),
            b'\n' => o.extend_from_slice(b"\\n"),
            b'\r' => o.extend_from_slice(b"\\r"),
            b'\t' => o.extend_from_slice(b"\\t"),
            0..=31 => write!(o, "\\u00{:02X}", c).unwrap(),
            _ => o.push(c),
        }
    }
    o
}
pub fn xml(s: &[u8], attr: bool, canon: bool) -> Vec<u8> {
    let mut o = Vec::new();
    for &c in s {
        let esc: Option<&str> = match c {
            b'&' => Some("&amp;"),
            b'<' => Some("&lt;"),
            b'>' if !(attr && canon) => Some("&gt;"),
            b'"' if attr => Some("&quot;"),
            b'\'' if attr && !canon => Some("&apos;"),
            b'\t' if attr && canon => Some("&#x9;"),
            b'\n' if attr && canon => Some("&#xA;"),
            b'\r' if canon => Some("&#xD;"),
            _ => None,
        };
        match esc { Some(e) => o.extend_from_slice(e.as_bytes()), None => o.push(c) }
    }
    o
}
pub fn uri(s: &[u8]) -> Vec<u8> {
    let mut o = Vec::new();
    for &c in s {
        if c.is_ascii_alphanumeric() || b"-._~".contains(&c) { o.push(c) }
        else { write!(o, "%{:02X}", c).unwrap() }
    }
    o
}
pub fn unuri(s: &[u8]) -> Vec<u8> {
    let hex = |b: u8| (b as char).to_digit(16);
    let mut o = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'%' && i + 2 < s.len() {
            if let (Some(h), Some(l)) = (hex(s[i + 1]), hex(s[i + 2])) {
                o.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        o.push(s[i]);
        i += 1;
    }
    o
}
