//! Assertions.java `ATTRIBUTES_WITH_IMPLICIT_STATE_OR_PROPERTY`: an `aria-*`
//! attribute next to the native attribute that already implies its state.

use crate::context::ElementContext;
use vnu_core::VNuMessage;

const ATTRIBUTES_WITH_IMPLICIT_STATE_OR_PROPERTY: &[&str] = &[
    "colspan", "disabled", "hidden", "readonly", "required", "rowspan",
];

/// One message per such attribute of an HTML element whose `aria-*`
/// counterpart is present too, in attribute order.
pub fn validate_implicit_state(tag: &ElementContext, msgs: &mut Vec<VNuMessage>) {
    for (name, value) in tag.attrs.iter() {
        let name = name.as_str();
        if !ATTRIBUTES_WITH_IMPLICIT_STATE_OR_PROPERTY.contains(&name) {
            continue;
        }
        let state = format!("aria-{name}");
        let Some(state_value) = tag.get_attr(&state) else {
            continue;
        };
        let message = if name == "hidden" && value == "until-found" && state_value == "true" {
            VNuMessage::error(
                "Attribute “aria-hidden” with value “true” must not be specified on elements with “hidden” attribute value “until-found”. This combination prevents content from being accessible to assistive technology when revealed through search.",
                tag.line,
                tag.col,
            )
        } else if state_value == "true" || value == state_value {
            VNuMessage::warning(
                format!(
                    "Attribute “{state}” is unnecessary for elements that have attribute “{name}”."
                ),
                tag.line,
                tag.col,
            )
        } else if state_value == "false" {
            VNuMessage::error(
                format!(
                    "Attribute “{state}” must not be specified on elements that have attribute “{name}”."
                ),
                tag.line,
                tag.col,
            )
        } else {
            VNuMessage::error(
                format!(
                    "Attribute “{state}” must not be specified with a different value than  attribute “{name}”."
                ),
                tag.line,
                tag.col,
            )
        };
        msgs.push(message);
    }
}
