use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct HeadingsRule {
    /// Java `sectioningElementPtrs`: (tag_name, has_heading, start tag line, column).
    section_stack: Vec<(String, bool, usize, usize)>,
    /// The open headings, outermost first.
    open_headings: Vec<HeadingCapture>,
    /// Java `currentHeadingPtr` still points at an open heading: the last one
    /// started, which is `open_headings.last()`. Text and images count for that
    /// heading only; once it ends, nothing counts until the next heading starts.
    current_heading_open: bool,
    has_level_1: bool,
    /// Java reports the missing level 1 at the first heading.
    first_heading: Option<(usize, usize)>,
    last_heading: Option<(String, usize)>,
    /// Skipped-level errors, which Java's HeadingHierarchyChecker reports at the end.
    skipped_levels: Vec<VNuMessage>,
    /// Java `hasHeadingoffset`: some element so far has a `headingoffset` attribute.
    has_heading_offset: bool,
    /// Java `hasTopLevelH1`: an `h1` outside every sectioning element.
    has_top_level_h1: bool,
    /// Java `secondLevelH1s`: `h1` start tags inside exactly one sectioning element.
    second_level_h1s: Vec<(usize, usize)>,
}

const H1_WARNING: &str = "Consider using the “h1” element as a top-level heading only — or else use the “headingoffset” attribute (otherwise, all “h1” elements are treated as top-level headings by many screen readers and other tools).";

impl HeadingsRule {
    /// Java `stack[currentHeadingPtr].setTextNodeFound()` / `setImgFound()`,
    /// done inside a heading only.
    fn mark_current_heading(&mut self) {
        if let Some(capture) = self
            .open_headings
            .last_mut()
            .filter(|_| self.current_heading_open)
        {
            capture.has_content = true;
        }
    }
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
        self.open_headings.clear();
        self.current_heading_open = false;
        self.has_level_1 = false;
        self.first_heading = None;
        self.last_heading = None;
        self.skipped_levels.clear();
        self.has_heading_offset = false;
        self.has_top_level_h1 = false;
        self.second_level_h1s.clear();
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
            || (!self.open_headings.is_empty() && n.eq_ignore_ascii_case("img"))
            || tag.has_attr("headingoffset")
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = tag.name.to_ascii_lowercase();
        // Java's `Assertions` (sections, `h1` use, empty headings) skips
        // `template` contents; its heading hierarchy checker does not.
        let in_template = ctx.in_template_contents();
        if tag.has_attr("headingoffset") {
            self.has_heading_offset = true;
        }

        if !in_template && matches!(name_lower.as_str(), "article" | "aside" | "nav" | "section") {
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
                if !self.has_heading_offset && !in_template {
                    match self.section_stack.len() {
                        0 => self.has_top_level_h1 = true,
                        1 => self.second_level_h1s.push((tag.line, tag.col)),
                        _ => msgs.push(VNuMessage::warning(H1_WARNING, tag.line, tag.col)),
                    }
                }
            }

            if let Some((prev_tag, prev_level)) = &self.last_heading {
                if level > *prev_level + 1 {
                    let skipped = level - prev_level - 1;
                    let plural = if skipped == 1 { "" } else { "s" };
                    self.skipped_levels.push(VNuMessage::error(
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
            if let Some((_, has_heading, _, _)) =
                self.section_stack.last_mut().filter(|_| !in_template)
            {
                *has_heading = true;
            }
            if !in_template {
                self.open_headings.push(HeadingCapture {
                    line: tag.line,
                    col: tag.col,
                    has_content: false,
                });
                self.current_heading_open = true;
            }
        } else if !in_template
            && name_lower == "img"
            && tag.get_attr("alt").is_some_and(|alt| !alt.is_empty())
        {
            // Only an `img` with a non-empty `alt` gives a heading content.
            self.mark_current_heading();
        }

        msgs
    }

    fn on_end_tag(
        &mut self,
        ctx: &ValidationContext,
        name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = name.to_ascii_lowercase();
        if ctx.in_template_contents() {
            return msgs;
        }

        if matches!(name_lower.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6") {
            self.current_heading_open = false;
            if let Some(capture) = self.open_headings.pop() {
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
        !self.open_headings.is_empty()
    }

    fn on_characters(
        &mut self,
        _ctx: &ValidationContext,
        text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        // Java `characters` skips these four only (not form feed).
        if text.chars().any(|c| !matches!(c, ' ' | '\t' | '\r' | '\n')) {
            self.mark_current_heading();
        }
        vec![]
    }

    fn on_finish(&mut self, _ctx: &ValidationContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        // Java's Assertions ends the document before its HeadingHierarchyChecker.
        // Java keeps these in a HashSet, so its order is arbitrary; use document order.
        if self.has_top_level_h1 && !self.has_heading_offset {
            for &(line, col) in &self.second_level_h1s {
                msgs.push(VNuMessage::warning(H1_WARNING, line, col));
            }
        }
        msgs.append(&mut self.skipped_levels);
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
