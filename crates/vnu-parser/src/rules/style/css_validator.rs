use super::body_scope::{BodyStyleTracker, StyleSource};
use crate::context::LineIndex;
use vnu_core::VNuMessage;
use vnu_css::CssError;

pub struct CssValidator;

impl CssValidator {
    /// Java `Assertions.endElement` for `style`: the body placement problems
    /// (`reportBodyStyleProblems`), then the CSS validator's errors.
    /// `line` and `col` are the locator of the `style` start tag.
    pub fn validate(
        text: &str,
        in_body: bool,
        in_template: bool,
        line: usize,
        col: usize,
        origin: Option<&mut StyleSource>,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        if text.trim().is_empty() {
            return msgs;
        }
        if in_body && !in_template {
            let problems = BodyStyleTracker::check(text);
            msgs.extend(BodyStyleTracker::to_messages(problems, line, col, origin));
        }
        let contents = text.strip_prefix('\u{feff}').unwrap_or(text);
        let line_offset = u32::from(contents.starts_with('\n'));
        for error in vnu_css::check_style_sheet(text) {
            msgs.push(style_element_message(error, line_offset, line, col));
        }
        msgs
    }

    /// Java `Assertions` for a `style` attribute: each error at the element.
    pub fn validate_attribute(text: &str, line: usize, col: usize) -> Vec<VNuMessage> {
        vnu_css::check_style_attribute(text)
            .into_iter()
            .map(|error| VNuMessage::error(error.message, line, col))
            .collect()
    }

    /// A CSS document: v.Nu wraps it in `<style>\n` .. `\n</style>` and
    /// reports the errors at their CSS positions, without the `CSS: ` prefix.
    pub fn validate_stylesheet(text: &str, _lines: &LineIndex) -> Vec<VNuMessage> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        vnu_css::check_style_sheet(&format!("\n{text}\n"))
            .into_iter()
            .map(|error| {
                // The wrapper's newline is line 1 of the style text.
                let first_line = error.begin_line.saturating_sub(1) as usize;
                let last_line = error.end_line.saturating_sub(1) as usize;
                let message = match error.message.strip_prefix("CSS: ") {
                    Some(rest) => rest.to_string(),
                    None => error.message.clone(),
                };
                let mut msg = VNuMessage::error(message, last_line, error.end_column as usize);
                place_first(&mut msg, &error, first_line, error.begin_column as usize);
                msg
            })
            .collect()
    }
}

/// `Assertions.endElement`: lines count from the `style` start tag; columns
/// on the line of that tag get its column added, as long as the text does not
/// start with a newline. Java decides that from the begin line and applies
/// the offset to both ends.
fn style_element_message(error: CssError, line_offset: u32, line: usize, col: usize) -> VNuMessage {
    let column_offset = if line_offset == 0 && error.begin_line == 1 {
        col
    } else {
        0
    };
    let first_line = line + error.begin_line as usize - 1;
    let last_line = line + error.end_line as usize - 1;
    let last_column = error.end_column as usize + column_offset;
    let first_column = error.begin_column as usize + column_offset;
    let mut msg = VNuMessage::error(error.message.clone(), last_line, last_column);
    place_first(&mut msg, &error, first_line, first_column);
    msg
}

/// `MessageEmitterAdapter.errorWithStart`: a range, or only a last position
/// when the error starts where it ends.
fn place_first(msg: &mut VNuMessage, error: &CssError, first_line: usize, first_column: usize) {
    let exact = error.begin_line == error.end_line && error.begin_column == error.end_column;
    msg.first_line = Some(first_line);
    msg.first_column = (!exact).then_some(first_column);
}

#[cfg(test)]
mod stylesheet_tests {
    use super::CssValidator;
    use crate::context::LineIndex;

    #[test]
    fn stylesheet_error_is_on_the_property_line() {
        let css = "p { color: black; }\n.bad { colr: red; }\n";
        let lines = LineIndex::new(css);
        let msgs = CssValidator::validate_stylesheet(css, &lines);
        let msg = msgs
            .iter()
            .find(|msg| msg.message.contains("Property “colr”"))
            .expect("colr diagnostic");
        // The oracle: `"lastLine":2,"lastColumn":16,"firstColumn":14`, no prefix.
        assert_eq!(msg.message, "“colr”: Property “colr” doesn't exist.");
        assert_eq!(msg.last_line, Some(2));
        assert_eq!(msg.first_column, Some(14));
        assert_eq!(msg.last_column, Some(16));
    }

    #[test]
    fn plain_rule_is_not_an_html_document() {
        let css = "p { color: black; }\n";
        let lines = LineIndex::new(css);
        let msgs = CssValidator::validate_stylesheet(css, &lines);
        assert!(msgs.is_empty(), "{msgs:?}");
    }

    #[test]
    fn style_element_columns_follow_the_start_tag() {
        let msgs = CssValidator::validate("a{x:1}", false, false, 1, 52, None);
        assert_eq!(msgs.len(), 1, "{msgs:?}");
        // The oracle, after `<style>` at column 52: `"lastLine":1,"lastColumn":57`.
        assert_eq!(msgs[0].last_line, Some(1));
        assert_eq!(msgs[0].last_column, Some(57));
        assert_eq!(msgs[0].first_column, None);
    }
}
