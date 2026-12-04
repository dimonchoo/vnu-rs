use super::implicit_role::is_html_element;
use crate::context::{ElementContext, ValidationContext};
use vnu_core::VNuMessage;

/// Java `PHRASING_ONLY_ANCESTOR_ROLES`.
const PHRASING_ONLY_ANCESTOR_ROLES: &[&str] =
    &["button", "img", "progressbar", "separator", "slider"];

/// Java `checkForPhrasingOnlyAncestorRole`, called for `h1`-`h6` and for other
/// HTML elements with `role=heading`.
pub fn validate_presentational_descendants(
    ctx: &ValidationContext,
    tag: &ElementContext,
    elem_name: &str,
    msgs: &mut Vec<VNuMessage>,
) {
    let description = if matches!(elem_name, "h1" | "h2" | "h3" | "h4" | "h5" | "h6") {
        format!("The element “{elem_name}”")
    } else if tag.get_attr("role").is_some_and(|role| {
        role.split_whitespace()
            .any(|r| r.eq_ignore_ascii_case("heading"))
    }) {
        "An element with the attribute “role=heading”".to_string()
    } else {
        return;
    };
    if !is_html_element(ctx, tag) {
        return;
    }

    // Java compares the raw attribute value (`getRole()`), not its tokens.
    for ancestor in ctx.open_elements.iter().rev() {
        let Some(ancestor_role) = ancestor.get_attr("role") else {
            continue;
        };
        if PHRASING_ONLY_ANCESTOR_ROLES.contains(&ancestor_role) {
            msgs.push(VNuMessage::error(
                format!(
                    "{description} must not appear as a descendant of an element with the attribute “role={ancestor_role}”."
                ),
                tag.line,
                tag.col,
            ));
        }
    }
}
