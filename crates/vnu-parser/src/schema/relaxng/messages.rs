//! The text of RELAX NG errors, as v.Nu's `MessageEmitterAdapter.rngMessageText`
//! writes it for HTML documents (`html` is true, so names never get a namespace
//! label). Code segments become “…” as in the JSON output.

use super::datatypes::java_hash_order;
use super::namespaces::namespace_label;
use crate::rules::normalization::is_composing;
use crate::schema::xml_events::XML_NS;
use std::borrow::Cow;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
use vnu_relaxng::{DatatypeErrors, Name, PatternValidator, ValidationError};

/// `MessageEmitterAdapter.TRANSPARENT_ELEMENTS`.
const TRANSPARENT_ELEMENTS: &[&str] = &[
    "a", "ins", "del", "object", "video", "audio", "canvas", "map", "slot",
];

/// `CharacterUtil.PRUDENT`: controls but tab, LF and CR, U+007F to U+009F, U+FDD0
/// to U+FDDF and U+FEFF. Java keeps U+FFFE and U+FFFF (its FIXME).
fn is_prudently_scrubbed(c: char) -> bool {
    matches!(c, '\0'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{7F}'..='\u{9F}')
        || matches!(c, '\u{FDD0}'..='\u{FDDF}' | '\u{FEFF}')
}

/// `MessageEmitterAdapter.scrub`: drops the characters `CharacterUtil.PRUDENT`
/// matches, puts a space before a leading composing character and normalizes
/// to NFC.
fn scrub(s: &str) -> Cow<'_, str> {
    let starts_composing = s.chars().next().is_some_and(is_composing);
    if !starts_composing
        && !s.chars().any(is_prudently_scrubbed)
        && is_nfc_quick(s.chars()) == IsNormalized::Yes
    {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 1);
    out.extend(s.chars().filter(|&c| !is_prudently_scrubbed(c)));
    if out.chars().next().is_some_and(is_composing) {
        out.insert(0, ' ');
    }
    Cow::Owned(out.nfc().collect())
}

/// `emitStringWithQurlyQuotes`: the scrubbed text, each part between the
/// outermost “ and ” scrubbed again; a “ left open is closed at the end.
pub(crate) fn push_qurly(out: &mut String, message: &str) {
    let message = scrub(message);
    let mut depth = 0usize;
    let mut start = 0;
    for (i, c) in message.char_indices() {
        let opens = c == '“';
        if opens {
            depth += 1;
        } else if c == '”' && depth > 0 {
            depth -= 1;
        } else {
            continue;
        }
        if depth == usize::from(opens) {
            out.push_str(&scrub(&message[start..i]));
            out.push(c);
            start = i + c.len_utf8();
        }
    }
    out.push_str(&scrub(&message[start..]));
    if depth > 0 {
        out.push('”');
    }
}

struct Text<'a> {
    out: String,
    v: &'a PatternValidator,
    /// `MessageEmitterAdapter.html`: HTML wording, without namespaces.
    html: bool,
}

impl Text<'_> {
    /// `messageTextString(handler, chars, capitalize)`.
    fn s(&mut self, text: &str, capitalize: bool) {
        let mut chars = text.chars();
        match chars.next() {
            Some(c) if capitalize && c.is_ascii_lowercase() => {
                self.out.push(c.to_ascii_uppercase());
                self.out.push_str(chars.as_str());
            }
            _ => self.out.push_str(text),
        }
    }

    /// `codeString`.
    fn code(&mut self, text: &str) {
        self.out.push('“');
        self.out.push_str(text);
        self.out.push('”');
    }

    /// `element(handler, name, atSentenceStart)`: in XML wording, with the name of
    /// its namespace before it or the namespace itself after it.
    fn element(&mut self, name: Name, at_sentence_start: bool) {
        self.named("element ", name, self.html, at_sentence_start);
    }

    /// `attribute(handler, attributeName, elementName, atSentenceStart)`: like
    /// [`Self::element`], but with no namespace name for unnamespaced attributes and
    /// an `xml:` prefix for those in the XML namespace.
    fn attribute(&mut self, name: Name, at_sentence_start: bool) {
        let ns = self.v.namespace_uri(name);
        if ns == XML_NS && !self.html {
            self.s("attribute ", at_sentence_start);
            let local = format!("xml:{}", self.v.local_name(name));
            self.code(&local);
            return;
        }
        self.named(
            "attribute ",
            name,
            self.html || ns.is_empty(),
            at_sentence_start,
        );
    }

    fn named(&mut self, kind: &str, name: Name, plain: bool, at_sentence_start: bool) {
        let local = self.v.local_name(name).to_string();
        let ns = self.v.namespace_uri(name).to_string();
        match namespace_label(&ns).filter(|_| !plain) {
            Some(label) => {
                self.s(label, at_sentence_start);
                self.s(" ", false);
                self.s(kind, false);
                self.code(&local);
            }
            None => {
                self.s(kind, at_sentence_start);
                self.code(&local);
                if !plain {
                    self.s(" from namespace ", false);
                    self.code(&ns);
                }
            }
        }
    }

    fn list(&mut self, names: impl IntoIterator<Item = impl AsRef<str>>) {
        let mut first = true;
        for name in names {
            if !first {
                self.s(", ", false);
            }
            first = false;
            self.code(name.as_ref());
        }
    }

    /// The "one or more of the following child elements" tail. Like Java, "frameset"
    /// is left out for HTML elements but the comma before the next name is not.
    fn one_of_child_elements(
        &mut self,
        current: Name,
        missing: &std::collections::BTreeSet<String>,
    ) {
        self.s(
            " is missing a required instance of one or more of the following child elements: ",
            false,
        );
        let html = self.v.namespace_uri(current) == "http://www.w3.org/1999/xhtml";
        let mut iter = missing.iter().peekable();
        while let Some(name) = iter.next() {
            if !(html && name == "frameset") {
                self.code(name);
                if iter.peek().is_some() {
                    self.s(", ", false);
                }
            }
        }
        self.s(".", false);
    }

    /// `emitDatatypeErrors`: the errors in `HashMap` iteration order, each as its
    /// segments (literals quoted) or, for a plain `DatatypeException`, its message.
    fn datatype_errors(&mut self, errors: &DatatypeErrors) {
        if errors.is_empty() {
            self.s(".", false);
            return;
        }
        let typo_info = errors.iter().any(|(_, e)| {
            e.warning && e.message.as_deref().is_some_and(|m| m.contains("Typo for"))
        });
        if !typo_info {
            self.s(":", false);
        }
        for i in java_hash_order(errors.iter().map(|(key, _)| key.as_str()), 16) {
            let e = &errors[i].1;
            if !typo_info {
                self.s(" ", false);
            }
            if e.segments.is_empty() {
                push_qurly(&mut self.out, e.message.as_deref().unwrap_or(""));
            }
            for (i, segment) in e.segments.iter().enumerate() {
                if i % 2 == 0 {
                    push_qurly(&mut self.out, segment);
                } else {
                    self.code(&scrub(segment));
                }
            }
        }
    }
}

/// True for `BadAttributeValueException`s that v.Nu reports as warnings
/// (`isRoleDirectoryWarning`).
pub fn is_role_directory_warning(v: &PatternValidator, e: &ValidationError) -> bool {
    matches!(e, ValidationError::BadAttributeValue { attribute, value, .. }
        if value == "directory" && v.local_name(*attribute) == "role")
}

/// True for a bad value whose datatype error is a "Typo for" warning: v.Nu reports
/// it as an info message.
pub fn is_typo_info(e: &ValidationError) -> bool {
    matches!(e, ValidationError::BadAttributeValue { errors, .. }
        if errors.iter().any(|(_, ex)| ex.warning
            && ex.message.as_deref().is_some_and(|m| m.contains("Typo for"))))
}

/// True when the error is reported as a warning ("Potentially bad value").
pub fn is_warning(e: &ValidationError) -> bool {
    matches!(e, ValidationError::BadAttributeValue { errors, .. }
        if errors.iter().any(|(_, ex)| ex.warning))
}

/// `MessageEmitterAdapter` quotes a bad attribute value only when it is shorter than 200
/// UTF-16 code units (`getAttributeValue().length() < 200`), in both `rngMessageText` and
/// `vnuBadAttrValueMessageText`.
pub fn shows_attribute_value(value: &str) -> bool {
    value.encode_utf16().count() < 200
}

/// `vnuBadAttrValueMessageText` (the `VnuBadAttrValueException` raised by `Assertions`):
/// "Bad value “v” for attribute “a” on element “e”: detail", where `element` is the
/// [`element_phrase`] (`element “e”`).
pub fn vnu_bad_attr_value_text(
    element: &str,
    attribute: &str,
    value: &str,
    detail: &str,
) -> String {
    let quoted = if shows_attribute_value(value) {
        format!("“{value}”")
    } else {
        String::new()
    };
    let mut text = format!("Bad value {quoted} for attribute “{attribute}” on {element}: ");
    push_qurly(&mut text, detail);
    text
}

/// Java's `element(name, atSentenceStart)` for a rule message: `element “name”`, with
/// the name of `namespace` first (`XHTML element “name”`) in XML wording, where the
/// caller passes the element's namespace.
pub fn element_phrase(name: &str, namespace: Option<&str>, at_sentence_start: bool) -> String {
    match namespace.and_then(namespace_label) {
        Some(label) => format!("{label} element “{name}”"),
        None if at_sentence_start => format!("Element “{name}”"),
        None => format!("element “{name}”"),
    }
}

/// "Text not allowed in element “e” in this context." as the document shows it, where
/// `element` is the [`element_phrase`]: [`display_wording`] drops "element" in HTML
/// wording.
pub fn text_not_allowed_text(element: &str) -> String {
    display_wording(&format!("Text not allowed in {element} in this context.")).into_owned()
}

/// `rngMessageText`, in HTML wording or, for documents parsed as XML, in XML
/// wording.
pub fn message_text(v: &PatternValidator, e: &ValidationError, html: bool) -> String {
    let mut t = Text {
        out: String::with_capacity(96),
        v,
        html,
    };
    match e {
        ValidationError::BadAttributeValue {
            current,
            attribute,
            value,
            errors,
            ..
        } => {
            if is_warning(e) {
                t.s("Potentially bad value ", false);
            } else {
                t.s("Bad value ", false);
            }
            if shows_attribute_value(value) {
                t.code(value);
            }
            t.s(" for ", false);
            t.attribute(*attribute, false);
            t.s(" on ", false);
            t.element(*current, false);
            t.datatype_errors(errors);
        }
        ValidationError::ImpossibleAttributeIgnored {
            current, attribute, ..
        } => {
            t.attribute(*attribute, true);
            t.s(" not allowed on ", false);
            t.element(*current, false);
            t.s(" at this point.", false);
        }
        ValidationError::OnlyTextNotAllowed { current, .. } => {
            t.element(*current, true);
            t.s(
                " is not allowed to have content that consists solely of text.",
                false,
            );
        }
        ValidationError::OutOfContextElement { current, parent } => {
            t.element(*current, true);
            t.s(" not allowed", false);
            let mut parent_name = None;
            if let Some(parent) = parent {
                parent_name = Some(v.local_name(*parent).to_string());
                t.s(" as child of ", false);
                t.element(*parent, false);
            }
            t.s(
                " in this context. (Suppressing further errors from this subtree.)",
                false,
            );
            if let Some(p) = parent_name.filter(|p| TRANSPARENT_ELEMENTS.contains(&p.as_str())) {
                t.s(
                    &format!(
                        " Note: The “{p}” element has a transparent content model; its allowed content is inherited from its parent element."
                    ),
                    false,
                );
            }
        }
        ValidationError::RequiredAttributesMissingOneOf {
            current,
            attributes,
            ..
        } => {
            t.element(*current, true);
            t.s(
                " is missing one or more of the following attributes: ",
                false,
            );
            t.list(attributes);
            t.s(".", false);
        }
        ValidationError::RequiredAttributesMissing {
            current, attribute, ..
        } => {
            t.element(*current, true);
            t.s(" is missing required attribute ", false);
            t.code(attribute);
            t.s(".", false);
        }
        ValidationError::RequiredElementsMissing {
            missing, parent, ..
        } => match parent {
            None => t.s("Required elements missing.", false),
            Some(parent) => {
                t.element(*parent, true);
                match missing {
                    None => t.s(" is missing a required child element", false),
                    Some(m) => {
                        t.s(" is missing a required instance of child element ", false);
                        t.code(m);
                    }
                }
                t.s(".", false);
            }
        },
        ValidationError::StringNotAllowed {
            current,
            value,
            errors,
            ..
        } => {
            let typo_info = errors.iter().any(|(_, ex)| {
                ex.warning
                    && ex
                        .message
                        .as_deref()
                        .is_some_and(|m| m.contains("Typo for"))
            });
            if !typo_info {
                t.s("Bad character content ", false);
                t.code(value);
                t.s(" for ", false);
                t.element(*current, false);
            }
            t.datatype_errors(errors);
        }
        ValidationError::TextNotAllowed { current } => {
            t.s("Text not allowed in ", false);
            if let Some(current) = current {
                t.element(*current, false);
            }
            t.s(" in this context.", false);
        }
        ValidationError::UnfinishedElement {
            current, missing, ..
        } => {
            t.element(*current, true);
            t.s(" is missing a required instance of child element ", false);
            t.code(missing);
            t.s(".", false);
        }
        ValidationError::UnfinishedElementOneOf {
            current, missing, ..
        } => {
            t.element(*current, true);
            t.one_of_child_elements(*current, missing);
        }
        ValidationError::RequiredElementsMissingOneOf {
            current,
            missing,
            parent: Some(parent),
        } => {
            t.element(*parent, true);
            t.one_of_child_elements(*current, missing);
        }
        ValidationError::RequiredElementsMissingOneOf { parent: None, .. } => {
            t.s("Required elements missing.", false);
        }
        ValidationError::UnknownElement { current, parent } => {
            t.s("Unknown ", false);
            t.element(*current, false);
            t.s(" not allowed", false);
            if let Some(parent) = parent {
                t.s(" as child of ", false);
                t.element(*parent, false);
            }
            t.s(".", false);
        }
        ValidationError::SchemaAllowsNothing => {
            t.s(
                "Schema does not allow anything: it is equivalent to “<notAllowed/>”.",
                false,
            );
        }
    }
    t.out
}

/// `MessageEmitterAdapter.getDisplayMessageForRng` wording, which upstream's
/// TestRunner compares, from the [`message_text`] wording. The two differ for
/// out-of-context elements and text, and for bad values and bad character content
/// (no datatype details, never "Potentially"); every other message is returned as
/// it is.
pub fn display_wording(message: &str) -> Cow<'_, str> {
    // A "Typo for" info: TestRunner takes its getMessage(), which keeps the
    // `RelValue` detail (the only attribute datatype with typo infos).
    if let Some(rest) = message.strip_prefix("Potentially bad value “") {
        if let Some(at) = rest.find("” Typo for “") {
            let (names, typo) = rest.split_at(at + '”'.len_utf8());
            if names.contains("” for attribute “") && names.contains("” on element “") {
                return Cow::Owned(format!(
                    "Bad value “{names}: Bad list of link-type keywords: {typo}"
                ));
            }
        }
    }
    for prefix in ["Bad value “", "Potentially bad value “"] {
        if let Some(rest) = message.strip_prefix(prefix) {
            if let Some(end) = end_of_names(rest, &["” for attribute “", "” on element “"])
            {
                return Cow::Owned(format!("Bad value “{}.", &rest[..end]));
            }
        }
    }
    if let Some(rest) = message.strip_prefix("Bad character content “") {
        if let Some(end) = end_of_names(rest, &["” for element “"]) {
            return Cow::Owned(format!("Bad character content “{}.", &rest[..end]));
        }
    }
    const SUPPRESSING: &str = " in this context. (Suppressing further errors from this subtree.)";
    if let Some(at) = message.find(SUPPRESSING) {
        let (head, rest) = message.split_at(at);
        let note = &rest[SUPPRESSING.len()..];
        if head.starts_with("Element “") {
            let head = head.replacen(
                "” not allowed as child of element “",
                "” not allowed as child of “",
                1,
            );
            return Cow::Owned(format!("{head} in this context.{note}"));
        }
    }
    if let Some(rest) = message.strip_prefix("Text not allowed in element “") {
        if rest.ends_with("” in this context.") {
            return Cow::Owned(format!("Text not allowed in “{rest}"));
        }
    }
    Cow::Borrowed(message)
}

/// The byte offset just past the closing quote of the name that follows the last
/// of `separators`, found in order in `rest`, when a period or a colon follows it
/// (as in schema messages; hand-written rule messages are left alone).
fn end_of_names(rest: &str, separators: &[&str]) -> Option<usize> {
    let mut at = 0;
    for sep in separators {
        at += rest[at..].find(sep)? + sep.len();
    }
    let end = at + rest[at..].find('”')? + '”'.len_utf8();
    matches!(rest[end..].chars().next(), Some('.' | ':')).then_some(end)
}

#[cfg(test)]
mod tests {
    use super::display_wording;

    #[test]
    fn display_wording_matches_get_display_message() {
        assert_eq!(
            display_wording(
                "Element “div” not allowed as child of element “ul” in this context. (Suppressing further errors from this subtree.)"
            ),
            "Element “div” not allowed as child of “ul” in this context."
        );
        assert_eq!(
            display_wording(
                "Element “p” not allowed as child of element “a” in this context. (Suppressing further errors from this subtree.) Note: The “a” element has a transparent content model; its allowed content is inherited from its parent element."
            ),
            "Element “p” not allowed as child of “a” in this context. Note: The “a” element has a transparent content model; its allowed content is inherited from its parent element."
        );
        assert_eq!(
            display_wording("Text not allowed in element “ul” in this context."),
            "Text not allowed in “ul” in this context."
        );
        assert_eq!(display_wording("Stray end tag “p”."), "Stray end tag “p”.");
        assert_eq!(
            display_wording(
                "Potentially bad value “0004-02-29” for attribute “datetime” on element “del”: Year may be mistyped."
            ),
            "Bad value “0004-02-29” for attribute “datetime” on element “del”."
        );
        assert_eq!(
            display_wording(
                "Bad character content “x” for element “time”: The literal did not satisfy the format."
            ),
            "Bad character content “x” for element “time”."
        );
    }
}
