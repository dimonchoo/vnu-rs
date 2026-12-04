use super::charrefs::{find_private_use, is_private_use};
use html5ever::tokenizer::Doctype;

#[derive(Default)]
pub struct SyntaxTracker {
    pub needs_scan: bool,
}

impl SyntaxTracker {
    #[inline]
    pub fn on_doctype(&mut self, d: &Doctype, doctype_seen: bool) {
        if self.needs_scan {
            return;
        }
        if doctype_seen
            || d.name.as_deref() != Some("html")
            || d.public_id.is_some()
            || d.system_id.is_some()
            || d.force_quirks
        {
            self.needs_scan = true;
        }
    }

    #[inline]
    /// `tag_end` is the byte offset just past the tag's `>`.
    pub fn on_start_tag(&mut self, name: &str, attrs: &[(String, String)], tag_end: usize) {
        if self.needs_scan {
            return;
        }
        if name.eq_ignore_ascii_case("image") {
            self.needs_scan = true;
            return;
        }
        // data-* is normal HTML. It is not a reason to rescan the whole document.
        for (_, val) in attrs {
            let b = val.as_bytes();
            if b.starts_with(b"=")
                || b.contains(&b'`')
                || b.contains(&b'<')
                || b.contains(&b'"')
                || find_private_use(val).is_some()
            {
                self.needs_scan = true;
                return;
            }
        }
        if name.eq_ignore_ascii_case("meta")
            && attrs.iter().any(|(k, _)| k.eq_ignore_ascii_case("charset"))
            && tag_end > 1024
        {
            self.needs_scan = true;
        }
    }

    #[inline]
    pub fn on_end_tag(&mut self, name: &str, is_void: bool) {
        if self.needs_scan {
            return;
        }
        if name.eq_ignore_ascii_case("br") || is_void {
            self.needs_scan = true;
        }
    }

    #[inline]
    pub fn on_characters(&mut self, s: &str, in_script_or_style: bool) {
        if self.needs_scan {
            return;
        }
        if in_script_or_style && s.contains("</") {
            self.needs_scan = true;
            return;
        }
        if memchr::memchr2(0, 0x0b, s.as_bytes()).is_some() {
            self.needs_scan = true;
            return;
        }
        if !s.is_ascii()
            && s.chars().any(|c| {
                let u = c as u32;
                (u > 0xFFFF && (u & 0xFFFE) == 0xFFFE) || is_private_use(c)
            })
        {
            self.needs_scan = true;
        }
    }

    /// Java warns about `--` inside a comment; a comment ending in `-` is
    /// followed by `-->`, which makes one too.
    #[inline]
    pub fn on_comment(&mut self, text: &str) {
        if text.contains("--") || text.ends_with('-') || find_private_use(text).is_some() {
            self.needs_scan = true;
        }
    }

    #[inline]
    pub fn on_parse_error(&mut self) {
        self.needs_scan = true;
    }

    #[inline]
    pub fn check_raw_script_step(&mut self, is_script_step: bool, html: &str) {
        if !self.needs_scan
            && is_script_step
            && (html.contains("</src>") || html.contains("</style>"))
        {
            self.needs_scan = true;
        }
    }
}
