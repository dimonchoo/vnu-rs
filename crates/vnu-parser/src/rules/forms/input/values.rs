use crate::context::ElementContext;
use crate::rules::datatypes::temporal::*;
use crate::rules::datatypes::tokens::*;
use crate::schema::relaxng::datatypes::AutocompleteDetails;
use crate::schema::relaxng::messages::vnu_bad_attr_value_text;
use vnu_core::VNuMessage;

fn check_url_attr(val: &str, attr: &str, line: usize, col: usize, msgs: &mut Vec<VNuMessage>) {
    match validate_url_syntax(val) {
        UrlValidationResult::Invalid => {
            msgs.push(VNuMessage::error(
                format!(
                    "Bad value “{}” for attribute “{}” on element “input”.",
                    val, attr
                ),
                line,
                col,
            ));
        }
        UrlValidationResult::Valid => {}
    }
}

pub fn validate_input_values(
    tag: &ElementContext,
    effective_type: &str,
    msgs: &mut Vec<VNuMessage>,
) {
    if let Some(name) = tag.get_attr("name") {
        if name.is_empty() {
            msgs.push(VNuMessage::error(
                "Bad value “” for attribute “name” on element “input”.",
                tag.line,
                tag.col,
            ));
        }
    }

    if let Some(size) = tag.get_attr("size") {
        if !is_valid_positive_integer(size) {
            msgs.push(VNuMessage::error(
                format!(
                    "Bad value “{}” for attribute “size” on element “input”.",
                    size
                ),
                tag.line,
                tag.col,
            ));
        }
    }

    if let Some(ph) = tag.get_attr("placeholder") {
        if ph.contains('\n') || ph.contains('\r') {
            msgs.push(VNuMessage::error(
                format!(
                    "Bad value “{}” for attribute “placeholder” on element “input”.",
                    ph
                ),
                tag.line,
                tag.col,
            ));
        }
    }

    if effective_type == "color" {
        if let Some(val) = tag.get_attr("value") {
            if !is_valid_simple_color(val) {
                msgs.push(VNuMessage::error(
                    format!(
                        "Bad value “{}” for attribute “value” on element “input”.",
                        val
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }
    }

    if effective_type == "url" {
        if let Some(val) = tag.get_attr("value") {
            if !val.is_empty() {
                let has_scheme = val
                    .split_once(':')
                    .map(|(scheme, _)| {
                        !scheme.is_empty()
                            && scheme.chars().next().unwrap().is_ascii_alphabetic()
                            && scheme.chars().all(|c| {
                                c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.'
                            })
                    })
                    .unwrap_or(false);
                if !has_scheme || val.starts_with('#') || val.starts_with('/') {
                    msgs.push(VNuMessage::error(
                        format!(
                            "Bad value “{}” for attribute “value” on element “input”.",
                            val
                        ),
                        tag.line,
                        tag.col,
                    ));
                } else {
                    check_url_attr(val, "value", tag.line, tag.col, msgs);
                }
            }
        }
    }

    if let Some(src) = tag.get_attr("src") {
        if src.trim().is_empty() {
            msgs.push(VNuMessage::error(
                format!(
                    "Bad value “{}” for attribute “src” on element “input”.",
                    src
                ),
                tag.line,
                tag.col,
            ));
        } else {
            check_url_attr(src, "src", tag.line, tag.col, msgs);
        }
    }

    if let Some(fa) = tag.get_attr("formaction") {
        if fa.trim().is_empty() {
            msgs.push(VNuMessage::error(
                format!(
                    "Bad value “{}” for attribute “formaction” on element “input”.",
                    fa
                ),
                tag.line,
                tag.col,
            ));
        } else {
            check_url_attr(fa, "formaction", tag.line, tag.col, msgs);
        }
    }

    for attr in &["min", "max", "value"] {
        if let Some(val) = tag.get_attr(attr) {
            let valid = match effective_type {
                "date" => is_valid_date(val),
                "month" => is_valid_month(val),
                "week" => is_valid_week(val),
                "time" => is_valid_time(val),
                "datetime-local" => is_valid_datetime_local(val),
                "number" | "range" => is_valid_float(val),
                _ => true,
            };
            if !valid {
                msgs.push(VNuMessage::error(
                    format!(
                        "Bad value “{}” for attribute “{}” on element “input”.",
                        val, attr
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }
    }

    if let Some(step) = tag.get_attr("step") {
        if !step.eq_ignore_ascii_case("any") && !is_valid_positive_float(step) {
            msgs.push(VNuMessage::error(
                format!(
                    "Bad value “{}” for attribute “step” on element “input”.",
                    step
                ),
                tag.line,
                tag.col,
            ));
        }
    }
}

/// The Assertions `autocomplete` checks on `input`; the schema allows any string.
/// `input_type_val` is the lowercased `type` value, "text" without one.
pub fn validate_autocomplete(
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
            vnu_bad_attr_value_text("input", "autocomplete", value, &detail),
            tag.line,
            tag.col,
        ));
    }
}
