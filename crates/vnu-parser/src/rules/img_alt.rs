use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use vnu_core::VNuMessage;

/// Java's figure state for an `img` without `alt` (Assertions `StackNode`).
#[derive(Default)]
struct FigureAlt {
    img_found: bool,
    embedded_content: bool,
    text_found: bool,
    figcaption_needed: bool,
    figcaption_content: bool,
    images_lacking_alt: Vec<(usize, usize)>,
}

#[derive(Default)]
pub struct ImgAltRule {
    figures: Vec<FigureAlt>,
}

const MISSING_ALT: &str = "An “img” element must have an “alt” attribute, except under certain conditions. For details, consult guidance on providing text alternatives for images.";
const EMBEDDED_IN_FIGURE: &[&str] = &[
    "audio", "canvas", "embed", "iframe", "math", "object", "svg", "video",
];

impl Rule for ImgAltRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "img-alt"
    }

    fn reset(&mut self) {
        self.figures.clear();
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = tag.name.to_ascii_lowercase();
        if let Some(figure) = self.figures.last_mut() {
            if name_lower == "img" {
                if figure.img_found {
                    figure.embedded_content = true;
                } else {
                    figure.img_found = true;
                }
            } else if EMBEDDED_IN_FIGURE.contains(&name_lower.as_str()) {
                figure.embedded_content = true;
            }
        }
        if name_lower == "figure" {
            self.figures.push(FigureAlt::default());
        }
        if name_lower != "img" {
            return msgs;
        }

        let alt_opt = tag.get_attr("alt");
        let has_alt = alt_opt.is_some();
        let alt_empty = alt_opt.is_some_and(|a| a.is_empty());
        let has_role = tag.has_attr("role");
        let has_aria_label = tag.has_attr("aria-label") || tag.has_attr("aria-labelledby");

        if tag.has_attr("ismap")
            && !ctx
                .open_elements
                .iter()
                .any(|e| e.name.eq_ignore_ascii_case("a") && e.has_attr("href"))
        {
            msgs.push(VNuMessage::error(
                "The “img” element with the “ismap” attribute set must have an “a” ancestor with the “href” attribute.",
                tag.line,
                tag.col,
            ));
        }

        if tag.has_attr("controls") && (!has_alt || alt_empty) {
            msgs.push(VNuMessage::error(
                "The “controls” attribute must not be specified on an “img” element that does not have an “alt” attribute, or whose “alt” attribute’s value is the empty string.",
                tag.line,
                tag.col,
            ));
        }

        if !has_alt && !has_aria_label {
            if has_role {
                msgs.push(VNuMessage::error(
                    "An “img” element with a “role” attribute must also have an accessible name (e.g., an “alt” attribute).",
                    tag.line,
                    tag.col,
                ));
            } else {
                let has_other_aria = tag.attrs.iter().any(|(k, _)| {
                    let lower = k.to_ascii_lowercase();
                    lower.starts_with("aria-") && lower != "aria-hidden"
                });
                if has_other_aria {
                    msgs.push(VNuMessage::error(
                        "An “img” element with any “aria-*” attributes other than “aria-hidden” must also have an accessible name. (e.g., an “alt” attribute).",
                        tag.line,
                        tag.col,
                    ));
                } else if tag.get_attr("title").is_none_or(|t| t.is_empty()) {
                    if let Some(figure) = self.figures.last_mut() {
                        // Java decides at the end of the figure, from its caption and content.
                        figure.figcaption_needed = true;
                        figure.images_lacking_alt.push((tag.line, tag.col));
                    } else {
                        msgs.push(VNuMessage::error(MISSING_ALT, tag.line, tag.col));
                    }
                }
            }
        } else if has_role {
            if alt_empty {
                msgs.push(VNuMessage::error(
                    "An “img” element with a “role” attribute must not have an “alt” attribute whose value is the empty string.",
                    tag.line,
                    tag.col,
                ));
            } else if let Some(role_val) = tag.get_attr("role") {
                for r in role_val.split_whitespace() {
                    if r.eq_ignore_ascii_case("none") || r.eq_ignore_ascii_case("presentation") {
                        msgs.push(VNuMessage::error(
                            format!("Bad value “{}” for attribute “role” on element “img”", r),
                            tag.line,
                            tag.col,
                        ));
                    }
                }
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
        if !name.eq_ignore_ascii_case("figure") {
            return Vec::new();
        }
        let Some(figure) = self.figures.pop() else {
            return Vec::new();
        };
        if (figure.figcaption_needed && !figure.figcaption_content)
            || figure.text_found
            || figure.embedded_content
        {
            return figure
                .images_lacking_alt
                .iter()
                .map(|&(line, col)| VNuMessage::error(MISSING_ALT, line, col))
                .collect();
        }
        Vec::new()
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, _ctx: &ValidationContext) -> bool {
        !self.figures.is_empty()
    }

    /// Java `characters`: text in a heading counts for the heading, text in a
    /// `figcaption` is caption content, other text in a figure is a text node.
    /// Outer figures count both as a text node.
    fn on_characters(
        &mut self,
        ctx: &ValidationContext,
        text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        if !text.chars().any(|c| !matches!(c, ' ' | '\t' | '\r' | '\n')) {
            return Vec::new();
        }
        let in_heading = ctx.open_elements.iter().any(|e| {
            let n = e.name.as_bytes();
            n.len() == 2 && n[0].eq_ignore_ascii_case(&b'h') && (b'1'..=b'6').contains(&n[1])
        });
        if in_heading {
            return Vec::new();
        }
        let in_figcaption = ctx.is_descendant_of("figcaption");
        if let Some((nearest, outer)) = self.figures.split_last_mut() {
            if in_figcaption {
                nearest.figcaption_content = true;
            } else {
                nearest.text_found = true;
            }
            for figure in outer {
                figure.text_found = true;
            }
        }
        Vec::new()
    }
}
