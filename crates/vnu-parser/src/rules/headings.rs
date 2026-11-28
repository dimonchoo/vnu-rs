use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct HeadingsRule {
    /// Java `sectioningElementPtrs`: (tag_name, has_heading, start tag line, column).
    section_stack: Vec<(String, bool, usize, usize)>,
    current_heading: Option<HeadingCapture>,
    has_level_1: bool,
    /// Java reports the missing level 1 at the first heading.
    first_heading: Option<(usize, usize)>,
    last_heading: Option<(String, usize)>,
}

struct HeadingCapture {
    line: usize,
    col: usize,
    has_content: bool,
}

impl Rule for HeadingsRule {
    fn name(&self) -> &'static str {
        "headings"
    }

    fn reset(&mut self) {
        self.section_stack.clear();
        self.current_heading = None;
        self.has_level_1 = false;
        self.first_heading = None;
        self.last_heading = None;
    }

    fn interested_in_start_tag(&self, tag: &ElementContext) -> bool {
        let n = tag.name.as_str();
        (n.len() == 2
            && (n.as_bytes()[0] == b'h' || n.as_bytes()[0] == b'H')
            && (b'1'..=b'6').contains(&n.as_bytes()[1]))
            || n.eq_ignore_ascii_case("article")
            || n.eq_ignore_ascii_case("section")
            || n.eq_ignore_ascii_case("aside")
            || n.eq_ignore_ascii_case("nav")
            || (self.current_heading.is_some() && n.eq_ignore_ascii_case("img"))
    }

    fn on_start_tag(&mut self, _ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = tag.name.to_ascii_lowercase();

        if matches!(name_lower.as_str(), "article" | "aside" | "nav" | "section") {
            let labelled = tag
                .get_attr("aria-label")
                .is_some_and(|label| !label.is_empty());
            self.section_stack
                .push((name_lower.clone(), labelled, tag.line, tag.col));
        }

        let heading_level = match name_lower.as_str() {
            "h1" => Some(1),
            "h2" => Some(2),
            "h3" => Some(3),
            "h4" => Some(4),
            "h5" => Some(5),
            "h6" => Some(6),
            _ => None,
        };

        if let Some(level) = heading_level {
            self.first_heading.get_or_insert((tag.line, tag.col));
            if level == 1 {
                self.has_level_1 = true;
            }

            if let Some((prev_tag, prev_level)) = &self.last_heading {
                if level > *prev_level + 1 {
                    let skipped = level - prev_level - 1;
                    let plural = if skipped == 1 { "" } else { "s" };
                    msgs.push(VNuMessage::error(
                        format!(
                            "The heading “{}” (with computed level {}) follows the heading “{}” (with computed level {}), skipping {} heading level{}.",
                            name_lower, level, prev_tag, prev_level, skipped, plural
                        ),
                        tag.line,
                        tag.col,
                    ));
                }
            }
            self.last_heading = Some((name_lower.clone(), level));

            // Java marks only the innermost sectioning element.
            if let Some((_, has_heading, _, _)) = self.section_stack.last_mut() {
                *has_heading = true;
            }
            self.current_heading = Some(HeadingCapture {
                line: tag.line,
                col: tag.col,
                has_content: false,
            });
        } else if let Some(ref mut capture) = self.current_heading {
            // Only an `img` with a non-empty `alt` gives a heading content.
            if name_lower == "img" && tag.get_attr("alt").is_some_and(|alt| !alt.is_empty()) {
                capture.has_content = true;
            }
        }

        msgs
    }

    fn on_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = name.to_ascii_lowercase();

        if matches!(name_lower.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6") {
            if let Some(capture) = self.current_heading.take() {
                if !capture.has_content {
                    msgs.push(VNuMessage::warning(
                        "Empty heading.",
                        capture.line,
                        capture.col,
                    ));
                }
            }
        } else if matches!(name_lower.as_str(), "article" | "aside" | "nav" | "section") {
            if let Some((_, has_heading, start_line, start_col)) = self.section_stack.pop() {
                let message = match name_lower.as_str() {
                    "article" => {
                        "Article lacks heading. Consider using “h2”-“h6” elements to add identifying headings to all articles."
                    }
                    "section" => {
                        "Section lacks heading. Consider using “h2”-“h6” elements to add identifying headings to all sections, or else use a “div” element instead for any cases where no heading is needed."
                    }
                    _ => "",
                };
                // Java reports at the start tag, when the element ends.
                if !has_heading && !message.is_empty() {
                    msgs.push(VNuMessage::warning(message, start_line, start_col));
                }
            }
        }

        msgs
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, _ctx: &ValidationContext) -> bool {
        self.current_heading.is_some()
    }

    fn on_characters(
        &mut self,
        _ctx: &ValidationContext,
        text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        if let Some(ref mut capture) = self.current_heading {
            if text.chars().any(|c| !c.is_ascii_whitespace()) {
                capture.has_content = true;
            }
        }
        vec![]
    }

    fn on_finish(&mut self, _ctx: &ValidationContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        if let Some((line, col)) = self.first_heading.filter(|_| !self.has_level_1) {
            msgs.push(VNuMessage::warning(
                "This document has heading elements but none of them has a computed heading level of 1.",
                line,
                col,
            ));
        }
        msgs
    }
}
