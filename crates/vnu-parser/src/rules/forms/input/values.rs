use crate::context::{ElementContext, ValidationContext};
use crate::schema::relaxng::datatypes::AutocompleteDetails;
use crate::schema::relaxng::messages::vnu_bad_attr_value_text;
use vnu_core::VNuMessage;

/// The Assertions `autocomplete` checks on `input`; the schema allows any string.
/// `input_type_val` is the lowercased `type` value, "text" without one.
pub fn validate_autocomplete(
    ctx: &ValidationContext,
    tag: &ElementContext,
    input_type_val: &str,
    msgs: &mut Vec<VNuMessage>,
) {
    let Some(value) = tag.get_attr("autocomplete") else {
        return;
    };
    // Assertions uses `"on".equals(autocompleteVal)`: exact, untrimmed, case
    // sensitive; "OFF" falls through to the field-name check like in Java.
    if value == "on" || value == "off" {
        if input_type_val == "hidden" {
            msgs.push(VNuMessage::error(
                "An “input” element with a “type” attribute whose value is “hidden” must not have an “autocomplete” attribute whose value is “on” or “off”.",
                tag.line,
                tag.col,
            ));
        }
        return;
    }
    // Java tests the value, not the type, for "search".
    let details = match input_type_val {
        "hidden" => AutocompleteDetails::Any,
        _ if input_type_val == "text" || value == "search" => AutocompleteDetails::Text,
        "password" => AutocompleteDetails::Password,
        "url" => AutocompleteDetails::Url,
        "email" => AutocompleteDetails::Email,
        "tel" => AutocompleteDetails::Tel,
        "number" => AutocompleteDetails::Numeric,
        "month" => AutocompleteDetails::Month,
        "date" => AutocompleteDetails::Date,
        _ => return,
    };
    if let Some(detail) = details.error_detail(value) {
        msgs.push(VNuMessage::error(
            vnu_bad_attr_value_text(
                &ctx.element_phrase("input", tag.ns, false),
                "autocomplete",
                value,
                &detail,
            ),
            tag.line,
            tag.col,
        ));
    }
}
