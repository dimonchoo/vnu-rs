use super::implicit_role::is_html_element;
use crate::context::{ElementContext, ValidationContext};
use vnu_core::VNuMessage;

/// Java `ELEMENTS_WITH_IMPLICIT_ROLE`.
const ELEMENTS_WITH_IMPLICIT_ROLE: &[(&str, &str)] = &[
    ("article", "article"),
    ("aside", "complementary"),
    ("body", "document"),
    ("button", "button"),
    ("datalist", "listbox"),
    ("dd", "definition"),
    ("details", "group"),
    ("dialog", "dialog"),
    ("dfn", "term"),
    ("dt", "term"),
    ("fieldset", "group"),
    ("figure", "figure"),
    ("form", "form"),
    ("h1", "heading"),
    ("h2", "heading"),
    ("h3", "heading"),
    ("h4", "heading"),
    ("h5", "heading"),
    ("h6", "heading"),
    ("hr", "separator"),
    ("img", "img"),
    ("li", "listitem"),
    ("link", "link"),
    ("main", "main"),
    ("nav", "navigation"),
    ("ol", "list"),
    ("output", "status"),
    ("progress", "progressbar"),
    ("section", "region"),
    ("summary", "button"),
    ("s", "deletion"),
    ("table", "table"),
    ("tbody", "rowgroup"),
    ("textarea", "textbox"),
    ("tfoot", "rowgroup"),
    ("thead", "rowgroup"),
    ("td", "cell"),
    ("tr", "row"),
    ("ul", "list"),
];

/// Java `ELEMENTS_THAT_NEVER_NEED_ROLE`.
const ELEMENTS_THAT_NEVER_NEED_ROLE: &[(&str, &str)] = &[
    ("body", "document"),
    ("datalist", "listbox"),
    ("details", "group"),
    ("form", "form"),
    ("main", "main"),
    ("meter", "progressbar"),
    ("nav", "navigation"),
    ("option", "option"),
    ("optgroup", "group"),
    ("progress", "progressbar"),
    ("summary", "button"),
    ("textarea", "textbox"),
];

/// Java `INPUT_TYPES_WITH_IMPLICIT_ROLE`.
const INPUT_TYPES_WITH_IMPLICIT_ROLE: &[(&str, &str)] = &[
    ("button", "button"),
    ("checkbox", "checkbox"),
    ("image", "button"),
    ("number", "spinbutton"),
    ("radio", "radio"),
    ("range", "slider"),
    ("reset", "button"),
    ("submit", "button"),
];

fn lookup(map: &[(&str, &'static str)], key: &str) -> Option<&'static str> {
    map.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// Java `ELEMENTS_WITH_IMPLICIT_ROLE.get(name)`.
pub(super) fn element_implicit_role(name: &str) -> Option<&'static str> {
    lookup(ELEMENTS_WITH_IMPLICIT_ROLE, name)
}

/// Java `Assertions.startElement`: the "role is unnecessary" chain, which
/// compares the whole `role` value, case-sensitively.
pub fn validate_unnecessary_role(
    ctx: &ValidationContext,
    tag: &ElementContext,
    msgs: &mut Vec<VNuMessage>,
) {
    if !is_html_element(ctx, tag) {
        return;
    }
    let Some(role) = tag.get_attr("role") else {
        return;
    };
    let name = tag.name.to_ascii_lowercase();
    let name = name.as_str();
    let in_sectioning = ["article", "aside", "main", "nav", "section"]
        .iter()
        .any(|section| ctx.is_descendant_of(section));
    let mut warn = |text: String| msgs.push(VNuMessage::warning(text, tag.line, tag.col));
    if name == "header" && role == "banner" && !in_sectioning {
        warn("The “banner” role is unnecessary for element “header”.".to_string());
    } else if name == "footer" && role == "contentinfo" && !in_sectioning {
        warn("The “contentinfo” role is unnecessary for element “footer”.".to_string());
    } else if lookup(ELEMENTS_WITH_IMPLICIT_ROLE, name) == Some(role) {
        if !(name == "img" && tag.get_attr("alt") == Some("")) {
            warn(format!(
                "The “{role}” role is unnecessary for element “{name}”."
            ));
        }
    } else if name == "th" && (role == "columnheader" || role == "rowheader") {
        warn(format!(
            "The “{role}” role is unnecessary for element “th”."
        ));
    } else if lookup(ELEMENTS_THAT_NEVER_NEED_ROLE, name) == Some(role) {
        warn(format!(
            "Element “{name}” does not need a “role” attribute."
        ));
    } else if name == "input" {
        let input_type = tag
            .get_attr("type")
            .map_or_else(|| "text".to_string(), |t| t.to_lowercase());
        let input_type = input_type.as_str();
        if lookup(INPUT_TYPES_WITH_IMPLICIT_ROLE, input_type) == Some(role) {
            warn(format!(
                "The “{role}” role is unnecessary for element “input” whose type is “{input_type}”."
            ));
        } else if matches!(input_type, "email" | "search" | "tel" | "text" | "url") {
            if !tag.has_attr("list") {
                if role == "textbox" && input_type != "search" {
                    warn(format!(
                        "The “textbox” role is unnecessary for an “input” element that has no “list” attribute and whose type is “{input_type}”."
                    ));
                }
                if role == "searchbox" && input_type == "search" {
                    warn(format!(
                        "The “searchbox” role is unnecessary for an “input” element that has no “list” attribute and whose type is “{input_type}”."
                    ));
                }
            } else if role == "combobox" {
                warn(format!(
                    "The “combobox” role is unnecessary for an “input” element that has a “list” attribute and whose type is “{input_type}”."
                ));
            }
        }
    } else if tag.has_attr("href") && role == "link" && matches!(name, "a" | "area" | "link") {
        warn(format!(
            "The “link” role is unnecessary for element “{name}” with attribute “href”."
        ));
    } else if name == "menu" && role == "toolbar" && tag.get_attr("type") == Some("toolbar") {
        warn(
            "The “toolbar” role is unnecessary for element “menu” whose type is “toolbar”."
                .to_string(),
        );
    }
}

pub fn validate_redundant_roles(
    tag: &ElementContext,
    elem_name: &str,
    roles: &[&str],
    msgs: &mut Vec<VNuMessage>,
) {
    for &r in roles {
        match elem_name {
            "math" => {
                msgs.push(VNuMessage::warning(
                    "Element “math” does not need a “role” attribute.",
                    tag.line,
                    tag.col,
                ));
            }
            "select" if r.eq_ignore_ascii_case("listbox") => {
                let size = tag
                    .get_attr("size")
                    .and_then(|s| s.parse::<usize>().ok())
                    .unwrap_or(0);
                if tag.has_attr("multiple") || size > 1 {
                    msgs.push(VNuMessage::warning(
                        "The “listbox” role is unnecessary for element “select” with a “multiple” attribute or with a “size” attribute whose value is greater than 1.",
                        tag.line,
                        tag.col,
                    ));
                } else {
                    msgs.push(VNuMessage::error(
                        "The “listbox” role is not allowed for element “select” without a “multiple” attribute and without a “size” attribute whose value is greater than 1.",
                        tag.line,
                        tag.col,
                    ));
                }
            }
            _ => {}
        }
    }
}
