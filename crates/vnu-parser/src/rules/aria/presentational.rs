use crate::context::{ElementContext, ValidationContext};
use vnu_core::VNuMessage;

pub fn validate_presentational_descendants(
    ctx: &ValidationContext,
    tag: &ElementContext,
    elem_name: &str,
    msgs: &mut Vec<VNuMessage>,
) {
    if elem_name != "h1" {
        return;
    }

    for parent in ctx.open_elements.iter().rev() {
        if let Some(parent_role) = parent.get_attr("role") {
            for pr in parent_role.split_whitespace() {
                if pr.eq_ignore_ascii_case("button") && elem_name.eq_ignore_ascii_case("h1") {
                    msgs.push(VNuMessage::error(
                        "The element “h1” must not appear as a descendant of an element with the attribute “role=button”.",
                        tag.line,
                        tag.col,
                    ));
                }
            }
        }
    }
}
