//! Where Java's input gets cut into the read buffers that
//! `nu.validator.htmlparser.io.HtmlInputStreamReader` fills for `Driver`.
//!
//! Java's tokenizer ends a `characters()` call at the end of every buffer, so a
//! text run that crosses one reaches the checkers in two pieces. The buffers
//! follow the bytes: the reader asks its input stream for 1024 bytes until the
//! charset boundary has passed and for 4096 after that, and decodes them into
//! the driver's 2048-unit buffer. A stream read returns no more than the stream
//! has at hand, which for a POSTed body is the rest of Jetty's network buffer.

/// `Driver.bufferSize`: UTF-16 units in one read buffer.
const DRIVER_BUFFER: usize = 2048;
/// `HtmlInputStreamReader.sniffingLimit`.
const SNIFFING_LIMIT: usize = 1024;
/// `HtmlInputStreamReader.byteArray.length`.
const BYTE_ARRAY: usize = 4096;
/// Jetty's network buffer: a read of a POSTed body stops at its end.
const JETTY_BUFFER: usize = 8192;

/// How the document's bytes reach Java's reader.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Transport {
    /// A file: every read gets all the bytes it asks for.
    #[default]
    File,
    /// The body of an HTTP POST to Java's web service. Jetty reads the request
    /// into 8192-byte buffers, and the first one also holds the request head
    /// (request line and headers, blank line included) of `head_len` bytes.
    Post { head_len: usize },
}

/// Java `InputStream.read` over the document's bytes.
struct InputStream {
    len: usize,
    pos: usize,
    /// Where the network buffer the stream reads from ends.
    segment_end: usize,
}

impl InputStream {
    fn new(len: usize, transport: Transport) -> Self {
        let segment_end = match transport {
            Transport::File => usize::MAX,
            Transport::Post { head_len } => JETTY_BUFFER.saturating_sub(head_len),
        };
        Self {
            len,
            pos: 0,
            segment_end,
        }
    }

    /// Bytes returned for a read of `want` bytes; 0 at the end of the stream.
    fn read(&mut self, want: usize) -> usize {
        if self.pos >= self.len {
            return 0;
        }
        while self.pos >= self.segment_end {
            self.segment_end += JETTY_BUFFER;
        }
        let num = want
            .min(self.segment_end - self.pos)
            .min(self.len - self.pos);
        self.pos += num;
        num
    }
}

/// Byte offsets in `source` where Java's read buffers end, the document's end
/// left out.
pub fn buffer_ends(source: &str, transport: Transport) -> Vec<usize> {
    let mut stream = InputStream::new(source.len(), transport);
    let mut ends = Vec::new();
    let mut charset_boundary_passed = false;
    // `byteBuffer.limit()` before a read: the bytes of a character that the last
    // read cut, kept at the front of `byteArray`.
    let mut kept = 0;
    let mut bytes_read = 0;
    // Where decoding has got to in the source.
    let mut decoded = 0;
    // Units in the read buffer being filled.
    let mut units = 0;
    loop {
        let read_len = if charset_boundary_passed {
            BYTE_ARRAY - kept
        } else {
            SNIFFING_LIMIT - kept
        };
        if stream.read(read_len) == 0 {
            break;
        }
        let whole = floor_char_boundary(source, stream.pos);
        if source.as_bytes()[decoded..whole].is_ascii() {
            // One unit a byte: the same ends as the loop below, without decoding.
            let mut at = decoded;
            while units + (whole - at) > DRIVER_BUFFER {
                at += DRIVER_BUFFER - units;
                ends.push(at);
                units = 0;
            }
            units += whole - at;
        } else {
            for (i, c) in source[decoded..whole].char_indices() {
                // OVERFLOW: the decoder stops where the next character no longer fits,
                // so a surrogate pair is never cut.
                if units + c.len_utf16() > DRIVER_BUFFER {
                    ends.push(decoded + i);
                    units = 0;
                }
                units += c.len_utf16();
            }
        }
        bytes_read += whole - decoded;
        decoded = whole;
        kept = stream.pos - whole;
        // UNDERFLOW
        if !charset_boundary_passed && bytes_read + kept >= SNIFFING_LIMIT {
            charset_boundary_passed = true;
        }
        // With no output the reader reads more bytes into the same buffer.
        if units > 0 {
            if whole < source.len() {
                ends.push(whole);
            }
            units = 0;
        }
    }
    ends
}

/// [`buffer_ends`] passed in source order.
#[derive(Debug, Default)]
pub struct BufferEnds {
    ends: Vec<usize>,
    /// Index of the first end not yet passed.
    next: usize,
}

impl BufferEnds {
    pub fn new(ends: Vec<usize>) -> Self {
        Self { ends, next: 0 }
    }

    /// Takes the ends in `start..stop`; ends before `start` are passed for good.
    pub fn take_in(&mut self, start: usize, stop: usize) -> &[usize] {
        while self.ends.get(self.next).is_some_and(|&end| end < start) {
            self.next += 1;
        }
        let from = self.next;
        while self.ends.get(self.next).is_some_and(|&end| end < stop) {
            self.next += 1;
        }
        &self.ends[from..self.next]
    }

    /// Takes the end at `at`: true when a read buffer ends there.
    pub fn take_at(&mut self, at: usize) -> bool {
        !self.take_in(at, at + 1).is_empty()
    }
}

fn floor_char_boundary(source: &str, at: usize) -> usize {
    (0..=at.min(source.len()))
        .rev()
        .find(|&i| source.is_char_boundary(i))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_read_1024_bytes_then_4096_at_a_time() {
        let source = "a".repeat(10_000);
        assert_eq!(
            buffer_ends(&source, Transport::File),
            vec![1024, 3072, 5120, 7168, 9216]
        );
    }

    #[test]
    fn a_post_read_stops_at_the_end_of_each_network_buffer() {
        let source = "a".repeat(20_000);
        // 8192 - 192 = 8000 body bytes in the first network buffer.
        assert_eq!(
            buffer_ends(&source, Transport::Post { head_len: 192 }),
            vec![
                1024, 3072, 5120, 7168, 8000, 10048, 12096, 14144, 16192, 18240
            ]
        );
    }

    #[test]
    fn a_character_cut_by_a_read_waits_for_the_next() {
        // 1023 ASCII bytes and a 2-byte character across the 1024th byte.
        let source = format!("{}é{}", "a".repeat(1023), "b".repeat(100));
        assert_eq!(buffer_ends(&source, Transport::File), vec![1023]);
    }

    #[test]
    fn a_surrogate_pair_does_not_fit_the_last_unit() {
        // The second read holds 2047 units, then a pair: the decoder stops before it.
        let source = format!("{}😀{}", "a".repeat(1024 + 2047), "a".repeat(10));
        assert_eq!(buffer_ends(&source, Transport::File), vec![1024, 3071]);
    }
}
