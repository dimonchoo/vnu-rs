use crate::context::{ElementContext, ValidationContext};
use crate::rules::datatypes::tokens::autocomplete_any_error;
use vnu_core::VNuMessage;

pub fn validate_textarea(
    ctx: &ValidationContext,
    tag: &ElementContext,
    msgs: &mut Vec<VNuMessage>,
) {
    if let Some(message) = tag
        .get_attr("autocomplete")
        .and_then(|ac| autocomplete_any_error(&ctx.element_phrase("textarea", tag.ns, false), ac))
    {
        msgs.push(VNuMessage::error(message, tag.line, tag.col));
    }
}
