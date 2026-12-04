pub mod body_scope;
pub mod css_validator;
pub mod tokenizer;

use self::body_scope::StyleSource;
use self::css_validator::CssValidator;
use crate::context::{ElementContext, Utf16Columns, ValidationContext};
use crate::rule::Rule;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct StyleRule {
    parent_child_counts: Vec<usize>,
    current_style: Option<StyleCapture>,
}

struct StyleCapture {
    in_body: bool,
    in_template: bool,
    /// Java checks the CSS of an HTML `style` only, not of an SVG one.
    html: bool,
    line: usize,
    col: usize,
    /// Byte offset of the style text in the source, just past the start tag's `>`.
    text_offset: Option<usize>,
    buffer: String,
}

impl Rule for StyleRule {
    fn name(&self) -> &'static str {
        "style"
    }

    fn reset(&mut self) {
        self.parent_child_counts.clear();
        self.current_style = None;
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = tag.name.to_ascii_lowercase();

        // Increment current parent child count
        let parent_child_count = if let Some(count) = self.parent_child_counts.last_mut() {
            let prev = *count;
            *count += 1;
            prev
        } else {
            0
        };

        // Every element gets an end event, void ones included.
        self.parent_child_counts.push(0);

        // Java `Assertions` checks the `style` attribute of HTML elements; it
        // sees nothing inside a `template`.
        if let Some(style) = tag
            .get_attr("style")
            .filter(|_| is_html_element(ctx, tag) && !ctx.in_template_contents())
        {
            msgs.extend(CssValidator::validate_attribute(style, tag.line, tag.col));
        }

        if name_lower == "style" {
            // 1. type attribute: Java `Assertions` checks an HTML `style` outside
            // `template` contents, lowercasing the value but not trimming it.
            if is_html_element(ctx, tag) && !ctx.in_template_contents() {
                if let Some(t) = tag.get_attr("type") {
                    if t.to_lowercase() == "text/css" {
                        msgs.push(VNuMessage::warning(
                            "The “type” attribute for the “style” element is not needed and should be omitted.",
                            tag.line,
                            tag.col,
                        ));
                    } else {
                        msgs.push(VNuMessage::error(
                            "The only allowed value for the “type” attribute for the “style” element is “text/css” (with no parameters). (But the attribute is not needed and should be omitted altogether.)",
                            tag.line,
                            tag.col,
                        ));
                    }
                }
            }

            // 2. scoped attribute
            if tag.has_attr("scoped") {
                msgs.push(VNuMessage::error(
                    "Attribute “scoped” not allowed on element “style” at this point.",
                    tag.line,
                    tag.col,
                ));
            }

            // 3. Placement in body (HTML only, outside SVG/MathML)
            let in_body = ctx.is_descendant_of("body")
                && !ctx.is_descendant_of("svg")
                && !ctx.is_descendant_of("math");
            let in_template = ctx.in_template_contents();

            if in_body && !in_template {
                let parent_name = ctx
                    .parent()
                    .map(|p| p.name.to_ascii_lowercase())
                    .unwrap_or_default();

                // Prohibited phrasing / structured parents
                match parent_name.as_str() {
                    "a" => {
                        let grandparent_phrasing = ctx.open_elements.len() >= 2
                            && matches!(
                                ctx.open_elements[ctx.open_elements.len() - 2]
                                    .name
                                    .to_ascii_lowercase()
                                    .as_str(),
                                "p" | "span"
                                    | "em"
                                    | "strong"
                                    | "small"
                                    | "b"
                                    | "i"
                                    | "u"
                                    | "q"
                                    | "label"
                            );
                        if grandparent_phrasing {
                            msgs.push(VNuMessage::error(
                                "Element “style” not allowed as child of “a” in this context. Note: The “a” element has a transparent content model; its allowed content is inherited from its parent element.",
                                tag.line,
                                tag.col,
                            ));
                        }
                    }
                    "p" | "span" | "time" | "select" | "ul" | "table" => {
                        msgs.push(VNuMessage::error(
                            format!(
                                "Element “style” not allowed as child of “{}” in this context.",
                                parent_name
                            ),
                            tag.line,
                            tag.col,
                        ));
                    }
                    _ => {}
                }

                // First child rule in body
                if parent_child_count > 0 {
                    msgs.push(VNuMessage::error(
                        "A “style” element in “body” must be the first child of its parent.",
                        tag.line,
                        tag.col,
                    ));
                }
            }

            self.current_style = Some(StyleCapture {
                in_body,
                in_template,
                html: is_html_element(ctx, tag),
                line: tag.line,
                col: tag.col,
                text_offset: tag.content_offset,
                buffer: String::new(),
            });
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
        self.parent_child_counts.pop();

        if name.eq_ignore_ascii_case("style") {
            // Java `Assertions` sees nothing inside a `template`.
            if let Some(capture) = self
                .current_style
                .take()
                .filter(|c| c.html && !c.in_template)
            {
                // Offsets into the buffer hold in the source only while the two agree
                // (html5ever turns CRLF into LF).
                let mut origin = capture
                    .text_offset
                    .zip(ctx.line_index)
                    .filter(|(offset, _)| {
                        StyleSource::reads_as(ctx.source, *offset, &capture.buffer)
                    })
                    .map(|(offset, line_index)| StyleSource {
                        source: ctx.source,
                        line_index,
                        offset,
                        columns: Utf16Columns::default(),
                    });
                msgs.extend(CssValidator::validate(
                    &capture.buffer,
                    capture.in_body,
                    capture.in_template,
                    capture.line,
                    capture.col,
                    origin.as_mut(),
                ));
            }
        }

        msgs
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, ctx: &ValidationContext) -> bool {
        // Java `BodyStyleTracker` notes text in any parent before its first child.
        self.current_style.is_some()
            || (ctx.body_seen && self.parent_child_counts.last().copied() == Some(0))
    }

    fn on_characters(
        &mut self,
        _ctx: &ValidationContext,
        text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        if let Some(ref mut capture) = self.current_style {
            capture.buffer.push_str(text);
        } else if text.chars().any(|c| !c.is_ascii_whitespace()) {
            if let Some(count) = self.parent_child_counts.last_mut() {
                *count += 1;
            }
        }
        vec![]
    }
}

/// Whether `tag` is in the HTML namespace: not `svg` or `math`, nor inside one
/// unless an HTML integration point comes between.
fn is_html_element(ctx: &ValidationContext, tag: &ElementContext) -> bool {
    let foreign =
        |name: &str| name.eq_ignore_ascii_case("svg") || name.eq_ignore_ascii_case("math");
    if foreign(&tag.name) {
        return false;
    }
    for el in ctx.open_elements.iter().rev() {
        if foreign(&el.name) {
            return false;
        }
        if ["foreignObject", "desc", "title", "annotation-xml"]
            .iter()
            .any(|n| el.name.eq_ignore_ascii_case(n))
        {
            return true;
        }
    }
    true
}
