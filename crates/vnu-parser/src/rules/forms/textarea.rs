use crate::context::ElementContext;
use crate::rules::datatypes::tokens::autocomplete_any_error;
use vnu_core::VNuMessage;

pub fn validate_textarea(tag: &ElementContext, msgs: &mut Vec<VNuMessage>) {
    if let Some(message) = tag
        .get_attr("autocomplete")
        .and_then(|ac| autocomplete_any_error("textarea", ac))
    {
        msgs.push(VNuMessage::error(message, tag.line, tag.col));
    }
}
