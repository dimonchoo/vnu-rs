//! Port of `nu.validator.checker.CspEnforcementChecker`: the resources of the
//! document are collected while it is parsed, and at its end each one is checked
//! against the policy of the last valid `<meta http-equiv=content-security-policy>`.
//!
//! The checker only knows a document URL through the SAX locator, which the web
//! service does not set, so `'self'` never matches and relative URLs are blocked.
//! v.Nu receives no HTTP header policy here either.

use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::rules::nesting::is_html;
use vnu_core::VNuMessage;
use vnu_csp::{FetchDirectiveKind, Policy, Url, parse_serialized_csp};

/// `CspEnforcementChecker.EVENT_HANDLERS`, in Java's order.
const EVENT_HANDLERS: &[&str] = &[
    "onabort",
    "onauxclick",
    "onbeforeinput",
    "onbeforematch",
    "onbeforetoggle",
    "onblur",
    "oncancel",
    "oncanplay",
    "oncanplaythrough",
    "onchange",
    "onclick",
    "onclose",
    "oncontextlost",
    "oncontextmenu",
    "oncontextrestored",
    "oncopy",
    "oncuechange",
    "oncut",
    "ondblclick",
    "ondrag",
    "ondragend",
    "ondragenter",
    "ondragleave",
    "ondragover",
    "ondragstart",
    "ondrop",
    "ondurationchange",
    "onemptied",
    "onended",
    "onerror",
    "onfocus",
    "onformdata",
    "ongotpointercapture",
    "oninput",
    "oninvalid",
    "onkeydown",
    "onkeypress",
    "onkeyup",
    "onload",
    "onloadeddata",
    "onloadedmetadata",
    "onloadstart",
    "onlostpointercapture",
    "onmousedown",
    "onmouseenter",
    "onmouseleave",
    "onmousemove",
    "onmouseout",
    "onmouseover",
    "onmouseup",
    "onpaste",
    "onpause",
    "onplay",
    "onplaying",
    "onpointercancel",
    "onpointerdown",
    "onpointerenter",
    "onpointerleave",
    "onpointermove",
    "onpointerout",
    "onpointerover",
    "onpointerrawupdate",
    "onpointerup",
    "onprogress",
    "onratechange",
    "onreset",
    "onresize",
    "onscroll",
    "onscrollend",
    "onsecuritypolicyviolation",
    "onseeked",
    "onseeking",
    "onselect",
    "onslotchange",
    "onstalled",
    "onsubmit",
    "onsuspend",
    "ontimeupdate",
    "ontoggle",
    "onvolumechange",
    "onwaiting",
    "onwheel",
];

/// `ResourceInfo.Type` with the fields each type uses.
enum Resource {
    ExternalScript {
        src: String,
        nonce: Option<String>,
        integrity: Option<String>,
    },
    InlineScript {
        nonce: Option<String>,
        content: String,
    },
    ScriptAttribute {
        name: &'static str,
        content: String,
    },
    ExternalStyle {
        href: String,
        nonce: Option<String>,
    },
    InlineStyle {
        nonce: Option<String>,
        content: String,
    },
    StyleAttribute {
        content: String,
    },
    /// `IMAGE`, `FRAME`, `OBJECT` and `MEDIA`, by the directive that governs them.
    Fetch {
        kind: FetchDirectiveKind,
        src: String,
    },
}

/// The text of a `script` or `style` element being collected.
struct InlineText {
    nonce: Option<String>,
    text: String,
    line: usize,
    col: usize,
}

#[derive(Default)]
pub struct CspRule {
    meta_policy: Option<Policy>,
    /// Each resource with the position of its start tag.
    resources: Vec<(Resource, usize, usize)>,
    script: Option<InlineText>,
    style: Option<InlineText>,
}

impl Rule for CspRule {
    fn name(&self) -> &'static str {
        "csp"
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        if is_html(ctx, &tag.name) {
            self.start_element(tag);
        }
        Vec::new()
    }

    fn on_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        let collected = match name {
            "script" => self.script.take(),
            "style" => self.style.take(),
            _ => None,
        };
        let Some(InlineText {
            nonce,
            text,
            line,
            col,
        }) = collected
        else {
            return Vec::new();
        };
        let content = java_trim(&text).to_string();
        if content.is_empty() {
            return Vec::new();
        }
        let resource = if name == "script" {
            Resource::InlineScript { nonce, content }
        } else {
            Resource::InlineStyle { nonce, content }
        };
        self.resources.push((resource, line, col));
        Vec::new()
    }

    fn on_characters(
        &mut self,
        _ctx: &ValidationContext,
        text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        for collected in [&mut self.script, &mut self.style].into_iter().flatten() {
            collected.text.push_str(text);
        }
        Vec::new()
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, _ctx: &ValidationContext) -> bool {
        self.script.is_some() || self.style.is_some()
    }

    fn on_finish(&mut self, _ctx: &ValidationContext) -> Vec<VNuMessage> {
        let resources = std::mem::take(&mut self.resources);
        let Some(policy) = &self.meta_policy else {
            return Vec::new();
        };
        resources
            .iter()
            .filter(|(resource, _, _)| !is_allowed(policy, resource))
            .map(|(resource, line, col)| {
                VNuMessage::warning(violation_message(resource), *line, *col)
            })
            .collect()
    }
}

impl CspRule {
    /// `startElement` for an element in the HTML namespace.
    fn start_element(&mut self, tag: &ElementContext) {
        let attr = |name: &str| attribute(tag, name);
        let non_empty = |name: &str| attr(name).filter(|v| !v.is_empty()).map(str::to_string);
        let owned = |name: &str| attr(name).map(str::to_string);
        let (line, col) = (tag.line, tag.col);
        let mut add = |resource| self.resources.push((resource, line, col));

        match tag.name.as_str() {
            "meta" => {
                let is_csp = attr("http-equiv")
                    .is_some_and(|v| v.eq_ignore_ascii_case("content-security-policy"));
                if let Some(content) = non_empty("content").filter(|_| is_csp) {
                    // A policy that does not parse leaves the previous one in force.
                    if let Ok((policy, _)) = parse_serialized_csp(&content) {
                        self.meta_policy = Some(policy);
                    }
                }
                return;
            }
            "script" => match non_empty("src") {
                Some(src) => add(Resource::ExternalScript {
                    src,
                    nonce: owned("nonce"),
                    integrity: owned("integrity"),
                }),
                None => self.script = Some(inline_text(owned("nonce"), line, col)),
            },
            "style" => self.style = Some(inline_text(owned("nonce"), line, col)),
            "link" => {
                let stylesheet =
                    attr("rel").is_some_and(|r| r.to_lowercase().contains("stylesheet"));
                if let Some(href) = non_empty("href").filter(|_| stylesheet) {
                    add(Resource::ExternalStyle {
                        href,
                        nonce: owned("nonce"),
                    });
                }
            }
            _ => {}
        }
        let fetch = match tag.name.as_str() {
            "img" => Some((FetchDirectiveKind::ImgSrc, "src")),
            "iframe" => Some((FetchDirectiveKind::FrameSrc, "src")),
            "object" => Some((FetchDirectiveKind::ObjectSrc, "data")),
            "embed" => Some((FetchDirectiveKind::ObjectSrc, "src")),
            "video" | "audio" => Some((FetchDirectiveKind::MediaSrc, "src")),
            _ => None,
        };
        if let Some((kind, name)) = fetch {
            if let Some(src) = non_empty(name) {
                add(Resource::Fetch { kind, src });
            }
        }
        if let Some(content) = non_empty("style") {
            add(Resource::StyleAttribute { content });
        }
        if tag.attrs.iter().any(|(name, _)| name.starts_with("on")) {
            for &name in EVENT_HANDLERS {
                if let Some(content) = non_empty(name) {
                    add(Resource::ScriptAttribute { name, content });
                }
            }
        }
    }
}

fn inline_text(nonce: Option<String>, line: usize, col: usize) -> InlineText {
    InlineText {
        nonce,
        text: String::new(),
        line,
        col,
    }
}

/// `atts.getValue("", name)`: attribute names match exactly.
fn attribute<'a>(tag: &'a ElementContext, name: &str) -> Option<&'a str> {
    tag.attrs
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// `String.trim()`: strips the characters up to U+0020 at both ends.
fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// `parseUrl` without a document URL: an absolute URL, or none. Java catches the
/// exception of a port that does not fit an `int` and treats it as no URL.
fn parse_url(src: &str) -> Option<Url> {
    Url::parse(src).ok().flatten()
}

/// `isAllowedByPolicy` for the meta policy.
fn is_allowed(policy: &Policy, resource: &Resource) -> bool {
    match resource {
        Resource::ExternalScript {
            src,
            nonce,
            integrity,
        } => {
            // `catch (Exception e) { return true; }`: a check that throws
            // (a too-short `sha` token in `integrity`) allows the resource.
            policy
                .allows_external_script(
                    nonce.as_deref(),
                    integrity.as_deref(),
                    parse_url(src).as_ref(),
                    Some(true),
                    None,
                )
                .unwrap_or(true)
        }
        Resource::InlineScript { nonce, content } => {
            policy.allows_inline_script(nonce.as_deref(), Some(content), Some(true))
        }
        Resource::ScriptAttribute { content, .. } => {
            policy.allows_script_as_attribute(Some(content))
        }
        Resource::ExternalStyle { href, nonce } => {
            policy.allows_external_style(nonce.as_deref(), parse_url(href).as_ref(), None)
        }
        Resource::InlineStyle { nonce, content } => {
            policy.allows_inline_style(nonce.as_deref(), Some(content))
        }
        Resource::StyleAttribute { content } => policy.allows_style_as_attribute(Some(content)),
        Resource::Fetch { kind, src } => policy.allows_fetch(*kind, parse_url(src).as_ref(), None),
    }
}

/// `buildViolationMessage` for the meta policy.
fn violation_message(resource: &Resource) -> String {
    const SOURCE: &str = "meta tag";
    match resource {
        Resource::ExternalScript { src, .. } => format!(
            "Resource violates Content Security Policy ({SOURCE}): external script “{}” blocked by “script-src” directive.",
            truncate(src)
        ),
        Resource::InlineScript { .. } => format!(
            "Inline script violates Content Security Policy ({SOURCE}): blocked by “script-src” directive (missing “‘unsafe-inline’” or nonce/hash)."
        ),
        Resource::ScriptAttribute { name, .. } => format!(
            "Event handler attribute “{name}” violates Content Security Policy ({SOURCE}): blocked by “script-src” directive."
        ),
        Resource::ExternalStyle { href, .. } => format!(
            "Resource violates Content Security Policy ({SOURCE}): external stylesheet “{}” blocked by “style-src” directive.",
            truncate(href)
        ),
        Resource::InlineStyle { .. } => format!(
            "Inline style violates Content Security Policy ({SOURCE}): blocked by “style-src” directive (missing “‘unsafe-inline’” or nonce/hash)."
        ),
        Resource::StyleAttribute { .. } => format!(
            "The “style” attribute violates Content Security Policy ({SOURCE}): blocked by “style-src” directive."
        ),
        Resource::Fetch { kind, src } => {
            let (what, directive) = match kind {
                FetchDirectiveKind::ImgSrc => ("image", "img-src"),
                FetchDirectiveKind::FrameSrc => ("frame", "frame-src"),
                FetchDirectiveKind::ObjectSrc => ("object/embed", "object-src"),
                _ => ("media", "media-src"),
            };
            format!(
                "Resource violates Content Security Policy ({SOURCE}): {what} “{}” blocked by “{directive}” directive.",
                truncate(src)
            )
        }
    }
}

/// `truncate(s, 50)`, counted in UTF-16 units like Java's `String`.
fn truncate(s: &str) -> String {
    const MAX_LEN: usize = 50;
    let units: Vec<u16> = s.encode_utf16().collect();
    if units.len() <= MAX_LEN {
        return s.to_string();
    }
    String::from_utf16_lossy(&units[..MAX_LEN - 3]) + "..."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_counts_utf16_units() {
        assert_eq!(truncate("short"), "short");
        let long = "a".repeat(51);
        assert_eq!(truncate(&long), format!("{}...", "a".repeat(47)));
        let astral = "\u{1F600}".repeat(26);
        assert_eq!(truncate(&astral).chars().count(), 23 + 1 + 3);
    }

    #[test]
    fn trims_like_java() {
        assert_eq!(java_trim("\u{1}\t x \u{a0}"), "x \u{a0}");
    }
}
