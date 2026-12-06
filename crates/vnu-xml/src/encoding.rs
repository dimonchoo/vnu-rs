//! Character encodings: the labels the parser knows and their strict decoders.
//!
//! Spec: XML 1.0 4.3.3 Character Encoding in Entities and Appendix F. A decoder never
//! substitutes: bytes it cannot decode end the parse, as a draconian XML processor must.

/// The decoders. `Utf16` reads an optional byte order mark and defaults to big endian.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Codec {
    Utf8,
    Utf16,
    Utf16Be,
    Utf16Le,
    Latin1,
    Ascii,
    Windows1252,
}

/// What the parser knows of an encoding label.
#[derive(Debug, Clone, Copy)]
pub(crate) struct EncodingInfo {
    /// The preferred (IANA) name, lowercase.
    pub(crate) canonical: &'static str,
    pub(crate) codec: Codec,
    /// Whether ASCII bytes mean ASCII characters, so a declaration read as ASCII holds.
    pub(crate) ascii_superset: bool,
    /// The encoding HTML user agents decode this label as, when it differs.
    pub(crate) html_actual: Option<&'static str>,
}

const fn info(
    canonical: &'static str,
    codec: Codec,
    ascii_superset: bool,
    html_actual: Option<&'static str>,
) -> EncodingInfo {
    EncodingInfo {
        canonical,
        codec,
        ascii_superset,
        html_actual,
    }
}

/// Lowercase labels and the encoding each names.
const LABELS: &[(&[&str], EncodingInfo)] = &[
    (
        &["utf-8", "utf8", "unicode-1-1-utf-8"],
        info("utf-8", Codec::Utf8, true, None),
    ),
    (
        &["utf-16", "utf_16", "unicode"],
        info("utf-16", Codec::Utf16, false, None),
    ),
    (
        &["utf-16be", "utf_16be", "x-utf-16be"],
        info("utf-16be", Codec::Utf16Be, false, None),
    ),
    (
        &["utf-16le", "utf_16le", "x-utf-16le"],
        info("utf-16le", Codec::Utf16Le, false, None),
    ),
    (
        &[
            "iso-8859-1",
            "iso_8859-1",
            "iso8859_1",
            "iso_8859_1",
            "iso8859-1",
            "8859_1",
            "iso_8859-1:1987",
            "iso-ir-100",
            "latin1",
            "l1",
            "ibm819",
            "ibm-819",
            "cp819",
            "819",
            "csisolatin1",
        ],
        info("iso-8859-1", Codec::Latin1, true, Some("windows-1252")),
    ),
    (
        &[
            "us-ascii",
            "ascii",
            "us",
            "iso646-us",
            "iso-ir-6",
            "iso_646.irv:1991",
            "ansi_x3.4-1968",
            "ansi_x3.4-1986",
            "cp367",
            "ibm367",
            "646",
            "csascii",
            "default",
            "ascii7",
        ],
        info("us-ascii", Codec::Ascii, true, None),
    ),
    (
        &["windows-1252", "cp1252", "cp5348"],
        info("windows-1252", Codec::Windows1252, true, None),
    ),
];

/// The encoding a label names, if the parser supports it. `label` is lowercase.
pub(crate) fn lookup(label: &str) -> Option<EncodingInfo> {
    LABELS
        .iter()
        .find(|(labels, _)| labels.contains(&label))
        .map(|&(_, info)| info)
}

/// Windows-1252 bytes 0x80-0x9F; 0 marks the five unassigned bytes.
const WINDOWS_1252_HIGH: [u16; 32] = [
    0x20AC, 0, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0, 0x017D, 0, 0, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC,
    0x2122, 0x0161, 0x203A, 0x0153, 0, 0x017E, 0x0178,
];

/// Bytes the encoding cannot decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Malformed;

/// Why the next character could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Undecodable {
    Malformed,
    /// The input ends inside a character whose bytes so far are valid.
    Truncated,
}

impl From<Undecodable> for Malformed {
    fn from(_: Undecodable) -> Self {
        Malformed
    }
}

/// A decoded character: (units, bytes consumed, unit count).
type Decoded = Result<([u16; 2], usize, usize), Undecodable>;

/// Decodes a byte slice into UTF-16 units, a window at a time.
pub(crate) struct Decoder<'a> {
    bytes: &'a [u8],
    pos: usize,
    codec: Codec,
}

impl<'a> Decoder<'a> {
    pub(crate) fn new(bytes: &'a [u8], codec: Codec) -> Self {
        Decoder {
            bytes,
            pos: 0,
            codec,
        }
    }

    /// Fills `out` from the front with as many whole characters as fit and returns the
    /// count, or `None` at the end of the input. A malformed sequence met before `out` is
    /// full fails the whole call: what was decoded in it is lost. Like the Java decoder,
    /// input that ends inside a character fails only the call that starts there.
    pub(crate) fn read(&mut self, out: &mut [u16]) -> Result<Option<usize>, Malformed> {
        if self.codec == Codec::Utf16 && self.pos == 0 {
            self.codec = match self.bytes {
                [0xFF, 0xFE, ..] => Codec::Utf16Le,
                _ => Codec::Utf16Be,
            };
            if matches!(self.bytes, [0xFE, 0xFF, ..] | [0xFF, 0xFE, ..]) {
                self.pos = 2;
            }
        }
        if self.pos >= self.bytes.len() {
            return Ok(None);
        }
        let mut count = 0;
        while count < out.len() && self.pos < self.bytes.len() {
            let decoded = match self.codec {
                Codec::Utf8 => self.next_utf8(),
                Codec::Utf16 | Codec::Utf16Be => self.next_utf16(false),
                Codec::Utf16Le => self.next_utf16(true),
                Codec::Latin1 | Codec::Ascii | Codec::Windows1252 => self.next_single_byte(),
            };
            let (units, width, len) = match decoded {
                Ok(decoded) => decoded,
                Err(Undecodable::Truncated) if count > 0 => break,
                Err(error) => return Err(error.into()),
            };
            if count + len > out.len() {
                break;
            }
            out[count..count + len].copy_from_slice(&units[..len]);
            count += len;
            self.pos += width;
        }
        // Like the Java decoder, an impossible lead byte right after a full window is
        // reported in this call already.
        if self.codec == Codec::Utf8
            && matches!(self.bytes.get(self.pos), Some(&b) if (0x80..0xC2).contains(&b) || b > 0xF4)
        {
            return Err(Malformed);
        }
        Ok(Some(count))
    }

    /// The next character as (units, bytes consumed, unit count), without consuming it.
    fn next_utf8(&self) -> Decoded {
        let rest = &self.bytes[self.pos..];
        let lead = rest[0];
        let (width, min, init) = match lead {
            0x00..=0x7F => return Ok(([u16::from(lead), 0], 1, 1)),
            0xC2..=0xDF => (2, 0x80, u32::from(lead & 0x1F)),
            0xE0..=0xEF => (3, 0x800, u32::from(lead & 0x0F)),
            0xF0..=0xF4 => (4, 0x10000, u32::from(lead & 0x07)),
            _ => return Err(Undecodable::Malformed),
        };
        let tail = &rest[1..width.min(rest.len())];
        let mut code = init;
        for &b in tail {
            if b & 0xC0 != 0x80 {
                return Err(Undecodable::Malformed);
            }
            code = (code << 6) | u32::from(b & 0x3F);
        }
        if tail.len() + 1 < width {
            return Err(Undecodable::Truncated);
        }
        if code < min || (0xD800..=0xDFFF).contains(&code) || code > 0x10FFFF {
            return Err(Undecodable::Malformed);
        }
        Ok(split_code_point(code, width))
    }

    fn next_utf16(&self, little: bool) -> Decoded {
        let unit_at = |at: usize| -> Option<u16> {
            let pair = self.bytes.get(at..at + 2)?;
            Some(if little {
                u16::from_le_bytes([pair[0], pair[1]])
            } else {
                u16::from_be_bytes([pair[0], pair[1]])
            })
        };
        let first = unit_at(self.pos).ok_or(Undecodable::Truncated)?;
        match first {
            0xD800..=0xDBFF => match unit_at(self.pos + 2) {
                Some(second @ 0xDC00..=0xDFFF) => Ok(([first, second], 4, 2)),
                Some(_) => Err(Undecodable::Malformed),
                None => Err(Undecodable::Truncated),
            },
            0xDC00..=0xDFFF => Err(Undecodable::Malformed),
            _ => Ok(([first, 0], 2, 1)),
        }
    }

    fn next_single_byte(&self) -> Decoded {
        let byte = self.bytes[self.pos];
        let unit = match (self.codec, byte) {
            (_, 0x00..=0x7F) | (Codec::Latin1, _) => u16::from(byte),
            (Codec::Windows1252, 0x80..=0x9F) => {
                match WINDOWS_1252_HIGH[usize::from(byte - 0x80)] {
                    0 => return Err(Undecodable::Malformed),
                    mapped => mapped,
                }
            }
            (Codec::Windows1252, _) => u16::from(byte),
            _ => return Err(Undecodable::Malformed),
        };
        Ok(([unit, 0], 1, 1))
    }
}

/// A code point as UTF-16 units, with the byte width it was read from.
fn split_code_point(code: u32, width: usize) -> ([u16; 2], usize, usize) {
    match u16::try_from(code) {
        Ok(unit) => ([unit, 0], width, 1),
        Err(_) => {
            let offset = code - 0x10000;
            let high = 0xD800 | ((offset >> 10) & 0x3FF);
            let low = 0xDC00 | (offset & 0x3FF);
            // Both values are below 0xE000 by construction.
            ([high as u16, low as u16], width, 2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode_all(bytes: &[u8], codec: Codec, window: usize) -> Result<Vec<u16>, Malformed> {
        let mut decoder = Decoder::new(bytes, codec);
        let mut out = Vec::new();
        let mut buf = vec![0u16; window];
        while let Some(n) = decoder.read(&mut buf)? {
            out.extend_from_slice(&buf[..n]);
        }
        Ok(out)
    }

    #[test]
    fn utf8_round_trips_and_keeps_pairs_whole() {
        let text = "aé€😀b";
        let units: Vec<u16> = text.encode_utf16().collect();
        assert_eq!(decode_all(text.as_bytes(), Codec::Utf8, 4), Ok(units));
        let mut decoder = Decoder::new("ab😀".as_bytes(), Codec::Utf8);
        let mut buf = [0u16; 3];
        assert_eq!(decoder.read(&mut buf), Ok(Some(2)));
    }

    #[test]
    fn utf8_rejects_overlong_surrogate_and_truncated() {
        for bad in [
            &[0xC0, 0x80][..],
            &[0xED, 0xA0, 0x80],
            &[0xE2, 0x82],
            &[0xFF],
        ] {
            assert_eq!(decode_all(bad, Codec::Utf8, 8), Err(Malformed));
        }
    }

    #[test]
    fn truncated_tail_fails_only_the_next_call() {
        let mut decoder = Decoder::new(b"ab\xE2\x82", Codec::Utf8);
        let mut buf = [0u16; 8];
        assert_eq!(decoder.read(&mut buf), Ok(Some(2)));
        assert_eq!(decoder.read(&mut buf), Err(Malformed));
        let mut decoder = Decoder::new(b"ab\xE2\x41", Codec::Utf8);
        assert_eq!(decoder.read(&mut buf), Err(Malformed));
    }

    #[test]
    fn bad_lead_after_full_window_fails_that_window() {
        let mut decoder = Decoder::new(b"ab\xFF", Codec::Utf8);
        let mut buf = [0u16; 2];
        assert_eq!(decoder.read(&mut buf), Err(Malformed));
        let mut decoder = Decoder::new(b"ab\xC3\xA9", Codec::Utf8);
        assert_eq!(decoder.read(&mut buf), Ok(Some(2)));
    }

    #[test]
    fn utf16_and_single_byte_codecs() {
        assert_eq!(
            decode_all(&[0xFF, 0xFE, 0x61, 0x00], Codec::Utf16, 8),
            Ok(vec![0x61])
        );
        assert_eq!(decode_all(&[0x00, 0x61], Codec::Utf16Be, 8), Ok(vec![0x61]));
        assert_eq!(decode_all(&[0x00, 0xDC], Codec::Utf16Le, 8), Err(Malformed));
        assert_eq!(decode_all(&[0xE9], Codec::Latin1, 8), Ok(vec![0xE9]));
        assert_eq!(decode_all(&[0xE9], Codec::Ascii, 8), Err(Malformed));
        assert_eq!(decode_all(&[0x80], Codec::Windows1252, 8), Ok(vec![0x20AC]));
        assert_eq!(decode_all(&[0x81], Codec::Windows1252, 8), Err(Malformed));
    }

    #[test]
    fn labels_resolve_case_folded() {
        assert_eq!(lookup("latin1").map(|i| i.canonical), Some("iso-8859-1"));
        assert!(lookup("bogus-enc").is_none());
    }
}
